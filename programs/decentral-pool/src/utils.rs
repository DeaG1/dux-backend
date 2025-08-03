use crate::errors::ErrorCode;
use anchor_lang::prelude::*;

/// Precision for reward calculations (27 decimal places) - matches Ethereum spec
pub const REWARD_PRECISION: u128 = 1_000_000_000_000_000_000_000_000_000; // 1e27

/// WAD precision for financial calculations (18 decimal places) - matches Ethereum spec  
pub const WAD: u128 = 1_000_000_000_000_000_000; // 1e18

/// Basis points denominator
pub const BASIS_POINTS_DENOMINATOR: u128 = 10_000;

/// Seconds per year
pub const SECONDS_PER_YEAR: u128 = 31_536_000; // 365 * 24 * 60 * 60

/// Calculate the daily rate from APY
pub fn calculate_daily_rate(apy_wad: u128) -> u128 {
    apy_wad.checked_div(365).unwrap_or(0)
}

/// Calculate yield for a given principal and time period following Ethereum spec
/// Yield = Principal * APY * TimeFraction
pub fn calculate_yield(
    principal: u64,
    apy_wad: u128, // APY already scaled by WAD (1e18)
    start_time: i64,
    end_time: i64,
) -> Result<u64> {
    let time_difference = end_time
        .checked_sub(start_time)
        .ok_or(ErrorCode::ArithmeticOverflow)?;

    if time_difference <= 0 {
        return Ok(0);
    }

    // Calculate time fraction scaled by WAD: (time_elapsed * WAD) / SECONDS_PER_YEAR
    let time_fraction_wad = (time_difference as u128)
        .checked_mul(WAD)
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_div(SECONDS_PER_YEAR)
        .ok_or(ErrorCode::ArithmeticOverflow)?;

    // Calculate yield: principal * (apy_wad / WAD) * (time_fraction_wad / WAD)
    // This follows the Ethereum spec: principal.mulWadDown(apy_wad).mulWadDown(time_fraction_wad)
    let yield_amount = (principal as u128)
        .checked_mul(apy_wad)
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_div(WAD) // Remove APY WAD scaling
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_mul(time_fraction_wad)
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_div(WAD) // Remove time fraction WAD scaling
        .ok_or(ErrorCode::ArithmeticOverflow)?;

    Ok(yield_amount as u64)
}

/// Calculate the reward per share increase following Ethereum spec
/// Returns (reward_accrued * REWARD_PRECISION) / total_shares
pub fn calculate_reward_per_share_increase(reward_accrued: u64, total_shares: u64) -> Result<u128> {
    if total_shares == 0 {
        return Ok(0);
    }

    Ok((reward_accrued as u128)
        .checked_mul(REWARD_PRECISION) // Use REWARD_PRECISION (1e27) as per spec
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_div(total_shares as u128)
        .ok_or(ErrorCode::ArithmeticOverflow)?)
}

/// Calculate pending reward for a position
pub fn calculate_pending_reward(
    shares: u64,
    reward_per_share: u128,
    reward_debt: u128,
) -> Result<u64> {
    let pending_reward = (shares as u128)
        .checked_mul(reward_per_share)
        .ok_or(ErrorCode::ArithmeticOverflow)?
        .checked_sub(reward_debt)
        .ok_or(ErrorCode::ArithmeticOverflow)?;

    Ok(pending_reward as u64)
}
