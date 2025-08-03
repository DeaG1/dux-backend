use crate::errors::ErrorCode;
use crate::state::*;
use crate::utils::{calculate_reward_per_share_increase, calculate_yield, REWARD_PRECISION};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct PendingRewards<'info> {
    pub pool: Account<'info, DecentralPool>,
    pub nft_metadata: Account<'info, PoolTokenMetadata>,
}

impl<'info> PendingRewards<'info> {
    pub fn execute(&self) -> Result<u64> {
        require!(
            self.nft_metadata.pool == self.pool.key(),
            ErrorCode::TokenBelongsToAnotherPool
        );

        let current_time = Clock::get()?.unix_timestamp as i64;
        let total_principal_shares = self.pool.total_principal_shares;
        let mut cumulative_reward_per_share = self.pool.cumulative_reward_per_share;
        let last_update_time = self.pool.last_update_time;

        if total_principal_shares > 0 && current_time > last_update_time {
            let reward_accrued = calculate_yield(
                total_principal_shares,
                self.pool.fixed_apy_wad, // Use WAD-scaled APY, not basis points
                last_update_time,
                current_time,
            )?;
            if reward_accrued > 0 {
                let reward_increase_per_share =
                    calculate_reward_per_share_increase(reward_accrued, total_principal_shares)?;
                cumulative_reward_per_share = cumulative_reward_per_share
                    .checked_add(reward_increase_per_share)
                    .ok_or(ErrorCode::ArithmeticOverflow)?;
            }
        }

        let total_earned_scaled = (self.nft_metadata.principal_amount as u128)
            .checked_mul(cumulative_reward_per_share)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        if total_earned_scaled <= (self.nft_metadata.reward_debt as u128) {
            return Ok(0);
        }

        let pending_rewards_scaled = total_earned_scaled
            .checked_sub(self.nft_metadata.reward_debt as u128)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        Ok((pending_rewards_scaled / REWARD_PRECISION) as u64)
    }
}
