use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct GetPools<'info> {
    pub pool_registry: Account<'info, PoolRegistry>,
}

impl<'info> GetPools<'info> {
    pub fn execute(&self) -> Result<Vec<Pubkey>> {
        Ok(self.pool_registry.pools.clone())
    }
}
