use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("k1mukvZJ6T38wPw7Ti7AKko4BQ8GR5PyUNufKFUPWTx");

#[program]
pub mod decentral_pool {
    use super::*;

    /// Initialize a new pool
    pub fn initialize_pool(
        ctx: Context<InitializePool>,
        fixed_apy_basis_points: u128,
        payment_frequency_days: u64,
        minimum_investment_period_days: u64,
        principal_withdrawal_delay_hours: u64,
        minimum_investment_amount: u64,
        maximum_investment_amount: u64,
    ) -> Result<()> {
        ctx.accounts.execute(
            ctx.bumps.pool,
            fixed_apy_basis_points,
            payment_frequency_days,
            minimum_investment_period_days,
            principal_withdrawal_delay_hours,
            minimum_investment_amount,
            maximum_investment_amount,
        )
    }

    /// Initialize roles configuration for a pool
    pub fn initialize_roles(ctx: Context<InitializeRoles>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Deposit funds into the pool and receive an LP NFT
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        Deposit::execute(ctx, amount)
    }

    /// Request to withdraw principal from the pool
    pub fn request_principal_withdrawal(ctx: Context<RequestPrincipalWithdrawal>) -> Result<()> {
        ctx.accounts.execute(ctx.bumps.withdrawal_request)
    }

    /// Approve a principal withdrawal request
    pub fn approve_principal_withdrawal(ctx: Context<ApprovePrincipalWithdrawal>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Execute an approved principal withdrawal request
    pub fn execute_principal_withdrawal(ctx: Context<ExecutePrincipalWithdrawal>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Request to withdraw yield from the pool
    pub fn request_yield_withdrawal(ctx: Context<RequestYieldWithdrawal>) -> Result<()> {
        ctx.accounts.execute(ctx.bumps.withdrawal_request)
    }

    /// Approve a yield withdrawal request
    pub fn approve_yield_withdrawal(ctx: Context<ApproveYieldWithdrawal>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Batch approve multiple principal withdrawal requests
    pub fn batch_approve_principal_withdrawals(
        ctx: Context<BatchApprovePrincipalWithdrawals>,
        nft_mints: Vec<Pubkey>,
    ) -> Result<()> {
        BatchApprovePrincipalWithdrawals::execute(ctx, nft_mints)
    }

    /// Batch approve multiple yield withdrawal requests
    pub fn batch_approve_yield_withdrawals(
        ctx: Context<BatchApproveYieldWithdrawals>,
        nft_mints: Vec<Pubkey>,
    ) -> Result<()> {
        BatchApproveYieldWithdrawals::execute(ctx, nft_mints)
    }

    /// Execute an approved yield withdrawal request
    pub fn execute_yield_withdrawal(ctx: Context<ExecuteYieldWithdrawal>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Add liquidity to the pool
    pub fn add_liquidity(ctx: Context<AddLiquidity>, amount: u64) -> Result<()> {
        ctx.accounts.execute(amount)
    }

    /// Borrow funds from the pool
    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        ctx.accounts.execute(amount)
    }

    /// Repay borrowed funds to the pool
    pub fn repay(ctx: Context<Repay>, amount: u64) -> Result<()> {
        ctx.accounts.execute(amount)
    }

    /// Pause the pool
    pub fn pause(ctx: Context<Pause>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Unpause the pool
    pub fn unpause(ctx: Context<Unpause>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Shutdown the pool
    pub fn shutdown(ctx: Context<Shutdown>) -> Result<()> {
        ctx.accounts.execute()
    }

    pub fn get_lp_position_info(ctx: Context<GetLpPositionInfo>) -> Result<LpPositionInfo> {
        ctx.accounts.execute()
    }

    /// Initialize the pool registry
    pub fn initialize_pool_registry(ctx: Context<InitializePoolRegistry>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Get all pools in the registry
    pub fn get_pools(ctx: Context<GetPools>) -> Result<Vec<Pubkey>> {
        ctx.accounts.execute()
    }

    /// Get the number of pools in the registry
    pub fn get_pool_count(ctx: Context<GetPoolCount>) -> Result<u64> {
        ctx.accounts.execute()
    }

    /// Get the pool token address
    pub fn get_pool_token(ctx: Context<GetPoolToken>, pool_index: u64) -> Result<Pubkey> {
        ctx.accounts.execute(pool_index)
    }

    /// Update reward accrual
    pub fn update_reward_accrual(ctx: Context<UpdateRewardAccrual>) -> Result<u64> {
        ctx.accounts.execute()
    }

    /// Get pending rewards
    pub fn pending_rewards(ctx: Context<PendingRewards>) -> Result<u64> {
        ctx.accounts.execute()
    }

    /// Set investment limits
    pub fn set_investment_limits(
        ctx: Context<SetInvestmentLimits>,
        min_investment: u64,
        max_investment: u64,
    ) -> Result<()> {
        ctx.accounts.execute(min_investment, max_investment)
    }

    /// Set the pool implementation program ID for factory operations
    pub fn set_pool_implementation(
        ctx: Context<SetPoolImplementation>,
        new_implementation: Pubkey,
    ) -> Result<()> {
        ctx.accounts.execute(new_implementation)
    }

    /// Set the pool token collection address for LP NFTs
    pub fn set_pool_token(ctx: Context<SetPoolToken>, new_pool_token: Pubkey) -> Result<()> {
        ctx.accounts.execute(new_pool_token)
    }

    /// Burn an NFT that represents a fully redeemed LP position
    pub fn burn_nft(ctx: Context<BurnNft>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Register a pool with the token collection
    pub fn register_pool(ctx: Context<RegisterPool>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Unregister a pool from the token collection
    pub fn unregister_pool(ctx: Context<UnregisterPool>) -> Result<()> {
        ctx.accounts.execute()
    }

    /// Grant a role to an address (multiple addresses can have the same role)
    pub fn grant_role(ctx: Context<GrantRole>, role: state::Role, assignee: Pubkey) -> Result<()> {
        ctx.accounts.execute(role, assignee)
    }

    /// Revoke a role from an address
    pub fn revoke_role(
        ctx: Context<RevokeRole>,
        role: state::Role,
        assignee: Pubkey,
    ) -> Result<()> {
        ctx.accounts.execute(role, assignee)
    }
}
