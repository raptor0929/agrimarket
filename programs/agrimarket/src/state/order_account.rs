//! Order escrow account and status.

use anchor_lang::prelude::*;

#[account]
pub struct OrderAccount {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub order_id: u64,
    pub status: OrderStatus,
    pub total_funded_amount: u64,
    pub remaining_balance: u64,
    pub seller_approved_finish_order: bool,
    pub buyer_approved_finish_order: bool,
    pub trip_count: u8,
    pub bump: u8,
    pub vault_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Initialized,
    Finalized,
    Disputed,
    Resolved,
}
