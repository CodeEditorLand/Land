//! # Projective::Render::Text: cell text, escaping and expression lines
//!
//! ## Contract
//!
//! - `Cell_Text::Fn` reads one cell's text.
//! - `Value_Of::Fn` and `Fill::Fn` extract and substitute `{Field}` templates.
//! - `Is_Code::Fn` and `Plain::Fn` classify and escape cell text.
//! - `When_Lines::Fn`, `Key_Lines::Fn` and `Expression_Lines::Fn` break
//!   expressions into indented lines.
//!
//! ## Limits
//!
//! - Pure text helpers; no rendering or I/O.

pub(in crate::Render) mod Cell_Text;

pub(in crate::Render) mod Expression_Lines;

pub(in crate::Render) mod Fill;

pub(in crate::Render) mod Is_Code;

pub(in crate::Render) mod Key_Lines;

pub(in crate::Render) mod Plain;

pub(in crate::Render) mod Value_Of;

pub(in crate::Render) mod When_Lines;
