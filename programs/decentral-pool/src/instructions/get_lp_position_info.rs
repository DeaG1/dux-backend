use anchor_lang::prelude::*;
use anchor_spl::metadata::MetadataAccount;

use crate::{errors::ErrorCode, state::*};

#[derive(Accounts)]
pub struct GetLpPositionInfo<'info> {
    /// The LP NFT metadata account to query
    pub nft_metadata: Account<'info, PoolTokenMetadata>,

    /// The metadata account for the LP position
    pub metadata_account: Account<'info, MetadataAccount>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct LpPositionInfo {
    pub pool: Pubkey,
    pub mint: Pubkey,
    pub token_account: Pubkey,
    pub owner: Pubkey,
    pub principal_amount: u64,
    pub principal_redeemed: u64,
    pub reward_debt: u64,
    pub created_at: i64,
    pub last_yield_payout_time: i64,
    pub position_number: u64,
    pub metadata_uri: String,
}

impl<'info> GetLpPositionInfo<'info> {
    pub fn execute(&self) -> Result<LpPositionInfo> {
        // Get the metadata URI from the metadata account
        let metadata_uri = self.metadata_account.uri.clone();

        // Parse the URI to extract position information
        // Format: https://decentral.io/metadata/lp/{pool_key}/{mint_key}/{amount}/{created_at}/{position_number}
        let uri_parts: Vec<&str> = metadata_uri.split('/').collect();
        let position_number = uri_parts
            .last()
            .ok_or(ErrorCode::InvalidMetadataUri)?
            .parse::<u64>()
            .map_err(|_| ErrorCode::InvalidMetadataUri)?;

        // Return the LP position information
        Ok(LpPositionInfo {
            pool: self.nft_metadata.pool,
            mint: self.nft_metadata.mint,
            token_account: self.nft_metadata.token_account,
            owner: self.nft_metadata.owner,
            principal_amount: self.nft_metadata.principal_amount,
            principal_redeemed: self.nft_metadata.principal_redeemed,
            reward_debt: self.nft_metadata.reward_debt as u64,
            created_at: self.nft_metadata.created_at,
            last_yield_payout_time: self.nft_metadata.last_yield_payout_time,
            position_number,
            metadata_uri,
        })
    }
}
