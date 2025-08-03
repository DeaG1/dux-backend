use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{burn, transfer_checked, Burn, Mint, Token, TokenAccount, TransferChecked},
};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct ExecutePrincipalWithdrawal<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The NFT mint for the LP position
    pub nft_mint: Account<'info, Mint>,

    /// The metadata account for the LP position
    #[account(
        mut,
        seeds = [
            b"lp_nft",
            pool.key().as_ref(),
            nft_mint.key().as_ref(),
        ],
        bump = nft_metadata.bump,
    )]
    pub nft_metadata: Account<'info, PoolTokenMetadata>,

    /// The withdrawal request to be executed
    #[account(
        mut,
        seeds = [
            b"principal_withdrawal",
            pool.key().as_ref(),
            nft_mint.key().as_ref(),
        ],
        bump = withdrawal_request.bump,
    )]
    pub withdrawal_request: Account<'info, PrincipalWithdrawalRequest>,

    /// The user's token account to receive the withdrawal
    #[account(mut)]
    pub liquidity_provider_usdc_ata: Account<'info, TokenAccount>,

    /// The pool's vault to send the withdrawal from
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,

    /// The mint of the token being withdrawn
    pub usdc_mint: Account<'info, Mint>,

    /// The user executing the withdrawal
    #[account(
        mut,
        constraint = liquidity_provider.key() == withdrawal_request.owner @ ErrorCode::Unauthorized
    )]
    pub liquidity_provider: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> ExecutePrincipalWithdrawal<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Check if request is approved
        require!(
            self.withdrawal_request.is_approved,
            ErrorCode::WithdrawalNotApproved
        );

        // Check if request is already executed
        require!(
            !self.withdrawal_request.is_executed,
            ErrorCode::WithdrawalAlreadyExecuted
        );

        // Check if pool has enough liquidity
        require!(
            self.pool_vault.amount >= self.withdrawal_request.amount,
            ErrorCode::InsufficientLiquidity
        );

        // Transfer tokens from pool vault to user using transfer_checked
        let mint_key = self.usdc_mint.key();
        let pool_seeds = &[b"pool", mint_key.as_ref(), &[self.pool.bump]];
        let pool_signer = &[&pool_seeds[..]];

        let cpi_program = self.token_program.to_account_info();
        let cpi_accounts = TransferChecked {
            from: self.pool_vault.to_account_info(),
            mint: self.usdc_mint.to_account_info(),
            to: self.liquidity_provider_usdc_ata.to_account_info(),
            authority: self.pool.to_account_info(),
        };

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, pool_signer);
        transfer_checked(
            cpi_context,
            self.withdrawal_request.amount,
            self.usdc_mint.decimals,
        )?;

        // Record principal redemption in LP NFT metadata
        self.nft_metadata
            .record_principal_redemption(self.withdrawal_request.amount)?;

        // Update pool state
        self.pool.total_deposits = self
            .pool
            .total_deposits
            .checked_sub(self.withdrawal_request.amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        // Mark withdrawal request as executed
        self.withdrawal_request.is_executed = true;

        // If position is fully redeemed, burn the NFT
        if self.nft_metadata.is_fully_redeemed() {
            let burn_ctx = CpiContext::new(
                self.token_program.to_account_info(),
                Burn {
                    mint: self.nft_mint.to_account_info(),
                    from: self.liquidity_provider.to_account_info(),
                    authority: self.pool.to_account_info(),
                },
            );
            burn(burn_ctx, 1)?;
        }

        Ok(())
    }
}
