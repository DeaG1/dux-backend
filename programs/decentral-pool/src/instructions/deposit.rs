use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, CreateMasterEditionV3,
        CreateMetadataAccountsV3, Metadata,
    },
    token::{mint_to, transfer_checked, Mint, MintTo, Token, TokenAccount, TransferChecked},
};
use mpl_token_metadata::types::{Creator, DataV2};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The NFT mint for the LP position (must be a new keypair)
    #[account(
        init,
        payer = liquidity_provider,
        mint::decimals = 0,
        mint::authority = liquidity_provider.key(),
        mint::freeze_authority = liquidity_provider.key(),
        signer,
    )]
    pub nft_mint: Account<'info, Mint>,

    /// The metadata account for the LP position
    #[account(
        init,
        payer = liquidity_provider,
        space = PoolTokenMetadata::LEN,
        seeds = [b"lp_nft", pool.key().as_ref(), nft_mint.key().as_ref()],
        bump,
    )]
    pub nft_metadata: Account<'info, PoolTokenMetadata>,

    /// The user's token account to receive the NFT
    #[account(
        init,
        payer = liquidity_provider,
        associated_token::mint = nft_mint,
        associated_token::authority = liquidity_provider,
    )]
    pub liquidity_provider_token_ata: Account<'info, TokenAccount>,

    /// The user's token account to send the deposit from
    #[account(mut)]
    pub liquidity_provider_usdc_ata: Account<'info, TokenAccount>,

    /// The pool's vault to receive the deposit
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,

    /// The mint of the token being deposited
    pub usdc_mint: Account<'info, Mint>,

    /// The user making the deposit
    #[account(mut)]
    pub liquidity_provider: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,

    /// CHECK: This account is created via CPI to the metadata program
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: This account is created via CPI to the metadata program  
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    pub metadata_program: Program<'info, Metadata>,
}

