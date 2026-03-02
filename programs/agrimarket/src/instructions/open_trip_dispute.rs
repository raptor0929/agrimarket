//! open_trip_dispute: Buyer opens dispute on a funded trip.

use anchor_lang::prelude::*;

use crate::errors::AgrimarketError;
use crate::events::TripDisputed;
use crate::state::{OrderAccount, TripAccount, TripStatus};

#[derive(Accounts)]
pub struct OpenTripDispute<'info> {
    pub buyer: Signer<'info>,

    #[account(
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

impl<'info> OpenTripDispute<'info> {
    pub fn open_trip_dispute(&mut self) -> Result<()> {
        require!(self.trip.status == TripStatus::Funded, AgrimarketError::InvalidTripStatus);
        require!(self.order.buyer == self.buyer.key(), AgrimarketError::Unauthorized);
        self.trip.status = TripStatus::Disputed;
        emit!(TripDisputed {
            trip: self.trip.key(),
            order: self.order.key(),
        });
        Ok(())
    }
}
