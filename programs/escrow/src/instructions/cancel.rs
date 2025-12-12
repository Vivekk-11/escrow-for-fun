use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::get_associated_token_address,
    token::{self, CloseAccount, Transfer},
};

use crate::{contexts::cancel::Cancel, errors::ErrorCode};

pub fn handler(ctx: Context<Cancel>, name: String) -> Result<()> {
    // derive expected ata and see if it matches ctx.accounts.user_a_ata.
    let expected_ata =
        get_associated_token_address(&ctx.accounts.signer.key(), &ctx.accounts.mint_a.key());

    require_keys_eq!(
        expected_ata.key(),
        ctx.accounts.user_a_ata.key(),
        ErrorCode::InvalidATA
    );

    // transfer all the amount from vault_a to the user_ata
    let signer = ctx.accounts.signer.key();
    let seeds = &[b"escrow", signer.as_ref(), name.as_bytes(), &[ctx.bumps.escrow]];
    let signer_seeds = &[&seeds[..]];

    let transfer_accounts = Transfer {
        from: ctx.accounts.vault_a.to_account_info(),
        to: ctx.accounts.user_a_ata.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
        signer_seeds,
    );

    msg!("Before first cpi");
    token::transfer(cpi_ctx, ctx.accounts.vault_a.amount)?;
    msg!("After first cpi");

    // close vault a
    let close_a = CloseAccount {
        account: ctx.accounts.vault_a.to_account_info(),
        destination: ctx.accounts.signer.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    msg!("Before second cpi");
    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_a,
        signer_seeds,
    ))?;
    msg!("After second cpi");

    // close vault b
    let close_b = CloseAccount {
        account: ctx.accounts.vault_b.to_account_info(),
        destination: ctx.accounts.signer.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    msg!("Before third cpi!");
    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_b,
        signer_seeds,
    ))?;
    msg!("After third cpi!");
    
    Ok(())
}
