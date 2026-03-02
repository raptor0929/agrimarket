//! fund_order: Fund the order with full total_funded_amount.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::OrderFunded;
use crate::state::{OrderAccount, OrderStatus};

#[derive(Accounts)]
pub struct FundOrder<'info> {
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
        seeds = [b"order_vault", order.key().as_ref()],
        bump = order.vault_bump
    )]
    pub order_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub buyer_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> FundOrder<'info> {
    pub fn fund_order(&mut self, total_funded_amount: u64) -> Result<()> {
        require!(self.order.status == OrderStatus::Initialized, AgrimarketError::InvalidOrderStatus);
        require!(self.order.buyer == self.buyer.key(), AgrimarketError::Unauthorized);
        require!(total_funded_amount > 0, AgrimarketError::InvalidAmount);
        let decimals = self.mint.decimals;
        let cpi_accounts = TransferChecked {
            mint: self.mint.to_account_info(),
            from: self.buyer_token_account.to_account_info(),
            to: self.order_vault.to_account_info(),
            authority: self.buyer.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.token_program.to_account_info(), cpi_accounts);
        anchor_spl::token_interface::transfer_checked(cpi_ctx, total_funded_amount, decimals)?;
        self.order.total_funded_amount = total_funded_amount;
        self.order.remaining_balance = total_funded_amount;
        emit!(OrderFunded {
            order: self.order.key(),
            total_funded_amount,
        });
        Ok(())
    }
}
