use anchor_lang::prelude::*;
use anchor_spl::token::Token;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct Shutdown<'info> {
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

impl<'info> Shutdown<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Check if pool is already shut down
        require!(!self.pool.is_shutdown(), ErrorCode::PoolAlreadyShutdown);

        // Verify admin has Admin role
        require!(
            self.admin_role_assignment.role == Role::Admin,
            ErrorCode::Unauthorized
        );

        // Shutdown the pool permanently
        self.pool.is_shutdown = true;

        msg!("Pool permanently shut down by {}", self.admin.key());

        Ok(())
    }
}
