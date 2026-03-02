//! Platform global config account.

use anchor_lang::prelude::*;

#[account]
pub struct PlatformAccount {
    pub platform_fee_percentage: u8,
    pub platform_authority: Pubkey,
    pub total_fees: u64,
    pub bump: u8,
}
