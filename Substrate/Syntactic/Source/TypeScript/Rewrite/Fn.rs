//! # Syntactic::TypeScript::Rewrite::Fn: parse once, walk the AST, apply spans

/// Parse one module once, run the caller's AST pass, and apply its span edits.
///
/// # Errors
///
/// Returns `Fault::Parse` with structured diagnostics, the pass's own fault,
/// or `Fault::Refusal` when the collected edits cannot be applied.
pub fn Fn<'a, R>(
	Source: &'a str,

	FilePath: &str,

	Rewrite: R,
) -> Result<String, Fault>
where
	R: for<'p> FnOnce(&Program<'p>, &mut Edits<'a>) -> Result<(), Fault>, {
	let Allocator = Allocator::default();

	let Parsed = Parse::File::Fn(&Allocator, Source, FilePath);

	let Diagnostics = Parse::Report::Fn(&Parsed);

	if !Diagnostics.is_empty() {
		return Err(Fault::Parse(Diagnostics));
	}

	let mut Edits = Edits::New(Source);

	Rewrite(&Parsed.program, &mut Edits)?;

	Edits.Apply()
}

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::TypeScript::{
	Parse,
	Rewrite::{Edits::RewriteEdits as Edits, Fault::RewriteFaultEnum as Fault},
};
