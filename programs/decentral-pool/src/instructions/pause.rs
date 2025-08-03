use crate::{errors::ErrorCode, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::Token;

#[derive(Accounts)]
pub struct Pause<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The admin (must have Admin role)
    #[account(mut)]
    pub admin: Signer<'info>,

    /// Required for admin role validation
    #[account(
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::Admin.to_bytes(),
            admin.key().as_ref()
        ],
        bump,
    )]
    pub admin_role_assignment: Account<'info, RoleAssignment>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

impl<'info> Pause<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Check if pool is already paused
        require!(!self.pool.is_paused(), ErrorCode::PoolAlreadyPaused);

        // Verify admin has Admin role
        require!(
            self.admin_role_assignment.role == Role::Admin,
            ErrorCode::Unauthorized
        );

        // Pause the pool
        self.pool.is_paused = true;

        msg!("Pool paused by {}", self.admin.key());

        Ok(())
    }
}
