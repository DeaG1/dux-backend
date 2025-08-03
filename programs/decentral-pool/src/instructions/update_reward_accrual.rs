use crate::errors::ErrorCode;
use crate::state::*;
use crate::utils::{calculate_reward_per_share_increase, calculate_yield};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct UpdateRewardAccrual<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,
}

impl<'info> UpdateRewardAccrual<'info> {
    pub fn execute(&mut self) -> Result<u64> {
        let current_time = Clock::get()?.unix_timestamp as i64;
        let last_update_time = self.pool.last_update_time;
        let total_principal_shares = self.pool.total_principal_shares;

        if total_principal_shares == 0 || current_time <= last_update_time {
            self.pool.last_update_time = current_time;
            return Ok(0);
        }

        // let time_elapsed = current_time - last_update_time;
        let reward_accrued = calculate_yield(
            total_principal_shares,
            self.pool.fixed_apy_wad, // Use WAD-scaled APY, not basis points
            last_update_time,
            current_time,
        )?;

        if reward_accrued > 0 {
            let reward_increase_per_share =
                calculate_reward_per_share_increase(reward_accrued, total_principal_shares)?;
            self.pool.cumulative_reward_per_share = self
                .pool
                .cumulative_reward_per_share
                .checked_add(reward_increase_per_share)
                .ok_or(ErrorCode::ArithmeticOverflow)?;
        }

        self.pool.last_update_time = current_time;
        Ok(reward_accrued)
    }
}
