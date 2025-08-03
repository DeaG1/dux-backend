use anchor_lang::prelude::*;
use anchor_spl::metadata::{Metadata, MetadataAccount};
use anchor_spl::token::{burn, close_account, Burn, CloseAccount, Mint, Token, TokenAccount};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct BurnNft<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The NFT mint to burn
    #[account(mut)]
    pub nft_mint: Account<'info, Mint>,

    /// The LP NFT metadata account
    #[account(
        mut,
        seeds = [
            b"lp_nft",
            pool.key().as_ref(),
            nft_mint.key().as_ref(),
        ],
        bump = nft_metadata.bump,
        close = owner,
    )]
    pub nft_metadata: Account<'info, PoolTokenMetadata>,

    /// The token account holding the NFT
    #[account(
        mut,
        constraint = nft_ata.mint == nft_mint.key(),
        constraint = nft_ata.owner == owner.key(),
        constraint = nft_ata.amount == 1,
    )]
    pub nft_ata: Account<'info, TokenAccount>,

    /// The metadata account for the NFT
    #[account(
        mut,
        seeds = [
            b"metadata",
            metadata_program.key().as_ref(),
            nft_mint.key().as_ref()
        ],
        seeds::program = metadata_program.key(),
        bump,
    )]
    pub metadata_account: Account<'info, MetadataAccount>,

    /// The owner of the NFT (can be the owner or admin with NftBurner role)
    #[account(mut)]
    pub owner: Signer<'info>,

    /// Optional: NftBurner role assignment if admin is burning (not required if owner is burning)
    /// CHECK: This is optional and validated in the instruction logic
    pub nft_burner_role_assignment: Option<Account<'info, RoleAssignment>>,

    pub token_program: Program<'info, Token>,
    pub metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
}

impl<'info> BurnNft<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Check if position is fully redeemed
        require!(
            self.nft_metadata.is_fully_redeemed(),
            ErrorCode::PositionNotFullyRedeemed
        );

        // Verify either:
        // 1. Owner is burning their own NFT, OR
        // 2. Admin with NftBurner role is burning the NFT
        let is_owner = self.owner.key() == self.nft_metadata.owner;
        let is_nft_burner = if let Some(burner_role) = &self.nft_burner_role_assignment {
            burner_role.role == Role::NftBurner && burner_role.assignee == self.owner.key()
        } else {
            false
        };

        require!(is_owner || is_nft_burner, ErrorCode::Unauthorized);

        // First burn the NFT token (reduce supply to 0)
        let burn_cpi = CpiContext::new(
            self.token_program.to_account_info(),
            Burn {
                mint: self.nft_mint.to_account_info(),
                from: self.nft_ata.to_account_info(),
                authority: self.owner.to_account_info(),
            },
        );
        burn(burn_cpi, 1)?;

        // Then close the token account (returns rent)
        let close_token_cpi = CpiContext::new(
            self.token_program.to_account_info(),
            CloseAccount {
                account: self.nft_ata.to_account_info(),
                destination: self.owner.to_account_info(),
                authority: self.owner.to_account_info(),
            },
        );
        close_account(close_token_cpi)?;

        msg!(
            "NFT burned: {} for fully redeemed position",
            self.nft_mint.key()
        );

        // LP NFT metadata account will be closed by the constraint
        Ok(())
    }
}
