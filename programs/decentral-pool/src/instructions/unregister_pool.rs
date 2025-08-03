use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct UnregisterPool<'info> {
    #[account(mut)]
    pub pool_registry: Account<'info, PoolRegistry>,

    /// The pool to unregister
    pub pool: Account<'info, DecentralPool>,

    /// The admin unregistering the pool (must be the pool registry authority)
    #[account(
        constraint = admin.key() == pool_registry.authority @ ErrorCode::Unauthorized
    )]
    pub admin: Signer<'info>,
}

impl<'info> UnregisterPool<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Remove pool from registry
        if let Some(pos) = self
            .pool_registry
            .pools
            .iter()
            .position(|&x| x == self.pool.key())
        {
            self.pool_registry.pools.remove(pos);
        }

        msg!(
            "Pool {} unregistered by {}",
            self.pool.key(),
            self.admin.key()
        );

        Ok(())
    }
}
