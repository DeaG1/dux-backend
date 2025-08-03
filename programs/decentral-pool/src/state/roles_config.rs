use anchor_lang::prelude::*;

/// Represents the roles in the protocol
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Role {
    /// Can manage pool settings, pause/shutdown, and manage roles
    #[default]
    Admin,
    /// Can approve withdrawal requests
    Approver,
    /// Can add liquidity to the pool
    LiquidityProvider,
    /// Can borrow funds from the pool
    Borrower,
    /// Can upgrade the pool contract
    Upgrader,
    /// Can create new pools (equivalent to POOL_CREATOR_ROLE in Ethereum)
    PoolCreator,
    /// Can mint/update NFTs (equivalent to POOL_ROLE in Ethereum)
    PoolOperator,
    /// Can burn NFTs (equivalent to BURNER_ROLE in Ethereum)
    NftBurner,
}

impl Role {
    /// Convert role to bytes for PDA seeds
    pub fn to_bytes(&self) -> &'static [u8] {
        match self {
            Role::Admin => b"admin",
            Role::Approver => b"approver",
            Role::LiquidityProvider => b"liquidity_provider",
            Role::Borrower => b"borrower",
            Role::Upgrader => b"upgrader",
            Role::PoolCreator => b"pool_creator",
            Role::PoolOperator => b"pool_operator",
            Role::NftBurner => b"nft_burner",
        }
    }
}

/// Individual role assignment account - allows multiple addresses per role
#[account]
#[derive(Default)]
pub struct RoleAssignment {
    /// The pool this role assignment belongs to (32 bytes)
    pub pool: Pubkey,

    /// The role being assigned (1 byte + padding)
    pub role: Role,

    /// The address that has this role (32 bytes)
    pub assignee: Pubkey,

    /// When this role was assigned (8 bytes)
    pub assigned_at: i64,

    /// Who assigned this role (32 bytes)
    pub assigned_by: Pubkey,

    /// Bump seed for PDA derivation (1 byte)
    pub bump: u8,
}

impl RoleAssignment {
    /// Size of the RoleAssignment account in bytes
    pub const LEN: usize = 8 + // discriminator
        32 + // pool
        1 + 7 + // role (enum) + padding
        32 + // assignee
        8 + // assigned_at
        32 + // assigned_by
        1; // bump

    /// Generate PDA seeds for role assignment
    pub fn seeds<'a>(pool: &'a Pubkey, role: &'a Role, assignee: &'a Pubkey) -> [&'a [u8]; 4] {
        [
            b"role_assignment",
            pool.as_ref(),
            role.to_bytes(),
            assignee.as_ref(),
        ]
    }

    /// Get the PDA address for a role assignment
    pub fn address(
        pool: &Pubkey,
        role: &Role,
        assignee: &Pubkey,
        program_id: &Pubkey,
    ) -> (Pubkey, u8) {
        Pubkey::find_program_address(&Self::seeds(pool, role, assignee), program_id)
    }
}

/// Helper functions for role checking
pub struct RoleChecker;

impl RoleChecker {
    /// Check if an address has a specific role for a pool
    pub fn has_role(
        pool: &Pubkey,
        role: &Role,
        assignee: &Pubkey,
        program_id: &Pubkey,
        account_info_iter: &mut std::slice::Iter<AccountInfo>,
    ) -> Result<bool> {
        let (expected_address, _) = RoleAssignment::address(pool, role, assignee, program_id);

        // Try to find the role assignment account
        for account_info in account_info_iter {
            if account_info.key() == expected_address {
                // Account exists, so role is assigned
                return Ok(true);
            }
        }

        // Account not found, role is not assigned
        Ok(false)
    }

    /// Validate that a signer has the required role
    pub fn require_role(
        pool: &Pubkey,
        role: &Role,
        signer: &Pubkey,
        program_id: &Pubkey,
        account_info_iter: &mut std::slice::Iter<AccountInfo>,
    ) -> Result<()> {
        require!(
            Self::has_role(pool, role, signer, program_id, account_info_iter)?,
            crate::errors::ErrorCode::Unauthorized
        );
        Ok(())
    }
}