impl<'info> Deposit<'info> {
    pub fn execute(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!ctx.accounts.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!ctx.accounts.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Note: In this implementation, deposits are done directly by users.
        // The PoolOperator role (equivalent to Ethereum's POOL_ROLE) would be used
        // if we need pools to mint NFTs on behalf of users in future iterations.

        // Check if amount is valid
        require!(amount > 0, ErrorCode::InvalidAmount);
        require!(
            amount >= ctx.accounts.pool.minimum_investment_amount,
            ErrorCode::AmountBelowMinimum
        );
        require!(
            amount <= ctx.accounts.pool.maximum_investment_amount,
            ErrorCode::AmountExceedsMaximum
        );

        // Get current time once and reuse
        let current_time = Clock::get()?.unix_timestamp;

        // Update reward accrual BEFORE calculating initial debt
        let current_reward_per_share =
            ctx.accounts.pool.calculate_reward_per_share(current_time)?;
        ctx.accounts.pool.cumulative_reward_per_share = current_reward_per_share;
        ctx.accounts.pool.last_update_time = current_time;

        // Calculate initial reward debt based on current cumulative reward per share
        let initial_reward_debt = (amount as u128)
            .checked_mul(current_reward_per_share)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        // Update total principal shares
        ctx.accounts.pool.total_principal_shares = ctx
            .accounts
            .pool
            .total_principal_shares
            .checked_add(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        // Transfer tokens from user to pool vault using transfer_checked
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_accounts = TransferChecked {
            from: ctx.accounts.liquidity_provider_usdc_ata.to_account_info(),
            mint: ctx.accounts.usdc_mint.to_account_info(),
            to: ctx.accounts.pool_vault.to_account_info(),
            authority: ctx.accounts.liquidity_provider.to_account_info(),
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer_checked(cpi_context, amount, ctx.accounts.usdc_mint.decimals)?;

        // Initialize LP NFT metadata
        ctx.accounts.nft_metadata.pool = ctx.accounts.pool.key();
        ctx.accounts.nft_metadata.mint = ctx.accounts.nft_mint.key();
        ctx.accounts.nft_metadata.token_account = ctx.accounts.liquidity_provider_token_ata.key();
        ctx.accounts.nft_metadata.owner = ctx.accounts.liquidity_provider.key();
        ctx.accounts.nft_metadata.principal_amount = amount;
        ctx.accounts.nft_metadata.principal_redeemed = 0;
        ctx.accounts.nft_metadata.reward_debt = initial_reward_debt;
        ctx.accounts.nft_metadata.created_at = current_time;
        ctx.accounts.nft_metadata.last_yield_payout_time = current_time;
        ctx.accounts.nft_metadata.bump = ctx.bumps.nft_metadata;

        // Create metadata account using Anchor SPL CPI
        let creators = vec![Creator {
            address: ctx.accounts.pool.key(),
            verified: false,
            share: 100,
        }];

        // Simplified URI and metadata to save compute units
        let position_number = ctx.accounts.pool.total_positions;

        // Optimized URI creation using unsafe Rust for manual memory management
        let metadata_uri = unsafe {
            // Pre-calculate the total length needed
            let base_uri = "https://decentral.io/metadata/lp/";
            let pool_key_str = ctx.accounts.pool.key().to_string();
            let mint_key_str = ctx.accounts.nft_mint.key().to_string();
            let amount_str = amount.to_string();
            let timestamp_str = current_time.to_string();
            let position_str = position_number.to_string();
            
            // Calculate total capacity needed (avoiding reallocation)
            let total_len = base_uri.len() 
                + pool_key_str.len() + 1  // +1 for '/'
                + mint_key_str.len() + 1
                + amount_str.len() + 1  
                + timestamp_str.len() + 1
                + position_str.len();
            
            // Create Vec<u8> with exact capacity (no reallocations)
            let mut uri_bytes = Vec::with_capacity(total_len);
            
            // Use ptr::copy_nonoverlapping for direct memory manipulation
            let uri_ptr: *mut u8 = uri_bytes.as_mut_ptr();
            let mut offset = 0;
            
            // Copy base URI
            std::ptr::copy_nonoverlapping(
                base_uri.as_ptr(),
                uri_ptr.add(offset),
                base_uri.len()
            );
            offset += base_uri.len();
            
            // Helper macro to copy string + separator
            macro_rules! copy_with_sep {
                ($src:expr) => {
                    std::ptr::copy_nonoverlapping(
                        $src.as_ptr(),
                        uri_ptr.add(offset),
                        $src.len()
                    );
                    offset += $src.len();
                    
                    // Add separator '/'
                    *uri_ptr.add(offset) = b'/';
                    offset += 1;
                };
            }
            
            copy_with_sep!(pool_key_str);
            copy_with_sep!(mint_key_str);
            copy_with_sep!(amount_str);
            copy_with_sep!(timestamp_str);
            
            // Copy position number (no separator at end)
            std::ptr::copy_nonoverlapping(
                position_str.as_ptr(),
                uri_ptr.add(offset),
                position_str.len()
            );
            offset += position_str.len();
            
            // Set the actual length of the Vec
            uri_bytes.set_len(offset);
            
            // Convert Vec<u8> to String (we know it's valid UTF-8)
            String::from_utf8_unchecked(uri_bytes)
        };

        let data_v2 = DataV2 {
            name: format!("DLP #{}", position_number),
            symbol: "DLP".to_string(),
            uri: metadata_uri,
            seller_fee_basis_points: 0,
            creators: Some(creators),
            collection: None,
            uses: None,
        };

        let create_metadata_cpi_context = CpiContext::new(
            ctx.accounts.metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata.to_account_info(),
                mint: ctx.accounts.nft_mint.to_account_info(),
                mint_authority: ctx.accounts.liquidity_provider.to_account_info(),
                payer: ctx.accounts.liquidity_provider.to_account_info(),
                update_authority: ctx.accounts.liquidity_provider.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        );

        create_metadata_accounts_v3(create_metadata_cpi_context, data_v2, true, true, None)?;

        // Mint the NFT token BEFORE creating master edition (Metaplex requires exactly 1 token)
        let mint_cpi_context = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.nft_mint.to_account_info(),
                to: ctx.accounts.liquidity_provider_token_ata.to_account_info(),
                authority: ctx.accounts.liquidity_provider.to_account_info(),
            },
        );
        mint_to(mint_cpi_context, 1)?;

        // Now create master edition (requires exactly 1 token in circulation)
        let create_master_edition_ctx = CpiContext::new(
            ctx.accounts.metadata_program.to_account_info(),
            CreateMasterEditionV3 {
                edition: ctx.accounts.master_edition.to_account_info(),
                mint: ctx.accounts.nft_mint.to_account_info(),
                update_authority: ctx.accounts.liquidity_provider.to_account_info(),
                mint_authority: ctx.accounts.liquidity_provider.to_account_info(),
                payer: ctx.accounts.liquidity_provider.to_account_info(),
                metadata: ctx.accounts.metadata.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        );

        create_master_edition_v3(create_master_edition_ctx, Some(0))?;

        // Update pool state
        ctx.accounts.pool.total_deposits = ctx
            .accounts
            .pool
            .total_deposits
            .checked_add(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;
        ctx.accounts.pool.total_positions = ctx
            .accounts
            .pool
            .total_positions
            .checked_add(1)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        Ok(())
    }
}
