use crate::{errors::ErrorCode, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct SetPoolToken<'info> {
    /// The pool registry that stores factory configuration
    #[account(
        mut,
        seeds = [b"pool_registry"],
        bump,
    )]
    pub pool_registry: Account<'info, PoolRegistry>,

    /// The admin authority that can update the pool token
    #[account(
        constraint = admin.key() == pool_registry.authority @ ErrorCode::Unauthorized
    )]
    pub admin: Signer<'info>,
}

impl<'info> SetPoolToken<'info> {
    pub fn execute(&mut self, new_pool_token: Pubkey) -> Result<()> {
        // Validate the new pool token is not the default pubkey
        require!(
            new_pool_token != Pubkey::default(),
            ErrorCode::InvalidTokenAccount
        );

        // Update the pool token collection address
        self.pool_registry.pool_token_collection = new_pool_token;

        msg!("Pool token collection updated to: {}", new_pool_token);
        Ok(())
    }
}
