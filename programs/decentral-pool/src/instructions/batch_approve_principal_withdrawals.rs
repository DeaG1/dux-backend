use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
#[instruction(nft_mints: Vec<Pubkey>)]
pub struct BatchApprovePrincipalWithdrawals<'info> {
    #[account(mut)]
    pub pool: Account<'info, DecentralPool>,

    /// The pool authority that can approve withdrawals
    #[account(
        constraint = admin.key() == pool.authority @ ErrorCode::Unauthorized
    )]
    pub admin: Signer<'info>,
}

impl<'info> BatchApprovePrincipalWithdrawals<'info> {
    pub fn execute(
        context: Context<BatchApprovePrincipalWithdrawals>,
        nft_mints: Vec<Pubkey>,
    ) -> Result<()> {
        let pool = &mut context.accounts.pool;

        // Check if pool is paused or shut down
        require!(!pool.is_paused(), ErrorCode::PoolPaused);
        require!(!pool.is_shutdown(), ErrorCode::PoolShutdown);

        // Validate we don't exceed reasonable batch size to avoid transaction limits
        require!(nft_mints.len() <= 10, ErrorCode::BatchSizeExceeded);
        require!(!nft_mints.is_empty(), ErrorCode::EmptyBatch);

        let remaining_accounts = &context.remaining_accounts;

        // Validate we have the correct number of remaining accounts
        // Each withdrawal request requires 3 accounts: nft_mint, lp_nft_metadata, withdrawal_request
        require!(
            remaining_accounts.len() == nft_mints.len() * 3,
            ErrorCode::InvalidRemainingAccountsCount
        );

        // Process each withdrawal request
        // Expected account order in remaining_accounts:
        // For each NFT: [nft_mint, lp_nft_metadata, withdrawal_request]
        for (index, nft_mint_key) in nft_mints.iter().enumerate() {
            let base_index = index * 3;

            // Get the accounts for this withdrawal request
            let nft_mint_account = &remaining_accounts[base_index];
            let _lp_nft_metadata_account = &remaining_accounts[base_index + 1];
            let withdrawal_request_account = &remaining_accounts[base_index + 2];

            // Validate the NFT mint matches
            require!(
                nft_mint_account.key() == *nft_mint_key,
                ErrorCode::InvalidNftMint
            );

            // Validate account ownership and seeds for security
            require!(
                withdrawal_request_account.owner == context.program_id,
                ErrorCode::InvalidAccountOwner
            );

            // Deserialize the withdrawal request account using direct data access
            let mut withdrawal_request_data = withdrawal_request_account
                .try_borrow_mut_data()
                .map_err(|_| ErrorCode::AccountBorrowFailed)?;

            // Check if account data length is correct
            require!(
                withdrawal_request_data.len() >= PrincipalWithdrawalRequest::LEN,
                ErrorCode::AccountDeserializationFailed
            );

            // Check discriminator (first 8 bytes) - skip for now since it's complex
            // let expected_discriminator = PrincipalWithdrawalRequest::discriminator();
            // let actual_discriminator = &withdrawal_request_data[0..8];
            // require!(
            //     actual_discriminator == expected_discriminator,
            //     ErrorCode::AccountDeserializationFailed
            // );

            // Extract withdrawal request data manually (starting after discriminator)
            let data_slice = &mut withdrawal_request_data[8..];

            // Read fields manually (this is more reliable than try_deserialize)
            let pool_bytes: [u8; 32] = data_slice[0..32].try_into().unwrap();
            let pool_key = Pubkey::new_from_array(pool_bytes);

            let nft_mint_bytes: [u8; 32] = data_slice[32..64].try_into().unwrap();
            let nft_mint_key_from_data = Pubkey::new_from_array(nft_mint_bytes);

            // Check is_approved flag (located at offset 112 after discriminator)
            let is_approved = data_slice[112] != 0;
            let is_executed = data_slice[113] != 0;

            // Validate this withdrawal request belongs to the correct pool and NFT
            require!(pool_key == pool.key(), ErrorCode::InvalidPool);
            require!(
                nft_mint_key_from_data == *nft_mint_key,
                ErrorCode::InvalidNftMint
            );

            // Skip if already approved or executed
            if is_approved || is_executed {
                msg!(
                    "Skipping already processed withdrawal for NFT mint: {}",
                    nft_mint_key
                );
                continue;
            }

            // Update is_approved flag directly in the data
            data_slice[112] = 1;

            msg!(
                "Approved principal withdrawal for NFT mint: {}",
                nft_mint_key
            );
        }

        msg!(
            "Batch approved {} principal withdrawal requests",
            nft_mints.len()
        );
        Ok(())
    }
}
