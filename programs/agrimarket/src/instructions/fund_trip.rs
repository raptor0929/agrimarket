//! fund_trip: Fund a single trip escrow. Order must be INITIALIZED.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::TripFunded;
use crate::state::{OrderAccount, OrderStatus, TripAccount, TripStatus};

#[derive(Accounts)]
#[instruction(trip_index: u8)]
pub struct FundTrip<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"order", order.seller.as_ref(), order.buyer.as_ref(), &order.order_id.to_le_bytes()],
        bump = order.bump
    )]
    pub order: Account<'info, OrderAccount>,

    #[account(
        init,
        payer = buyer,
        space = 8 + 32 + 1 + 8 + 8 + 1 + 1 + 1 + 1 + 1,
        seeds = [b"trip", order.key().as_ref(), &[trip_index]],
        bump
    )]
    pub trip: Account<'info, TripAccount>,

    #[account(
        init,
        payer = buyer,
        token::mint = mint,
        token::authority = trip,
        seeds = [b"trip_vault", order.key().as_ref(), &[trip_index]],
        bump,
        token::token_program = token_program
    )]
    pub trip_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub buyer_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> FundTrip<'info> {
    pub fn fund_trip(
        &mut self,
        trip_index: u8,
        funded_amount: u64,
        trip_bump: u8,
        trip_vault_bump: u8,
    ) -> Result<()> {
        require!(self.order.status == OrderStatus::Initialized, AgrimarketError::InvalidOrderStatus);
        require!(self.order.buyer == self.buyer.key(), AgrimarketError::Unauthorized);
        require!(trip_index == self.order.trip_count, AgrimarketError::InvalidTripIndex);
        require!(funded_amount > 0, AgrimarketError::InvalidAmount);
        let order_key = self.order.key();
        let decimals = self.mint.decimals;
        let cpi_accounts = TransferChecked {
            mint: self.mint.to_account_info(),
            from: self.buyer_token_account.to_account_info(),
            to: self.trip_vault.to_account_info(),
            authority: self.buyer.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.token_program.to_account_info(), cpi_accounts);
        anchor_spl::token_interface::transfer_checked(cpi_ctx, funded_amount, decimals)?;
        self.trip.order = order_key;
        self.trip.trip_index = trip_index;
        self.trip.funded_amount = funded_amount;
        self.trip.released_amount = 0;
        self.trip.status = TripStatus::Funded;
        self.trip.seller_approved = false;
        self.trip.buyer_approved = false;
        self.trip.bump = trip_bump;
        self.trip.vault_bump = trip_vault_bump;
        self.order.trip_count = self.order.trip_count.checked_add(1).ok_or(AgrimarketError::Overflow)?;
        emit!(TripFunded {
            trip: self.trip.key(),
            order: order_key,
            trip_index,
            funded_amount,
        });
        Ok(())
    }
}
