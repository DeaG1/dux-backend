use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct GetPoolCount<'info> {
    pub pool_registry: Account<'info, PoolRegistry>,
}

impl<'info> GetPoolCount<'info> {
    pub fn execute(&self) -> Result<u64> {
        Ok(self.pool_registry.pools.len() as u64)
    }
}
