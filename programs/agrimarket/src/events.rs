//! Events emitted by the program for indexing and clients.

use anchor_lang::prelude::*;

#[event]
pub struct PlatformInitialized {
    pub platform: Pubkey,
    pub authority: Pubkey,
    pub platform_fee_percentage: u8,
}

#[event]
pub struct OrderInitialized {
    pub order: Pubkey,
    pub buyer: Pubkey,
    pub seller: Pubkey,
    pub order_id: u64,
}

#[event]
pub struct OrderFunded {
    pub order: Pubkey,
    pub total_funded_amount: u64,
}

#[event]
pub struct TripFunded {
    pub trip: Pubkey,
    pub order: Pubkey,
    pub trip_index: u8,
    pub funded_amount: u64,
}

#[event]
pub struct TripAcknowledged {
    pub trip: Pubkey,
    pub released_amount: u64,
}

#[event]
pub struct TripApproved {
    pub trip: Pubkey,
    pub released_amount: u64,
}

#[event]
pub struct TripDisputed {
    pub trip: Pubkey,
    pub order: Pubkey,
}

#[event]
pub struct OrderFinished {
    pub order: Pubkey,
    pub remaining_sent_to_buyer: u64,
}

#[event]
pub struct OrderDisputed {
    pub order: Pubkey,
}

#[event]
pub struct TripDisputeResolved {
    pub trip: Pubkey,
    pub buyer_amount: u64,
    pub seller_amount: u64,
}

#[event]
pub struct OrderDisputeResolved {
    pub order: Pubkey,
    pub buyer_amount: u64,
    pub seller_amount: u64,
}
