use crate::{errors::ErrorCode, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct SetPoolImplementation<'info> {
    /// The pool registry that stores factory configuration
    #[account(
        mut,
        seeds = [b"pool_registry"],
        bump,
    )]
    pub pool_registry: Account<'info, PoolRegistry>,

    /// The admin authority that can update the pool implementation
    #[account(
        constraint = admin.key() == pool_registry.authority @ ErrorCode::Unauthorized
    )]
    pub admin: Signer<'info>,
}

impl<'info> SetPoolImplementation<'info> {
    pub fn execute(&mut self, new_implementation: Pubkey) -> Result<()> {
        // Validate the new implementation is not the default pubkey
        require!(
            new_implementation != Pubkey::default(),
            ErrorCode::InvalidPool
        );

        // Update the pool implementation program ID
        self.pool_registry.pool_implementation = new_implementation;

        msg!("Pool implementation updated to: {}", new_implementation);
        Ok(())
    }
}
