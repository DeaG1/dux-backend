use crate::{errors::ErrorCode, utils::REWARD_PRECISION};
use anchor_lang::prelude::*;

/// Represents the metadata for an LP NFT
#[account]
#[derive(Default)]
pub struct PoolTokenMetadata {
    /// The pool this NFT belongs to (32 bytes)
    pub pool: Pubkey,

    /// The mint of the NFT (32 bytes)
    pub mint: Pubkey,

    /// The metadata PDA for this NFT (32 bytes)
    pub metadata: Pubkey,

    /// The master edition PDA for this NFT (32 bytes)
    pub master_edition: Pubkey,

    /// The token account holding the NFT (32 bytes)
    pub token_account: Pubkey,

    /// The owner of the NFT (32 bytes)
    pub owner: Pubkey,

    /// Initial principal amount deposited (8 bytes)
    pub principal_amount: u64,

    /// Principal amount already withdrawn (8 bytes)
    pub principal_redeemed: u64,

    /// Accumulated rewards already accounted for (scaled by REWARD_PRECISION) (16 bytes)
    pub reward_debt: u128,

    /// Timestamp when the position was created (8 bytes)
    pub created_at: i64,

    /// Timestamp of last yield payout (8 bytes)
    pub last_yield_payout_time: i64,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

/// Represents the NFT collection configuration
#[account]
#[derive(Default)]
pub struct PoolTokenCollection {
    /// The pool this collection belongs to (32 bytes)
    pub pool: Pubkey,

    /// The next token ID to be minted (8 bytes)
    pub next_token_id: u64,

    /// The base URI for token metadata (variable length)
    pub base_uri: String,

    /// The collection authority (32 bytes)
    pub authority: Pubkey,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

impl PoolTokenMetadata {
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        32 + // mint
        32 + // metadata
        32 + // master_edition
        32 + // token_account
        32 + // owner
        8 + // principal_amount
        8 + // principal_redeemed
        16 + // reward_debt
        8 + // created_at
        8 + // last_yield_payout_time
        1; // bump

    /// Calculate pending rewards for this LP position following Ethereum spec
    pub fn calculate_pending_rewards(&self, current_reward_per_share: u128) -> Result<u64> {
        let total_earned_scaled = (self.principal_amount as u128)
            .checked_mul(current_reward_per_share)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        if total_earned_scaled <= self.reward_debt {
            return Ok(0);
        }

        let pending_rewards_scaled = total_earned_scaled
            .checked_sub(self.reward_debt)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        // Convert from REWARD_PRECISION scaling (1e27) to actual amount
        let pending_rewards = pending_rewards_scaled
            .checked_div(REWARD_PRECISION)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        Ok(pending_rewards as u64)
    }

    /// Check if the position is fully redeemed
    pub fn is_fully_redeemed(&self) -> bool {
        self.principal_redeemed >= self.principal_amount
    }

    /// Get remaining principal amount
    pub fn get_remaining_principal(&self) -> Result<u64> {
        self.principal_amount
            .checked_sub(self.principal_redeemed)
            .ok_or(Error::from(ErrorCode::ArithmeticOverflow))
    }

    /// Update the reward debt for this position
    pub fn update_reward_debt(&mut self, new_reward_debt: u128) -> Result<()> {
        self.reward_debt = new_reward_debt;
        Ok(())
    }

    /// Record principal redemption
    pub fn record_principal_redemption(&mut self, amount: u64) -> Result<()> {
        self.principal_redeemed = self
            .principal_redeemed
            .checked_add(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;
        Ok(())
    }

    /// Update last yield payout time
    pub fn update_last_yield_payout_time(&mut self, timestamp: i64) -> Result<()> {
        self.last_yield_payout_time = timestamp;
        Ok(())
    }
}

impl PoolTokenCollection {
    /// Get the next token ID and increment the counter
    pub fn get_next_token_id(&mut self) -> Result<u64> {
        let token_id = self.next_token_id;
        self.next_token_id = self
            .next_token_id
            .checked_add(1)
            .ok_or(ErrorCode::ArithmeticOverflow)?;
        Ok(token_id)
    }

    /// Set the base URI for token metadata
    pub fn set_base_uri(&mut self, base_uri: String) -> Result<()> {
        self.base_uri = base_uri;
        Ok(())
    }

    /// Get the full URI for a token
    pub fn get_token_uri(&self, token_id: u64) -> String {
        format!("{}{}", self.base_uri, token_id)
    }

    /// Check if a pool is registered
    pub fn is_pool_registered(&self, pool: &Pubkey) -> bool {
        self.pool == *pool
    }
}
