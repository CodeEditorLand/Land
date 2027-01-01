//! # Eliminate::Contract::Error: every way an inlining pass fails
//!
//! ## Contract
//!
//! - `ContractErrorEnum`: the closed set of failures: `Parse` for Rust source,
//!   `Script` for a script (unsupported extension, parse diagnostic,
//!   overlapping edit or a tsrs type-check refusal) and `Write` for a failed
//!   `Emit` write.
//! - `MUST` name the file in every variant (mechanism: `Path` field and
//!   `#[error(...)]` format); `Parse` keeps the `syn` error, `Script` and
//!   `Write` carry the diagnostic text.
//!
//! ## Limits
//!
//! - Does not carry read or glob failures; the caller's walk layer owns those.
//! - Does not classify a failure beyond the three variants.
//!
//! Because: the library transforms text and writes its own `Emit` stage, so
//! its failure set is the two parse failures and the write; read and pattern
//! errors belong to the caller.

/// Every way an inlining pass can fail.
#[derive(Error, Debug)]
pub enum ContractErrorEnum {
	/// A Rust source file did not parse.
	#[error("Parse error in {Path}: {Source}")]
	Parse { Path: String, Source: syn::Error },

	/// A script file did not parse, carries no supported extension, or failed
	/// the tsrs type-check gate.
	#[error("Parse error in {Path}: {Source}")]
	Script { Path: String, Source: String },

	/// The `Emit` stage could not write the file.
	#[error("Write error in {Path}: {Source}")]
	Write { Path: String, Source: String },
}

use thiserror::Error;
