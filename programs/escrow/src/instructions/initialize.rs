use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};

use crate::contexts::initialize::Initialize;

pub fn handler(ctx: Context<Initialize>, _name: String, amount: u64) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    escrow.mint_a = ctx.accounts.mint_a.key();
    escrow.mint_b = ctx.accounts.mint_b.key();
    escrow.user_a = ctx.accounts.user_a.key();
    escrow.user_b = ctx.accounts.user_b.key();
    escrow.vault_a = ctx.accounts.vault_a.key();
    escrow.vault_b = ctx.accounts.vault_b.key();

    let transfer_accounts = Transfer {
        from: ctx.accounts.user_a_ata.to_account_info(),
        to: ctx.accounts.vault_a.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );

    token::transfer(cpi_ctx, amount)?;

    Ok(())
}
