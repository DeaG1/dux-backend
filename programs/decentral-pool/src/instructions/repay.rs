use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked},
};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct Repay<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The user's token account containing the repayment amount
    #[account(mut)]
    pub liquidity_provider_usdc_ata: Account<'info, TokenAccount>,

    /// The pool's vault to receive the repayment
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,

    /// The mint of the token being repaid
    pub usdc_mint: Account<'info, Mint>,

    /// The user making the repayment
    #[account(mut)]
    pub liquidity_provider: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> Repay<'info> {
    pub fn execute(&mut self, amount: u64) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Check if amount is valid
        require!(amount > 0, ErrorCode::InvalidAmount);

        // Transfer tokens from user to pool vault using transfer_checked
        let cpi_program = self.token_program.to_account_info();
        let cpi_accounts = TransferChecked {
            from: self.liquidity_provider_usdc_ata.to_account_info(),
            mint: self.usdc_mint.to_account_info(),
            to: self.pool_vault.to_account_info(),
            authority: self.liquidity_provider.to_account_info(),
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer_checked(cpi_context, amount, self.usdc_mint.decimals)?;

        // Update pool state
        self.pool.total_deposits = self
            .pool
            .total_deposits
            .checked_add(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        Ok(())
    }
}
