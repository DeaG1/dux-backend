use anchor_lang::prelude::*;

use crate::state::*;

#[derive(Accounts)]
pub struct InitializeRoles<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The admin role assignment account to create
    #[account(
        init,
        payer = admin,
        space = RoleAssignment::LEN,
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::Admin.to_bytes(),
            admin.key().as_ref()
        ],
        bump,
    )]
    pub admin_role_assignment: Account<'info, RoleAssignment>,

    /// The authority that will become the initial admin
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeRoles<'info> {
    pub fn execute(&mut self) -> Result<()> {
        // Initialize the admin role assignment for the pool creator
        self.admin_role_assignment.pool = self.pool.key();
        self.admin_role_assignment.role = Role::Admin;
        self.admin_role_assignment.assignee = self.admin.key();
        self.admin_role_assignment.assigned_at = Clock::get()?.unix_timestamp;
        self.admin_role_assignment.assigned_by = self.admin.key();
        self.admin_role_assignment.bump =
            self.admin_role_assignment.to_account_info().data.borrow()[8];

        msg!(
            "Initial admin role assigned to {} for pool {}",
            self.admin.key(),
            self.pool.key()
        );

        Ok(())
    }
}
