//! # Eliminate::Contract::Options: the rules of one inlining pass
//!
//! ## Contract
//!
//! - `ContractOptionsRow` is the canonical `Carrier::Container<OptionsKind>`
//!   row: its typed body `Body` carries the two library rules of one inlining
//!   pass: `MaxSize` (the largest initialiser in AST nodes) and
//!   `InlineComments` (whether a binding with leading doc comments or
//!   attributes is eligible).
//! - `New::Fn()` starts from `Fallback::Size::Const` with `InlineComments`
//!   false; `New::Of(MaxSize)` and `New::With_Inline_Comments()` build the
//!   other common rule sets.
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

/// Typed body of one inlining-options Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// The largest AST node count an initialiser may have and still inline.
	pub MaxSize: usize,

	/// When `true`, bindings that carry leading doc comments or attributes
	/// are still eligible for inlining.
	pub InlineComments: bool,
}

/// Validates one inlining-options row body.
pub fn Validate_Options(_Body: &Body) -> Result<(), String> { Ok(()) }

::Carrier::Define_Container_Kind!(
	OptionsKind,
	"Options",
	Body,
	Validate_Options
);

/// Canonical inlining-options Container row alias.
pub type ContractOptionsRow = ::Carrier::Container<OptionsKind>;

pub mod New;
