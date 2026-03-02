//! resolve_trip_dispute: Platform authority splits disputed trip funds.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::TripDisputeResolved;
use crate::state::{OrderAccount, PlatformAccount, TripAccount, TripStatus};

#[derive(Accounts)]
pub struct ResolveTripDispute<'info> {
    pub resolver: Signer<'info>,

    #[account(seeds = [b"platform"], bump = platform.bump)]
    pub platform: Account<'info, PlatformAccount>,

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

impl<'info> ResolveTripDispute<'info> {
    pub fn resolve_trip_dispute(&mut self, buyer_amount: u64, seller_amount: u64) -> Result<()> {
        require!(self.resolver.key() == self.platform.platform_authority, AgrimarketError::Unauthorized);
        require!(self.trip.status == TripStatus::Disputed, AgrimarketError::InvalidTripStatus);
        require!(
            buyer_amount.saturating_add(seller_amount) <= self.trip.funded_amount,
            AgrimarketError::ExceedsFundedAmount
        );
        let order_key = self.order.key();
        let decimals = self.mint.decimals;
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"trip", order_key.as_ref(), &[self.trip.trip_index], &[self.trip.bump]]];
        if seller_amount > 0 {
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
            anchor_spl::token_interface::transfer_checked(cpi_ctx, seller_amount, decimals)?;
        }
        if buyer_amount > 0 {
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
            anchor_spl::token_interface::transfer_checked(cpi_ctx, buyer_amount, decimals)?;
        }
        self.trip.status = TripStatus::Resolved;
        self.trip.released_amount = buyer_amount.saturating_add(seller_amount);
        emit!(TripDisputeResolved {
            trip: self.trip.key(),
            buyer_amount,
            seller_amount,
        });
        Ok(())
    }
}
