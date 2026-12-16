//! # Descriptor::Atom: one granular step row
//!
//! ## What this is
//!
//! The descriptor row of one atom: its name, its parameter names and the
//! function that applies the single step to the tokens a pipe has
//! accumulated.
//!
//! ## Why it exists
//!
//! Atoms are not callable by name; they are composed in a pipe or a shape
//! definition. The table lets a pipe resolve a step as an atom first and as a
//! shape second without reading anything outside its own tokens.
//!
//! ## What it refuses
//!
//! Nothing: the emitter refuses a wrong argument count at the step's span.

use proc_macro2::{Span, TokenStream as Stream};
use syn::Expr;

/// One granular atom: one step, applied to the tokens a pipe has accumulated.
pub(crate) struct Atom {
	pub(crate) Name:&'static str,

	pub(crate) Parameter:&'static [&'static str],

	pub(crate) Emit:fn(&Stream, &[Expr], Span) -> Result<Stream, String>,
}
