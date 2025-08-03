use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The liquidity provider (must have LiquidityProvider role)
    #[account(mut)]
    pub liquidity_provider: Signer<'info>,

    /// Required for liquidity provider role validation
    #[account(
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::LiquidityProvider.to_bytes(),
            liquidity_provider.key().as_ref()
        ],
        bump,
    )]
    pub liquidity_provider_role_assignment: Account<'info, RoleAssignment>,

    /// The liquidity provider's token account
    #[account(mut)]
    pub liquidity_provider_usdc_ata: Account<'info, TokenAccount>,

    /// The pool's vault to receive the liquidity
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,

    /// The mint of the token being deposited
    pub usdc_mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

impl<'info> AddLiquidity<'info> {
    pub fn execute(&mut self, amount: u64) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Verify liquidity provider has LiquidityProvider role
        require!(
            self.liquidity_provider_role_assignment.role == Role::LiquidityProvider,
            ErrorCode::Unauthorized
        );

        // Check if amount is valid
        require!(amount > 0, ErrorCode::InvalidAmount);

        // Update reward accrual BEFORE adding liquidity (affects reward calculations)
        self.pool.update_reward_state()?;

        // Transfer tokens from liquidity provider to pool vault
        let cpi_program = self.token_program.to_account_info();
        let cpi_accounts = TransferChecked {
            from: self.liquidity_provider_usdc_ata.to_account_info(),
            mint: self.usdc_mint.to_account_info(),
            to: self.pool_vault.to_account_info(),
            authority: self.liquidity_provider.to_account_info(),
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer_checked(cpi_context, amount, self.usdc_mint.decimals)?;

        // Update pool state - track total liquidity added
        self.pool.total_deposits = self
            .pool
            .total_deposits
            .checked_add(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        msg!(
            "Liquidity added: {} by {}",
            amount,
            self.liquidity_provider.key()
        );

        Ok(())
    }
}
