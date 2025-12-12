use crate::errors::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::get_associated_token_address,
    token::{self, CloseAccount, Transfer},
};

use crate::contexts::fund_transfer::FundTransfer;

pub fn handler(ctx: Context<FundTransfer>, name: String, amount: u64) -> Result<()> {
    let user_a = ctx.accounts.user_a.key();
    let seeds = &[b"escrow".as_ref(), user_a.as_ref(), name.as_bytes(), &[ctx.bumps.escrow]];
    let signer_seeds = &[&seeds[..]];

    // deposit from user_b_ata to vault_b.
    let transfer_accounts = Transfer {
        from: ctx.accounts.user_b_ata.to_account_info(),
        to: ctx.accounts.vault_b.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );

    token::transfer(cpi_ctx, amount)?;

    // derive an ata for user_a with mint_b, and check if user_a_mint_b is same or not.
    let expected_user_a_ata =
        get_associated_token_address(&ctx.accounts.user_a.key(), &ctx.accounts.mint_b.key());

    require_keys_eq!(
        expected_user_a_ata.key(),
        ctx.accounts.user_a_ata_mint_b.key(),
        ErrorCode::InvalidATA
    );

    // derive an ata for user_b with mint_a, and check if user_b_mint_a is same or not.
    let expected_user_b_ata =
        get_associated_token_address(&ctx.accounts.signer.key(), &ctx.accounts.mint_a.key());

    require_keys_eq!(
        expected_user_b_ata,
        ctx.accounts.user_b_ata_mint_a.key(),
        ErrorCode::InvalidATA
    );

    ctx.accounts.vault_b.reload()?;

    // transfer from vault_b to user_a_mint_b
    let transfer_accounts_user_a = Transfer {
        from: ctx.accounts.vault_b.to_account_info(),
        to: ctx.accounts.user_a_ata_mint_b.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    let cpi_ctx_1 = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts_user_a,
        signer_seeds,
    );

    token::transfer(cpi_ctx_1, ctx.accounts.vault_b.amount)?;

    // transfer from vault_a to user_b_mint_a
    let transfer_accounts_user_b = Transfer {
        from: ctx.accounts.vault_a.to_account_info(),
        to: ctx.accounts.user_b_ata_mint_a.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    let cpi_ctx_2 = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts_user_b,
        signer_seeds,
    );

    token::transfer(cpi_ctx_2, ctx.accounts.vault_a.amount)?;

    // close vault a
    let close_vault_a = CloseAccount {
        account: ctx.accounts.vault_a.to_account_info(),
        destination: ctx.accounts.user_a.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_vault_a,
        signer_seeds,
    ))?;

    // close vault b
    let close_vault_b = CloseAccount {
        account: ctx.accounts.vault_b.to_account_info(),
        destination: ctx.accounts.user_a.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    msg!("fourth cpi!!!");
    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        close_vault_b,
        signer_seeds,
    ))?;
    msg!("after fourth cpi!!!");

    Ok(())
}
