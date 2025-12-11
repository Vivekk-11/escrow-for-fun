use anchor_lang::prelude::*;

declare_id!("CAh2wKdiELCDkjDSR8G5QwAy2zHeRgYT5pzHuabtTsA5");

#[program]
pub mod escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
