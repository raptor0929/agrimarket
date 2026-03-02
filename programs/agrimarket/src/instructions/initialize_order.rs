//! initialize_order: Create order escrow (order state + vault).

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::events::OrderInitialized;
use crate::state::{OrderAccount, OrderStatus};

#[derive(Accounts)]
#[instruction(order_id: u64)]
pub struct InitializeOrder<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    /// CHECK: Validated by order seeds
    pub seller: UncheckedAccount<'info>,

    #[account(
        init,
        payer = buyer,
        space = 8 + 32 + 32 + 8 + 1 + 8 + 8 + 1 + 1 + 1 + 1 + 1 + 1,
        seeds = [b"order", seller.key().as_ref(), buyer.key().as_ref(), &order_id.to_le_bytes()],
        bump
    )]
    pub order: Account<'info, OrderAccount>,

    #[account(
        init,
        payer = buyer,
        token::mint = mint,
        token::authority = order,
        seeds = [b"order_vault", order.key().as_ref()],
        bump,
        token::token_program = token_program
    )]
    pub order_vault: InterfaceAccount<'info, TokenAccount>,

    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeOrder<'info> {
    pub fn initialize_order(&mut self, order_id: u64, order_bump: u8, order_vault_bump: u8) -> Result<()> {
        self.order.seller = self.seller.key();
        self.order.buyer = self.buyer.key();
        self.order.order_id = order_id;
        self.order.status = OrderStatus::Initialized;
        self.order.total_funded_amount = 0;
        self.order.remaining_balance = 0;
        self.order.seller_approved_finish_order = false;
        self.order.buyer_approved_finish_order = false;
        self.order.trip_count = 0;
        self.order.bump = order_bump;
        self.order.vault_bump = order_vault_bump;
        emit!(OrderInitialized {
            order: self.order.key(),
            buyer: self.buyer.key(),
            seller: self.seller.key(),
            order_id,
        });
        Ok(())
    }
}
