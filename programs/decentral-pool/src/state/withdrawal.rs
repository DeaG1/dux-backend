use anchor_lang::prelude::*;

/// Request for withdrawing principal from a pool
#[account]
#[derive(Default)]
pub struct PrincipalWithdrawalRequest {
    /// The pool this request belongs to (32 bytes)
    pub pool: Pubkey,

    /// The NFT mint for the LP position (32 bytes)
    pub nft_mint: Pubkey,

    /// The owner of the LP position (32 bytes)
    pub owner: Pubkey,

    /// The amount of principal to withdraw (8 bytes)
    pub amount: u64,

    /// The timestamp when this request was created (8 bytes)
    pub created_at: i64,

    /// Whether this request has been approved (1 byte)
    pub is_approved: bool,

    /// Whether this request has been executed (1 byte)
    pub is_executed: bool,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

impl PrincipalWithdrawalRequest {
    /// Size of the PrincipalWithdrawalRequest account in bytes
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        32 + // nft_mint
        32 + // owner
        8 + // amount
        8 + // created_at
        1 + // is_approved
        1 + // is_executed
        1; // bump

    /// Check if this request is pending approval
    pub fn is_pending(&self) -> bool {
        !self.is_approved && !self.is_executed
    }

    /// Check if this request is ready to be executed
    pub fn is_ready(&self) -> bool {
        self.is_approved && !self.is_executed
    }
}

/// Request for withdrawing yield from a pool
#[account]
#[derive(Default)]
pub struct YieldWithdrawalRequest {
    /// The pool this request belongs to (32 bytes)
    pub pool: Pubkey,

    /// The NFT mint for the LP position (32 bytes)
    pub nft_mint: Pubkey,

    /// The owner of the LP position (32 bytes)
    pub owner: Pubkey,

    /// The amount of yield to withdraw (8 bytes)
    pub amount: u64,

    /// The timestamp when this request was created (8 bytes)
    pub created_at: i64,

    /// Whether this request has been approved (1 byte)
    pub is_approved: bool,

    /// Whether this request has been executed (1 byte)
    pub is_executed: bool,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

impl YieldWithdrawalRequest {
    /// Size of the YieldWithdrawalRequest account in bytes
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        32 + // nft_mint
        32 + // owner
        8 + // amount
        8 + // created_at
        1 + // is_approved
        1 + // is_executed
        1; // bump

    /// Check if this request is pending approval
    pub fn is_pending(&self) -> bool {
        !self.is_approved && !self.is_executed
    }

    /// Check if this request is ready to be executed
    pub fn is_ready(&self) -> bool {
        self.is_approved && !self.is_executed
    }
}
