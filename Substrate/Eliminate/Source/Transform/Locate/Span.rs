//! # Eliminate::Transform::Locate::Span: a span or token list as byte offsets
//!
//! ## Contract
//!
//! - `Fn(Each:Span, Source:&str) -> Option<(usize, usize)>`: the byte range a
//!   `proc_macro2` span covers in `Source`, or `None` when it has no location.
//! - `Tokens::Fn<T:ToTokens>(Node:&T, Source:&str) -> Option<(usize, usize)>`:
//!   the byte range covering a node's first through last token.
//! - `Delete::Fn(Start:usize, End:usize, Source:&str) -> (usize, usize)`: the
//!   range to delete for a statement: the whole line when only whitespace
//!   surrounds it, otherwise the statement and the spaces that follow it.
//! - `MUST` convert one-based lines and zero-based character columns to byte
//!   offsets one character at a time (mechanism: `LineColToByte::Fn`).
//! - Refuses a span whose start and end are both zero, a line below one and a
//!   column past the end of the line (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Relies on `proc_macro2`'s line/column data; a synthetic span has no
//!   location.
//! - Does not validate the range against the token it came from; the caller
//!   checks the bytes with `Edit::Fn::Fn`.

/// The byte range a span covers in the source, when it carries one.
pub fn Fn(Each: Macro_Span, Source: &str) -> Option<(usize, usize)> {
	let Start = Each.start();

	let End = Each.end();

	let StartByte = LineColToByte::Fn(Source, Start.line, Start.column)?;

	let EndByte = LineColToByte::Fn(Source, End.line, End.column)?;

	match StartByte == 0 && EndByte == 0 {
		true => None,

		false => Some((StartByte, EndByte)),
	}
}

pub mod Delete;

mod LineColToByte;

pub mod Tokens;

use proc_macro2::Span as Macro_Span;
