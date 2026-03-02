//! finish_order: Buyer requests finish; seller accepts (refund remaining) or disputes.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::{OrderDisputed, OrderFinished};
use crate::state::{OrderAccount, OrderStatus};

#[derive(Accounts)]
pub struct FinishOrder<'info> {
    pub signer: Signer<'info>,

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

impl<'info> FinishOrder<'info> {
    pub fn finish_order(&mut self, accept: bool) -> Result<()> {
        let is_buyer = self.order.buyer == self.signer.key();
        let is_seller = self.order.seller == self.signer.key();
        if is_buyer {
            require!(self.order.status == OrderStatus::Initialized, AgrimarketError::InvalidOrderStatus);
            self.order.buyer_approved_finish_order = true;
            return Ok(());
        }
        if is_seller {
            require!(self.order.buyer_approved_finish_order, AgrimarketError::BuyerHasNotRequestedFinish);
            if accept {
                let remaining = self.order.remaining_balance;
                let seller = self.order.seller;
                let buyer = self.order.buyer;
                let order_id = self.order.order_id;
                let order_bump = self.order.bump;
                if remaining > 0 {
                    let decimals = self.mint.decimals;
                    let signer_seeds: &[&[&[u8]]] = &[&[
                        b"order",
                        seller.as_ref(),
                        buyer.as_ref(),
                        &order_id.to_le_bytes(),
                        &[order_bump],
                    ]];
                    let cpi_accounts = TransferChecked {
                        mint: self.mint.to_account_info(),
                        from: self.order_vault.to_account_info(),
                        to: self.buyer_token_account.to_account_info(),
                        authority: self.order.to_account_info(),
                    };
                    let cpi_ctx = CpiContext::new_with_signer(
                        self.token_program.to_account_info(),
                        cpi_accounts,
                        signer_seeds,
                    );
                    anchor_spl::token_interface::transfer_checked(cpi_ctx, remaining, decimals)?;
                }
                self.order.remaining_balance = 0;
                self.order.status = OrderStatus::Finalized;
                self.order.seller_approved_finish_order = true;
                emit!(OrderFinished {
                    order: self.order.key(),
                    remaining_sent_to_buyer: remaining,
                });
            } else {
                self.order.status = OrderStatus::Disputed;
                emit!(OrderDisputed {
                    order: self.order.key(),
                });
            }
            return Ok(());
        }
        Err(AgrimarketError::Unauthorized.into())
    }
}
