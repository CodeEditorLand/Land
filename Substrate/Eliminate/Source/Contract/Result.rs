//! # Eliminate::Contract::Result: the alias every inlining pass returns
//!
//! ## Contract
//!
//! - `Type<T>`: `std::result::Result<T,
//!   Eliminate::Contract::Error::ContractErrorEnum>`.
//! - `MUST` keep the error type fixed to
//!   `Eliminate::Contract::Error::ContractErrorEnum` (mechanism: type alias).
//!
//! ## Limits
//!
//! - Does not add a second error parameter or convert to `anyhow`.
//!
//! Because: a reader meets `Type<Option<String>>` and knows which failure it
//! matches without following the enum.

/// The result every inlining pass returns.
pub type ContractResultType<T> =
	std::result::Result<T, super::Error::ContractErrorEnum>;
