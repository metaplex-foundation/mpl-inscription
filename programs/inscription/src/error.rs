use num_derive::FromPrimitive;
use num_traits::FromPrimitive;
use solana_program::{msg, program_error::ProgramError};
use thiserror::Error;

#[derive(Error, Clone, Debug, Eq, PartialEq, FromPrimitive)]
pub enum MplInscriptionError {
    /// 0 - The account passed in was already initialized.
    #[error("The account has already been initialized")]
    AlreadyInitialized,

    /// 1 - The account passed isn't initialized.
    #[error("The account has not yet been initialized")]
    NotInitialized,

    /// 2 - The key for the JSON metadata account is invalid.
    #[error("The key for the account is invalid.")]
    DerivedKeyInvalid,

    /// 3 - The system program account is invalid.
    #[error("The system program account is invalid.")]
    InvalidSystemProgram,

    /// 4 - The JSON data is invalid.
    #[error("The JSON data is invalid.")]
    InvalidJson,

    /// 5 - Borsh failed to serialize this account.
    #[error("Borsh failed to serialize this account.")]
    BorshSerializeError,

    /// 6 - Borsh failed to deserialize this account.
    #[error("Borsh failed to deserialize this account.")]
    BorshDeserializeError,

    /// 7 - The payer does not have authority to perform this action.
    #[error("The payer does not have authority to perform this action.")]
    InvalidAuthority,

    /// 8 - Numerical Overflow
    #[error("Numerical Overflow")]
    NumericalOverflow,

    /// 9 - Incorrect Owner
    #[error("Incorrect Owner")]
    IncorrectOwner,

    /// 10 - Mint Mismatch
    #[error("Mint Mismatch between Metadata and Mint Accounts.")]
    MintMismatch,

    /// 11 - Invalid Token Standard
    #[error("Must be a NonFungible Token")]
    InvalidTokenStandard,

    /// 12 - Not enough tokens
    #[error("Not enough tokens in the provided token account.")]
    NotEnoughTokens,

    /// 13 - Invalid Shard Account
    #[error("The shard account is invalid.")]
    InvalidShardAccount,

    /// 14 - Association Tag Cannot Be Blank
    #[error("The association tag cannot be blank.")]
    AssociationTagCannotBeBlank,

    /// 15 - Association Tag Too Long
    #[error("The association tag is too long.")]
    AssociationTagTooLong,

    /// 16 - Authority Already Exists
    #[error("The authority already exists.")]
    AuthorityAlreadyExists,

    /// 17 - Remaining Associated Inscription Accounts
    #[error("Cannot close Inscription accounts until all Associated Inscriptions are closed.")]
    RemainingAssociatedInscriptionAccounts,

    /// 18 - Invalid Inscription Metadata Account
    #[error("The inscription metadata account is invalid.")]
    InvalidInscriptionMetadataAccount,
}

impl From<MplInscriptionError> for ProgramError {
    fn from(e: MplInscriptionError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

/// Log a readable message for an error returned by the program.
pub(crate) fn print_error(error: &ProgramError) {
    match error {
        ProgramError::Custom(code) => match MplInscriptionError::from_u32(*code) {
            Some(error) => msg!("{}", error),
            None => msg!("Error: Unknown"),
        },
        error => msg!("Error: {}", error),
    }
}
