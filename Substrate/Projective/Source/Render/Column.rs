//! # Projective::Render::Column: one column of a projection
//!
//! ## Contract
//!
//! - `Struct` holds one column's header and a template with `{Field}`
//!   placeholders.
//!
//! ## Limits
//!
//! - A plain value; `Table::Fn` assembles the table from it.

/// One column of a projection: the header and a template with `{Field}`
/// placeholders.
pub struct Struct<'a> {

	pub Header:&'a str,

	pub Template:&'a str,
}
