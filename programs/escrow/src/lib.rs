#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;
mod contexts;
mod instructions;
mod state;
use contexts::initialize::*;

declare_id!("CAh2wKdiELCDkjDSR8G5QwAy2zHeRgYT5pzHuabtTsA5");

#[program]
pub mod escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, name: String, amount: u64) -> Result<()> {
        instructions::initialize::handler(ctx, name, amount)
    }
}
