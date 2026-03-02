use anchor_lang::prelude::*;

mod errors;
mod events;
mod instructions;
mod state;

use instructions::*;

declare_id!("GvhFRt3x5Ry8mDohh1w3Kn4fkKsgD7Y9pfM9ntpZZGFM");

#[program]
pub mod agrimarket {
    use super::*;

    pub fn initialize_platform(
        ctx: Context<InitializePlatform>,
        platform_fee_percentage: u8,
    ) -> Result<()> {
        ctx.accounts.initialize_platform(platform_fee_percentage, ctx.bumps.platform)
    }

    pub fn initialize_order(ctx: Context<InitializeOrder>, order_id: u64) -> Result<()> {
        ctx.accounts.initialize_order(order_id, ctx.bumps.order, ctx.bumps.order_vault)
    }

    pub fn fund_order(
        ctx: Context<FundOrder>,
        total_funded_amount: u64,
    ) -> Result<()> {
        ctx.accounts.fund_order(total_funded_amount)
    }

    pub fn fund_trip(
        ctx: Context<FundTrip>,
        trip_index: u8,
        funded_amount: u64,
    ) -> Result<()> {
        ctx.accounts.fund_trip(trip_index, funded_amount, ctx.bumps.trip, ctx.bumps.trip_vault)
    }

    pub fn seller_acknowledge_trip(
        ctx: Context<SellerAcknowledgeTrip>,
        released_amount: u64,
    ) -> Result<()> {
        ctx.accounts.seller_acknowledge_trip(released_amount)
    }

    pub fn buyer_approve_trip(ctx: Context<BuyerApproveTrip>) -> Result<()> {
        ctx.accounts.buyer_approve_trip()
    }

    pub fn open_trip_dispute(ctx: Context<OpenTripDispute>) -> Result<()> {
        ctx.accounts.open_trip_dispute()
    }

    pub fn finish_order(ctx: Context<FinishOrder>, accept: bool) -> Result<()> {
        ctx.accounts.finish_order(accept)
    }

    pub fn resolve_trip_dispute(
        ctx: Context<ResolveTripDispute>,
        buyer_amount: u64,
        seller_amount: u64,
    ) -> Result<()> {
        ctx.accounts.resolve_trip_dispute(buyer_amount, seller_amount)
    }

    pub fn resolve_order_dispute(
        ctx: Context<ResolveOrderDispute>,
        buyer_amount: u64,
        seller_amount: u64,
    ) -> Result<()> {
        ctx.accounts.resolve_order_dispute(buyer_amount, seller_amount)
    }
}
