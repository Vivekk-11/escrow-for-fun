use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::state::escrow::Escrow;

#[derive(Accounts)]
#[instruction(name: String)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,

    /// CHECK: IDK
    pub user_a: AccountInfo<'info>,

    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint_a,
        associated_token::authority = signer
    )]
    pub user_a_ata: Account<'info, TokenAccount>,

    /// CHECK: IDK
    pub user_b: AccountInfo<'info>,

    #[account(
        init,
        payer = signer,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = signer,
        associated_token::mint = mint_b,
        associated_token::authority = escrow
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = signer, 
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", signer.key().as_ref(), name.as_bytes()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
