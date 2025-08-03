use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct ApprovePrincipalWithdrawal<'info> {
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

    /// The withdrawal request to be approved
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

    /// The approver (must have Approver role)
    pub approver: Signer<'info>,

    /// Required for approver role validation
    #[account(
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::Approver.to_bytes(),
            approver.key().as_ref()
        ],
        bump,
    )]
    pub approver_role_assignment: Account<'info, RoleAssignment>,

    pub system_program: Program<'info, System>,
}

impl<'info> ApprovePrincipalWithdrawal<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Verify approver has Approver role (account constraint handles this)
        require!(
            self.approver_role_assignment.role == Role::Approver,
            ErrorCode::Unauthorized
        );

        // Check if request is already approved
        require!(
            !self.withdrawal_request.is_approved,
            ErrorCode::WithdrawalAlreadyApproved
        );

        // Check if request is already executed
        require!(
            !self.withdrawal_request.is_executed,
            ErrorCode::WithdrawalAlreadyExecuted
        );

        // Approve the withdrawal request
        self.withdrawal_request.is_approved = true;

        msg!("Principal withdrawal approved by {}", self.approver.key());

        Ok(())
    }
}
