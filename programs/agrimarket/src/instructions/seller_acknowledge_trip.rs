//! seller_acknowledge_trip: Seller acknowledges trip amount to release.

use anchor_lang::prelude::*;

use crate::errors::AgrimarketError;
use crate::events::TripAcknowledged;
use crate::state::{OrderAccount, TripAccount, TripStatus};

#[derive(Accounts)]
pub struct SellerAcknowledgeTrip<'info> {
    pub seller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"order", order.seller.as_ref(), order.buyer.as_ref(), &order.order_id.to_le_bytes()],
        bump = order.bump
    )]
    pub order: Account<'info, OrderAccount>,

    #[account(
        mut,
        seeds = [b"trip", order.key().as_ref(), &[trip.trip_index]],
        bump = trip.bump
    )]
    pub trip: Account<'info, TripAccount>,
}

impl<'info> SellerAcknowledgeTrip<'info> {
    pub fn seller_acknowledge_trip(&mut self, released_amount: u64) -> Result<()> {
        require!(self.trip.status == TripStatus::Funded, AgrimarketError::InvalidTripStatus);
        require!(self.seller.key() == self.order.seller, AgrimarketError::Unauthorized);
        require!(released_amount <= self.trip.funded_amount, AgrimarketError::ExceedsFundedAmount);
        require!(!self.trip.buyer_approved, AgrimarketError::BuyerAlreadyApproved);
        self.trip.released_amount = released_amount;
        self.trip.seller_approved = true;
        emit!(TripAcknowledged {
            trip: self.trip.key(),
            released_amount,
        });
        Ok(())
    }
}
