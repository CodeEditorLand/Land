//! # Eliminate::Transform::Apply::Rewrite: the AST inliner
//!
//! ## Contract
//!
//! - `Fn(AST:&mut syn::File, Options:&Contract::Options::ContractOptionsRow) ->
//!   bool`: remove every eligible binding from the parsed file, inner blocks
//!   first, and report whether at least one binding was removed.
//! - `MUST` revisit a block until `Decide::Eligible::Fn::Fn` yields no
//!   removable binding (mechanism: `loop` in `Struct::Eliminate`).
//! - `MUST` process inner blocks before the block that contains them
//!   (mechanism: `visit_block_mut` recurses first).
//! - `MUST` substitute the first read only, and refuse an impure replacement in
//!   a borrowing position (mechanism: `Substitutor::RewriteSubstitutor`).
//! - `MUST NOT` splice into a `quote!` or `quote_spanned!` token stream
//!   (mechanism: `Locate::Find::Is_Quote::Fn`).
//!
//! ## Limits
//!
//! - Does not render text; the caller unparses the mutated tree.
//! - Does not check that the rewritten tree still compiles beyond what the
//!   `Eligible` predicates state.
//! - Reports one `bool`; it does not say how many bindings moved.
//!
//! Implementation detail: `Substitute`, `Substitutor` and `IsTargetIdentifier`
//! are the replacement walk this file alone performs.

/// Remove every eligible binding from a parsed file, inner blocks first.
pub fn Fn(AST: &mut syn::File, Options: &Options::ContractOptionsRow) -> bool {
	let mut Rewriter = Struct::ApplyRewrite { Changed: false, Options };

	syn::visit_mut::visit_file_mut(&mut Rewriter, AST);

	Rewriter.Changed || Top::Fn(AST, Options)
}

mod IsTargetIdentifier;

mod Replacer;

mod Struct;

mod Substitute;

mod Substitutor;

mod Top;

mod Typed;

use crate::Contract::Options;
