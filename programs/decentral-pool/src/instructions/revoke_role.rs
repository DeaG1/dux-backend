use crate::{
    errors::ErrorCode,
    state::{DecentralPool, Role, RoleAssignment},
};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(role: Role, assignee: Pubkey)]
pub struct RevokeRole<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The role assignment account to close
    #[account(
        mut,
        seeds = [
            b"role_assignment",
            pool.key().as_ref(),
            role.to_bytes(),
            assignee.as_ref()
        ],
        bump,
        close = admin,
    )]
    pub role_assignment: Account<'info, RoleAssignment>,

    /// The admin revoking the role (must have Admin role)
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

impl<'info> RevokeRole<'info> {
    pub fn execute(&mut self, role: Role, assignee: Pubkey) -> Result<()> {
        // Verify admin has Admin role (account constraint handles this)
        require!(
            self.admin_role_assignment.role == Role::Admin,
            ErrorCode::Unauthorized
        );

        // Verify the role assignment matches what we're trying to revoke
        require!(self.role_assignment.role == role, ErrorCode::InvalidRole);
        require!(
            self.role_assignment.assignee == assignee,
            ErrorCode::Unauthorized
        );

        msg!(
            "Role {:?} revoked from {} by {}",
            role,
            assignee,
            self.admin.key()
        );

        // Account will be closed by the constraint
        Ok(())
    }
}
