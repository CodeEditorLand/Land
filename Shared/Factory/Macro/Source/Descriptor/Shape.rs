//! # Descriptor::Shape: one callable lexeme row
//!
//! ## What this is
//!
//! The descriptor row of one named shape: its stable `ID`, its spelling, its
//! parameter names, its composition text and the emitter function pointer.
//!
//! ## Why it exists
//!
//! `ID` is the stable number a report or a future Intake table keys on, while
//! the surface stays the name because a number cannot say what it meant when
//! it is refused. A plain function pointer keeps the whole registry `const`.
//!
//! ## What it refuses
//!
//! Nothing: a row is data; `Expand::Call` decides whether the name exists and
//! the emitter decides whether the arity is right.

use proc_macro2::TokenStream as Stream;

use crate::Invocation::Call;

/// One named shape: its number, its spelling and the template that emits it.
pub(crate) struct Shape {
	pub(crate) ID:u16,

	pub(crate) Name:&'static str,

	pub(crate) Parameter:&'static [&'static str],

	pub(crate) Composition:&'static str,

	pub(crate) Emit:fn(&Call) -> Result<Stream, String>,
}
