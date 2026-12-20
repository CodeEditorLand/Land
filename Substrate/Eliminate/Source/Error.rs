//! # Eliminate::Error: every way an inlining pass fails
//!
//! ## Contract
//!
//! - `Enum`: the closed set of failures: `IO`, `Parse`, `Script` and
//!   `GlobPattern`.
//! - `MUST` keep each conversion's source error (mechanism: `#[from]` on `IO`
//!   and `GlobPattern`; `Source` fields on `Parse` and `Script`).
//! - `MUST` name the file in `Parse` and `Script` (mechanism: `Path` field and
//!   `#[error(...)]` format); `IO` and `GlobPattern` carry the library error.
//!
//! ## Limits
//!
//! - Does not classify a failure beyond the four variants.
//! - Does not report which inlining stage failed beyond the variant.
//!
//! Because: the transform walks a tree and writes files back, so a failure
//! has to say which file and which stage stopped it; one enum keeps the list
//! closed and lets `?` convert each library error once.

use thiserror::Error;

/// Every way an inlining pass can fail.
#[derive(Error, Debug)]
pub enum Enum {
	/// An operating-system error.
	#[error("IO error: {0}")]
	IO(#[from] std::io::Error),

	/// A source file did not parse.
	#[error("Parse error in {Path}: {Source}")]
	Parse { Path:String, Source:syn::Error },

	/// A script file did not parse, or carries no supported extension.
	#[error("Parse error in {Path}: {Source}")]
	Script { Path:String, Source:String },

	/// A glob pattern did not compile.
	///
	/// Two tokens because the failure is the pattern, not the glob library;
	/// no single word carries both.
	#[error("Glob pattern error: {0}")]
	GlobPattern(#[from] globset::Error),
}
