use crate::errors::ErrorCode;
use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::token::Token;

#[derive(Accounts)]
pub struct RegisterPool<'info> {
    #[account(mut)]
    pub pool_registry: Account<'info, PoolRegistry>,

    /// The pool to register
    pub pool: Account<'info, DecentralPool>,

    /// The admin registering the pool (must have PoolCreator role)
    pub admin: Signer<'info>,

    /// Required for PoolCreator role validation  
    #[account(
        seeds = [
            b"role_assignment",
            pool_registry.key().as_ref(),
            Role::PoolCreator.to_bytes(),
            admin.key().as_ref()
        ],
        bump,
    )]
    pub pool_creator_role_assignment: Account<'info, RoleAssignment>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

impl<'info> RegisterPool<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Verify admin has PoolCreator role
        require!(
            self.pool_creator_role_assignment.role == Role::PoolCreator,
            ErrorCode::Unauthorized
        );

        // Add pool to registry
        self.pool_registry.pools.push(self.pool.key());

        msg!(
            "Pool {} registered by {} with PoolCreator role",
            self.pool.key(),
            self.admin.key()
        );

        Ok(())
    }
}
