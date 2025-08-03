use crate::{
    errors::ErrorCode,
    state::{DecentralPool, Role, RoleAssignment},
};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(role: Role, assignee: Pubkey)]
pub struct GrantRole<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The role assignment account to create
    #[account(
        init,
        payer = admin,
        space = RoleAssignment::LEN,
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            role.to_bytes(),
            assignee.as_ref()
        ],
        bump,
    )]
    pub role_assignment: Account<'info, RoleAssignment>,

    /// The admin granting the role (must have Admin role)
    #[account(mut)]
    pub admin: Signer<'info>,

    /// Required for admin role validation
    #[account(
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            Role::Admin.to_bytes(),
            admin.key().as_ref()
        ],
        bump,
    )]
    pub admin_role_assignment: Account<'info, RoleAssignment>,

    pub system_program: Program<'info, System>,
}

impl<'info> GrantRole<'info> {
    pub fn execute(&mut self, role: Role, assignee: Pubkey) -> Result<()> {
        // Verify admin has Admin role (account constraint handles this)
        require!(
            self.admin_role_assignment.role == Role::Admin,
            ErrorCode::Unauthorized
        );

        // Initialize the role assignment
        self.role_assignment.pool = self.pool.key();
        self.role_assignment.role = role;
        self.role_assignment.assignee = assignee;
        self.role_assignment.assigned_at = Clock::get()?.unix_timestamp;
        self.role_assignment.assigned_by = self.admin.key();
        // Get bump from account data (Anchor automatically sets this)
        self.role_assignment.bump = self.role_assignment.to_account_info().data.borrow()[8];

        msg!(
            "Role {:?} granted to {} by {}",
            role,
            assignee,
            self.admin.key()
        );

        Ok(())
    }
}
