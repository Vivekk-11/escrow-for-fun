#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;
mod contexts;
mod instructions;
mod state;
use contexts::cancel::*;
use contexts::fund_transfer::*;
use contexts::initialize::*;
mod errors;

declare_id!("CAh2wKdiELCDkjDSR8G5QwAy2zHeRgYT5pzHuabtTsA5");

#[program]
pub mod escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, name: String, amount: u64) -> Result<()> {
        instructions::initialize::handler(ctx, name, amount)
    }

    pub fn fund_transfer(ctx: Context<FundTransfer>, name: String, amount: u64) -> Result<()> {
        instructions::fund_transfer::handler(ctx, name, amount)
    }

    pub fn cancel(ctx: Context<Cancel>, name: String) -> Result<()> {
        instructions::cancel::handler(ctx, name)
    }
}
