use anchor_lang::prelude::*;

#[account]
pub struct PoolRegistry {
    pub authority: Pubkey,
    pub bump: u8,
    pub pools: Vec<Pubkey>,
    pub pool_token_mint: Pubkey,
    pub pool_token_collection: Pubkey,
    pub pool_implementation: Pubkey,
}

impl PoolRegistry {
    pub const LEN: usize = 8 + // discriminator
        32 + // authority
        1 + // bump
        4 + // vec length prefix
        32 + // pool_token_min
        32 + // pool_token_collection
        32 + // pool_implementation
        32 * 100; // space for up to 100 pools

    pub fn add_pool(&mut self, pool: Pubkey) -> Result<()> {
        if !self.pools.contains(&pool) {
            self.pools.push(pool);
        }
        Ok(())
    }

    pub fn remove_pool(&mut self, pool: Pubkey) -> Result<()> {
        if let Some(pos) = self.pools.iter().position(|x| *x == pool) {
            self.pools.remove(pos);
        }
        Ok(())
    }

    pub fn get_pools(&self) -> &Vec<Pubkey> {
        &self.pools
    }

    pub fn pool_count(&self) -> usize {
        self.pools.len()
    }

    pub fn set_pool_implementation(&mut self, new_implementation: Pubkey) -> Result<()> {
        self.pool_implementation = new_implementation;
        Ok(())
    }

    pub fn set_pool_token_collection(&mut self, new_pool_token: Pubkey) -> Result<()> {
        self.pool_token_collection = new_pool_token;
        Ok(())
    }

    pub fn get_pool_implementation(&self) -> Pubkey {
        self.pool_implementation
    }

    pub fn get_pool_token_collection(&self) -> Pubkey {
        self.pool_token_collection
    }
}
