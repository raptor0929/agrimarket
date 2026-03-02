//! buyer_approve_trip: Buyer approves trip; funds split seller/refund.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::TripApproved;
use crate::state::{OrderAccount, TripAccount, TripStatus};

#[derive(Accounts)]
pub struct BuyerApproveTrip<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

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

    #[account(
        mut,
        seeds = [b"trip_vault", order.key().as_ref(), &[trip.trip_index]],
        bump = trip.vault_bump
    )]
    pub trip_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub seller_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub buyer_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> BuyerApproveTrip<'info> {
    pub fn buyer_approve_trip(&mut self) -> Result<()> {
        let order = &self.order;
        let trip = &self.trip;
        require!(trip.status == TripStatus::Funded, AgrimarketError::InvalidTripStatus);
        require!(trip.seller_approved, AgrimarketError::SellerNotAcknowledged);
        require!(order.buyer == self.buyer.key(), AgrimarketError::Unauthorized);
        let order_key = order.key();
        let trip_index = trip.trip_index;
        let trip_bump = trip.bump;
        let released_amount = trip.released_amount;
        let remaining = trip.funded_amount.saturating_sub(trip.released_amount);
        let decimals = self.mint.decimals;
        let signer_seeds: &[&[&[u8]]] = &[&[b"trip", order_key.as_ref(), &[trip_index], &[trip_bump]]];
        if released_amount > 0 {
            let cpi_accounts = TransferChecked {
                mint: self.mint.to_account_info(),
                from: self.trip_vault.to_account_info(),
                to: self.seller_token_account.to_account_info(),
                authority: self.trip.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                cpi_accounts,
                signer_seeds,
            );
            anchor_spl::token_interface::transfer_checked(cpi_ctx, released_amount, decimals)?;
        }
        if remaining > 0 {
            let cpi_accounts = TransferChecked {
                mint: self.mint.to_account_info(),
                from: self.trip_vault.to_account_info(),
                to: self.buyer_token_account.to_account_info(),
                authority: self.trip.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                cpi_accounts,
                signer_seeds,
            );
            anchor_spl::token_interface::transfer_checked(cpi_ctx, remaining, decimals)?;
        }
        self.trip.buyer_approved = true;
        self.trip.status = TripStatus::Released;
        emit!(TripApproved {
            trip: self.trip.key(),
            released_amount,
        });
        Ok(())
    }
}
