use anchor_lang::prelude::*;

use crate::state::{PoolRegistry, Role, RoleAssignment};

#[derive(Accounts)]
pub struct InitializePoolRegistry<'info> {
    #[account(
        init,
        payer = authority,
        space = PoolRegistry::LEN,
        seeds = [b"pool_registry"],
        bump
    )]
    pub pool_registry: Account<'info, PoolRegistry>,

    /// The initial admin role assignment account to create
    #[account(
        init,
        payer = authority,
        space = RoleAssignment::LEN,
        seeds = [
            b"role_assignment",
            pool_registry.key().as_ref(),
            Role::PoolCreator.to_bytes(),
            authority.key().as_ref()
        ],
        bump,
    )]
    pub initial_pool_creator_role: Account<'info, RoleAssignment>,

    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK: This is the pool token mint
    pub pool_token_mint: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializePoolRegistry<'info> {
    pub fn execute(&mut self) -> Result<()> {
        self.pool_registry.authority = self.authority.key();
        self.pool_registry.pool_token_mint = self.pool_token_mint.key();
        self.pool_registry.pools = Vec::new();
        self.pool_registry.pool_token_collection = Pubkey::default();
        self.pool_registry.pool_implementation = Pubkey::default();
        let bump = self.pool_registry.to_account_info().try_borrow_data()?[8];
        self.pool_registry.bump = bump;

        // Initialize the initial PoolCreator role assignment
        self.initial_pool_creator_role.pool = self.pool_registry.key();
        self.initial_pool_creator_role.role = Role::PoolCreator;
        self.initial_pool_creator_role.assignee = self.authority.key();
        self.initial_pool_creator_role.assigned_at = Clock::get()?.unix_timestamp;
        self.initial_pool_creator_role.assigned_by = self.authority.key();
        self.initial_pool_creator_role.bump = self.initial_pool_creator_role.to_account_info().try_borrow_data()?[8];

        msg!(
            "Pool registry initialized with {} as initial PoolCreator",
            self.authority.key()
        );

        Ok(())
    }
}
