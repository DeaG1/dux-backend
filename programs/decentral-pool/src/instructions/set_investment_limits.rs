use crate::errors::ErrorCode;
use crate::state::*;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct SetInvestmentLimits<'info> {
    #[account(
        mut,
        has_one = authority @ ErrorCode::Unauthorized
    )]
    pub pool: Account<'info, DecentralPool>,

    #[account(mut)]
    pub authority: Signer<'info>,
}

impl<'info> SetInvestmentLimits<'info> {
    pub fn execute(
        &mut self,
        minimum_investment_amount: u64,
        maximum_investment_amount: u64,
    ) -> Result<()> {
        require!(
            minimum_investment_amount > 0,
            ErrorCode::InvalidInvestmentAmount
        );
        require!(
            maximum_investment_amount >= minimum_investment_amount,
            ErrorCode::InvalidInvestmentAmount
        );

        self.pool.minimum_investment_amount = minimum_investment_amount;
        self.pool.maximum_investment_amount = maximum_investment_amount;

        emit!(InvestmentLimitsSetEvent {
            pool: self.pool.key(),
            minimum_investment_amount,
            maximum_investment_amount,
        });

        Ok(())
    }
}

#[event]
pub struct InvestmentLimitsSetEvent {
    pub pool: Pubkey,
    pub minimum_investment_amount: u64,
    pub maximum_investment_amount: u64,
}
