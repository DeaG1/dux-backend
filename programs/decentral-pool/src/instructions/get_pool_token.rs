use crate::errors::ErrorCode;
use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct GetPoolToken<'info> {
    pub pool_registry: Account<'info, PoolRegistry>,
}

impl<'info> GetPoolToken<'info> {
    pub fn execute(&self, pool_index: u64) -> Result<Pubkey> {
        let index = pool_index as usize;
        require!(
            index < self.pool_registry.pools.len(),
            ErrorCode::InvalidPool
        );
        Ok(self.pool_registry.pools[index])
    }
}
