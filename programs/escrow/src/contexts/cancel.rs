use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::{errors::ErrorCode, state::escrow::Escrow};

#[derive(Accounts)]
#[instruction(name: String)]
pub struct Cancel<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    pub mint_a: Account<'info, Mint>,

    pub mint_b: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = signer
    )]
    pub user_a_ata: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = escrow
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"escrow", signer.key().as_ref(), name.as_bytes()],
        constraint = signer.key() == escrow.user_a @ ErrorCode::InvalidUser,
        close = signer,
        bump,
    )]
    pub escrow: Account<'info, Escrow>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
