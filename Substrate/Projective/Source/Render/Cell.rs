//! # Projective::Render::Cell: one table cell before rendering
//!
//! ## Contract
//!
//! - `Enum` is one table cell before rendering: its text and whether it is
//!   known to be code. The data's own type decides: a JSON array or object is
//!   code even when its strings carry spaces; everything else falls back to the
//!   text-shape rule (`Is_Code`).
//!
//! ## Limits
//!
//! - A plain value; `Cell_Text::Fn` reads it.

/// One table cell before rendering: its text and whether it is known to be
/// code. The data's own type decides: a JSON array or object is code even
/// when its strings carry spaces; everything else falls back to the
/// text-shape rule (`Is_Code`).
pub enum Enum {

	/// Decide from the text: a whitespace-free scalar is code, prose is plain.
	Auto(String),

	/// Inline code regardless of whitespace: a JSON array or object.
	Code(String),
}
