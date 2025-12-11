use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid ATA")]
    InvalidATA,

    #[msg("Invalid User")]
    InvalidUser,
}
