//! Trip escrow account and status.

use anchor_lang::prelude::*;

#[account]
pub struct TripAccount {
    pub order: Pubkey,
    pub trip_index: u8,
    pub funded_amount: u64,
    pub released_amount: u64,
    pub status: TripStatus,
    pub seller_approved: bool,
    pub buyer_approved: bool,
    pub bump: u8,
    pub vault_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum TripStatus {
    Funded,
    Released,
    Disputed,
    Resolved,
}
