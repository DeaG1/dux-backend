use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The borrower (must have Borrower role)
    #[account(mut)]
    pub borrower: Signer<'info>,

    /// Required for borrower role validation
    #[account(
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::Borrower.to_bytes(),
            borrower.key().as_ref()
        ],
        bump,
    )]
    pub borrower_role_assignment: Account<'info, RoleAssignment>,

    /// The borrower's token account to receive the borrowed funds
    #[account(mut)]
    pub borrower_usdc_ata: Account<'info, TokenAccount>,

    /// The pool's vault to send the borrowed funds from
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,

    /// The mint of the token being borrowed
    pub usdc_mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}

impl<'info> Borrow<'info> {
    pub fn execute(&mut self, amount: u64) -> Result<()> {
        // Check if pool is paused or shut down
        require!(!self.pool.is_paused(), ErrorCode::PoolPaused);
        require!(!self.pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Verify borrower has Borrower role
        require!(
            self.borrower_role_assignment.role == Role::Borrower,
            ErrorCode::Unauthorized
        );

        // Check if amount is valid
        require!(amount > 0, ErrorCode::InvalidAmount);

        // Check if pool has sufficient liquidity
        require!(
            self.pool_vault.amount >= amount,
            ErrorCode::InsufficientLiquidity
        );

        // Update reward accrual BEFORE borrowing (affects pool state)
        self.pool.update_reward_state()?;

        // Transfer tokens from pool vault to borrower using transfer_checked for safety
        let cpi_program = self.token_program.to_account_info();
        let cpi_accounts = TransferChecked {
            from: self.pool_vault.to_account_info(),
            mint: self.usdc_mint.to_account_info(),
            to: self.borrower_usdc_ata.to_account_info(),
            authority: self.pool.to_account_info(),
        };

        let pool_key = self.pool.key();
        let signer_seeds: &[&[&[u8]]] = &[&[b"pool", pool_key.as_ref(), &[self.pool.bump]]];

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
        transfer_checked(cpi_context, amount, self.usdc_mint.decimals)?;

        // Update pool state - track borrowed amount
        self.pool.total_deposits = self
            .pool
            .total_deposits
            .checked_sub(amount)
            .ok_or(ErrorCode::ArithmeticOverflow)?;

        msg!("Borrowed: {} by {}", amount, self.borrower.key());

        Ok(())
    }
}
