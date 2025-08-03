use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::{
    errors::ErrorCode,
    state::*,
    utils::{BASIS_POINTS_DENOMINATOR, WAD},
};

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = DecentralPool::LEN,
        seeds = [b"pool", usdc_mint.key().as_ref()],
        bump,
    )]
    pub pool: Account<'info, DecentralPool>,

    pub usdc_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        associated_token::mint = usdc_mint,
        associated_token::authority = pool,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

impl<'info> InitializePool<'info> {
    pub fn execute(
        &mut self,
        pool_bump: u8,
        fixed_apy_basis_points: u128,
        payment_frequency_seconds: u64,
        minimum_investment_period_seconds: u64,
        principal_withdrawal_delay_seconds: u64,
        minimum_investment_amount: u64,
        maximum_investment_amount: u64,
    ) -> Result<()> {
        // Convert APY from basis points to WAD using constants
        let fixed_apy_wad = (fixed_apy_basis_points as u128)
            .checked_mul(WAD)
            .ok_or(ErrorCode::ArithmeticOverflow)?
            .checked_div(BASIS_POINTS_DENOMINATOR)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        // Calculate daily rate
        let fixed_daily_rate_wad = fixed_apy_wad
            .checked_div(365)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        self.pool.factory = self.admin.key();
        self.pool.authority = self.admin.key();
        self.pool.stablecoin_mint = self.usdc_mint.key();
        self.pool.stablecoin_decimals = self.usdc_mint.decimals;
        self.pool.stablecoin_vault = self.pool_vault.key();
        self.pool.fixed_apy_basis_points = fixed_apy_basis_points;
        self.pool.fixed_apy_wad = fixed_apy_wad;
        self.pool.fixed_daily_rate_wad = fixed_daily_rate_wad;
        self.pool.payment_frequency_seconds = payment_frequency_seconds;
        self.pool.minimum_investment_period_seconds = minimum_investment_period_seconds;
        self.pool.principal_withdrawal_delay_seconds = principal_withdrawal_delay_seconds;
        self.pool.minimum_investment_amount = minimum_investment_amount;
        self.pool.maximum_investment_amount = maximum_investment_amount;
        self.pool.total_principal_shares = 0;
        self.pool.cumulative_reward_per_share = 0;
        self.pool.last_update_time = Clock::get()?.unix_timestamp;
        self.pool.is_paused = false;
        self.pool.is_shutdown = false;
        self.pool.total_deposits = 0;
        self.pool.total_positions = 0;
        self.pool.bump = pool_bump;

        Ok(())
    }
}
