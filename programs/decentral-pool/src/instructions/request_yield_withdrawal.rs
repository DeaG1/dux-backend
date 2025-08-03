use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct RequestYieldWithdrawal<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The NFT mint for the LP position
    pub nft_mint: Account<'info, Mint>,

    /// The metadata account for the LP position
    #[account(
        mut,
        seeds = [
            b"lp_nft",
            pool.key().as_ref(),
            nft_mint.key().as_ref(),
        ],
        bump = nft_metadata.bump,
    )]
    pub nft_metadata: Account<'info, PoolTokenMetadata>,

    /// The withdrawal request account to be created
    #[account(
        init,
        payer = liquidity_provider,
        space = YieldWithdrawalRequest::LEN,
        seeds = [
            b"yield_withdrawal",
            pool.key().as_ref(),
            nft_mint.key().as_ref(),
        ],
        bump,
    )]
    pub withdrawal_request: Account<'info, YieldWithdrawalRequest>,

    /// The user requesting the withdrawal
    #[account(mut)]
    pub liquidity_provider: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

impl<'info> RequestYieldWithdrawal<'info> {
    pub fn execute(&mut self, withdrawal_request_bump: u8) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        let current_time = Clock::get()?.unix_timestamp;
        let time_since_last_payout = current_time - self.nft_metadata.last_yield_payout_time;
        require!(
            time_since_last_payout >= self.pool.payment_frequency_seconds as i64,
            ErrorCode::PaymentFrequencyNotMet
        );

        // Calculate pending rewards
        let current_reward_per_share = self.pool.calculate_reward_per_share(current_time)?;
        let pending_rewards = self
            .nft_metadata
            .calculate_pending_rewards(current_reward_per_share)?;

        // Check if there are any rewards to withdraw
        require!(pending_rewards > 0, ErrorCode::NoRewardsToWithdraw);

        // Initialize withdrawal request
        self.withdrawal_request.pool = self.pool.key();
        self.withdrawal_request.nft_mint = self.nft_mint.key();
        self.withdrawal_request.owner = self.liquidity_provider.key();
        self.withdrawal_request.amount = pending_rewards;
        self.withdrawal_request.created_at = Clock::get()?.unix_timestamp;
        self.withdrawal_request.is_approved = false;
        self.withdrawal_request.is_executed = false;
        self.withdrawal_request.bump = withdrawal_request_bump;

        // Update LP NFT metadata
        self.nft_metadata.reward_debt = (self.nft_metadata.principal_amount as u128)
            .checked_mul(current_reward_per_share)
            .ok_or(ErrorCode::ArithmeticOverflow)?;
        self.nft_metadata.last_yield_payout_time = Clock::get()?.unix_timestamp;

        Ok(())
    }
}
