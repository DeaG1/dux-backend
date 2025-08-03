use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Pool is paused")]
    PoolPaused,

    #[msg("Pool is not paused")]
    PoolNotPaused,

    #[msg("Pool is already paused")]
    PoolAlreadyPaused,

    #[msg("Pool is shut down")]
    PoolShutdown,

    #[msg("Pool is already shut down")]
    PoolAlreadyShutdown,

    #[msg("Invalid amount")]
    InvalidAmount,

    #[msg("Position is fully redeemed")]
    PositionFullyRedeemed,

    #[msg("Below minimum investment period")]
    BelowMinimumInvestmentPeriod,

    #[msg("Amount exceeds maximum")]
    AmountExceedsMaximum,

    #[msg("Amount below minimum")]
    AmountBelowMinimum,

    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,

    #[msg("Withdrawal not approved")]
    WithdrawalNotApproved,

    #[msg("Withdrawal already executed")]
    WithdrawalAlreadyExecuted,

    #[msg("Withdrawal already approved")]
    WithdrawalAlreadyApproved,

    #[msg("No rewards to withdraw")]
    NoRewardsToWithdraw,

    #[msg("Payment frequency not met")]
    PaymentFrequencyNotMet,

    #[msg("Invalid role")]
    InvalidRole,

    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Invalid pool")]
    InvalidPool,

    #[msg("Invalid token account")]
    InvalidTokenAccount,

    #[msg("Token belongs to another pool")]
    TokenBelongsToAnotherPool,

    #[msg("Invalid investment amount")]
    InvalidInvestmentAmount,

    #[msg("Position is not fully redeemed")]
    PositionNotFullyRedeemed,

    #[msg("Batch size exceeded maximum allowed")]
    BatchSizeExceeded,

    #[msg("Empty batch not allowed")]
    EmptyBatch,

    #[msg("Invalid remaining accounts count")]
    InvalidRemainingAccountsCount,

    #[msg("Account borrow failed")]
    AccountBorrowFailed,

    #[msg("Account deserialization failed")]
    AccountDeserializationFailed,

    #[msg("Account serialization failed")]
    AccountSerializationFailed,

    #[msg("Invalid account owner")]
    InvalidAccountOwner,

    #[msg("Invalid NFT mint")]
    InvalidNftMint,

    #[msg("Invalid metadata URI")]
    InvalidMetadataUri,

    #[msg("Payment frequency period not met")]
    MinimumInvestmentPeriodNotMet,

    #[msg("Invalid withdrawal request")]
    InvalidWithdrawalRequest,

    #[msg("Withdrawal request not approved")]
    WithdrawalRequestNotApproved,
}
