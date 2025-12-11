use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub user_a: Pubkey,
    pub user_b: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
}
