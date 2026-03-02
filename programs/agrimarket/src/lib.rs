use anchor_lang::prelude::*;

declare_id!("GvhFRt3x5Ry8mDohh1w3Kn4fkKsgD7Y9pfM9ntpZZGFM");

#[program]
pub mod agrimarket {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
