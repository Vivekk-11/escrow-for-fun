use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

use crate::{errors::ErrorCode, state::escrow::Escrow};

#[derive(Accounts)]
#[instruction(name: String)]
pub struct FundTransfer<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    pub mint_a: Box<Account<'info, Mint>>,
    pub mint_b: Box<Account<'info, Mint>>,

    /// CHECK: IDK
    #[account(
        mut,
        constraint = user_a.key() == escrow.user_a @ ErrorCode::InvalidUser
    )]
    pub user_a: AccountInfo<'info>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = user_a,
    )]
    pub user_a_ata: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint_b,
        associated_token::authority = user_a,
    )]
    pub user_a_ata_mint_b: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = signer,
    )]
    pub user_b_ata: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint_a,
        associated_token::authority = signer,
    )]
    pub user_b_ata_mint_a: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow,
    )]
    pub vault_a: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = escrow,
    )]
    pub vault_b: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        seeds = [b"escrow", user_a.key().as_ref(), name.as_bytes()],
        bump,
        constraint = signer.key() == escrow.user_b @ ErrorCode::InvalidUser,
        close = user_a
    )]
    pub escrow: Box<Account<'info, Escrow>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}