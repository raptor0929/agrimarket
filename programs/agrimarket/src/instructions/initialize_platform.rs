//! initialize_platform: Initialize the global platform account (admin only).

use anchor_lang::prelude::*;

use crate::errors::AgrimarketError;
use crate::events::PlatformInitialized;
use crate::state::PlatformAccount;

#[derive(Accounts)]
pub struct InitializePlatform<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + 1 + 32 + 8 + 1,
        seeds = [b"platform"],
        bump
    )]
    pub platform: Account<'info, PlatformAccount>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializePlatform<'info> {
    pub fn initialize_platform(&mut self, platform_fee_percentage: u8, platform_bump: u8) -> Result<()> {
        require!(platform_fee_percentage <= 100, AgrimarketError::InvalidFee);
        self.platform.platform_fee_percentage = platform_fee_percentage;
        self.platform.platform_authority = self.authority.key();
        self.platform.total_fees = 0;
        self.platform.bump = platform_bump;
        emit!(PlatformInitialized {
            platform: self.platform.key(),
            authority: self.authority.key(),
            platform_fee_percentage,
        });
        Ok(())
    }
}
