use crate::{
    errors::ErrorCode,
    utils::{calculate_reward_per_share_increase, calculate_yield},
};
use anchor_lang::prelude::*;

/// Represents an investment pool
#[account]
#[derive(Default)]
pub struct DecentralPool {
    /// The factory that created this pool (32 bytes)
    pub factory: Pubkey,

    /// The authority that can manage the pool (32 bytes)
    pub authority: Pubkey,

    /// The mint of the stablecoin used in this pool (32 bytes)
    pub stablecoin_mint: Pubkey,

    /// The decimals of the stablecoin (1 byte)
    pub stablecoin_decimals: u8,

    /// The token account holding the pool's stablecoin reserves (32 bytes)
    pub stablecoin_vault: Pubkey,

    /// The fixed APY in basis points (e.g., 1800 for 18%) (16 bytes)
    pub fixed_apy_basis_points: u128,

    /// The fixed APY scaled by WAD (1e18) (16 bytes)
    pub fixed_apy_wad: u128,

    /// The daily interest rate scaled by WAD (16 bytes)
    pub fixed_daily_rate_wad: u128,

    /// Payment frequency in seconds (8 bytes)
    pub payment_frequency_seconds: u64,

    /// Minimum investment period in seconds (8 bytes)
    pub minimum_investment_period_seconds: u64,

    /// Principal withdrawal delay in seconds (8 bytes)
    pub principal_withdrawal_delay_seconds: u64,

    /// Minimum investment amount in stablecoin base units (8 bytes)
    pub minimum_investment_amount: u64,

    /// Maximum investment amount in stablecoin base units (8 bytes)
    pub maximum_investment_amount: u64,

    /// Total principal shares currently in the pool (8 bytes)
    pub total_principal_shares: u64,

    /// Cumulative reward per share (scaled by REWARD_PRECISION) (16 bytes)
    pub cumulative_reward_per_share: u128,

    /// Last update timestamp for reward calculations (8 bytes)
    pub last_update_time: i64,

    /// Whether the pool is paused (1 byte)
    pub is_paused: bool,

    /// Whether the pool is shutdown (1 byte)
    pub is_shutdown: bool,

    /// The total amount of stablecoins deposited in the pool (8 bytes)
    pub total_deposits: u64,

    /// The total number of LP positions created (8 bytes)
    pub total_positions: u64,

    /// The NFT collection address for LP positions (32 bytes)
    pub collection: Pubkey,

    /// The NFT collection authority (32 bytes)
    pub collection_authority: Pubkey,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

impl DecentralPool {
    /// Size of the Pool account in bytes
    pub const LEN: usize = 8 + // discriminator
        32 + // factory
        32 + // authority
        32 + // stablecoin_mint
        1 + // stablecoin_decimals
        32 + // stablecoin_vault
        16 + // fixed_apy_basis_points
        16 + // fixed_apy_wad
        16 + // fixed_daily_rate_wad
        8 + // payment_frequency_seconds
        8 + // minimum_investment_period_seconds
        8 + // principal_withdrawal_delay_seconds
        8 + // minimum_investment_amount
        8 + // maximum_investment_amount
        8 + // total_principal_shares
        16 + // cumulative_reward_per_share
        8 + // last_update_time
        1 + // is_paused
        1 + // is_shutdown
        8 + // total_deposits
        8 + // total_positions
        32 + // collection
        32 + // collection_authority
        1; // bump

    /// Calculate the daily rate from the APY
    pub fn calculate_daily_rate(&self) -> u128 {
        // APY / 365 days
        self.fixed_apy_wad.checked_div(365).unwrap_or(0)
    }

    /// Check if the pool is paused
    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    /// Check if the pool is shutdown
    pub fn is_shutdown(&self) -> bool {
        self.is_shutdown
    }

    /// Calculate the current reward per share following Ethereum spec
    pub fn calculate_reward_per_share(&self, current_time: i64) -> Result<u128> {
        let time_elapsed = current_time
            .checked_sub(self.last_update_time)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        if time_elapsed <= 0 || self.total_principal_shares == 0 {
            return Ok(self.cumulative_reward_per_share);
        }

        // Calculate reward accrued using the same logic as Ethereum spec
        let reward_accrued = calculate_yield(
            self.total_principal_shares,
            self.fixed_apy_wad,
            self.last_update_time,
            current_time,
        )?;

        if reward_accrued == 0 {
            return Ok(self.cumulative_reward_per_share);
        }

        // Calculate reward increase per share following Ethereum spec
        let reward_increase_per_share =
            calculate_reward_per_share_increase(reward_accrued, self.total_principal_shares)?;

        Ok(self
            .cumulative_reward_per_share
            .checked_add(reward_increase_per_share)
            .ok_or(ErrorCode::ArithmeticOverflow)?)
    }

    /// Get the minimum investment timestamp
    pub fn get_minimum_investment_timestamp(&self) -> Result<i64> {
        Clock::get()?
            .unix_timestamp
            .checked_add(self.minimum_investment_period_seconds as i64)
            .ok_or(Error::from(ErrorCode::ArithmeticOverflow))
    }

    /// Update the pool's reward state
    pub fn update_reward_state(&mut self) -> Result<()> {
        let current_time = Clock::get()?.unix_timestamp;
        let current_reward_per_share = self.calculate_reward_per_share(current_time)?;
        self.cumulative_reward_per_share = current_reward_per_share;
        self.last_update_time = current_time;
        Ok(())
    }
}
