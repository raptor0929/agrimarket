//! resolve_order_dispute: Platform authority splits disputed order remaining balance.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::errors::AgrimarketError;
use crate::events::OrderDisputeResolved;
use crate::state::{OrderAccount, OrderStatus, PlatformAccount};

#[derive(Accounts)]
pub struct ResolveOrderDispute<'info> {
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
        seeds = [b"order_vault", order.key().as_ref()],
        bump = order.vault_bump
    )]
    pub order_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub seller_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub buyer_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> ResolveOrderDispute<'info> {
    pub fn resolve_order_dispute(&mut self, buyer_amount: u64, seller_amount: u64) -> Result<()> {
        require!(self.resolver.key() == self.platform.platform_authority, AgrimarketError::Unauthorized);
        require!(self.order.status == OrderStatus::Disputed, AgrimarketError::InvalidOrderStatus);
        require!(
            buyer_amount.saturating_add(seller_amount) <= self.order.remaining_balance,
            AgrimarketError::ExceedsFundedAmount
        );
        let decimals = self.mint.decimals;
        let seller = self.order.seller;
        let buyer = self.order.buyer;
        let order_id = self.order.order_id;
        let order_bump = self.order.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"order",
            seller.as_ref(),
            buyer.as_ref(),
            &order_id.to_le_bytes(),
            &[order_bump],
        ]];
        if seller_amount > 0 {
            let cpi_accounts = TransferChecked {
                mint: self.mint.to_account_info(),
                from: self.order_vault.to_account_info(),
                to: self.seller_token_account.to_account_info(),
                authority: self.order.to_account_info(),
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
                from: self.order_vault.to_account_info(),
                to: self.buyer_token_account.to_account_info(),
                authority: self.order.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                cpi_accounts,
                signer_seeds,
            );
            anchor_spl::token_interface::transfer_checked(cpi_ctx, buyer_amount, decimals)?;
        }
        self.order.remaining_balance = self
            .order
            .remaining_balance
            .saturating_sub(buyer_amount.saturating_add(seller_amount));
        self.order.status = OrderStatus::Resolved;
        emit!(OrderDisputeResolved {
            order: self.order.key(),
            buyer_amount,
            seller_amount,
        });
        Ok(())
    }
}
