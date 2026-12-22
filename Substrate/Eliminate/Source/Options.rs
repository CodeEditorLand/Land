//! # Eliminate::Options: the rules of one inlining pass
//!
//! ## Contract
//!
//! - `Struct`: the two library rules of one inlining pass: `MaxSize` (the
//!   largest initialiser in AST nodes) and `InlineComments` (whether a binding
//!   with leading doc comments or attributes is eligible).
//! - `Struct::Default() -> Struct`: `MaxSize` from `Fallback::Size`,
//!   `InlineComments` false.
//! - `MUST` keep every field name PascalCase (mechanism: crate-level
//!   `non_snake_case` allowance).
//!
//! ## Limits
//!
//! - Does not carry the CLI's walk flags (`Path`, `Glob`, `DryRun`, `Verbose`,
//!   `Reformat`); `Maintain`'s `CLI::Eliminate::Struct` owns those.
//! - Does not validate `MaxSize`.
//!
//! Because: an emitter only chooses what may be inlined, not where a walk
//! goes; the CLI flags stay in the CLI layer.

use crate::Fallback::Size;

/// The rules of one inlining pass.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The largest AST node count an initialiser may have and still inline.
	pub MaxSize:usize,

	/// When `true`, bindings that carry leading doc comments or attributes
	/// are still eligible for inlining.
	pub InlineComments:bool,
}

impl Struct {

	/// The rules an inlining pass starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self {
		Self { InlineComments:false, MaxSize:Size::Const }
	}
}
