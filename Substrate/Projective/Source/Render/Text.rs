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

#[path = "Text/Cell_Text.rs"]
pub(in crate::Render) mod Cell_Text;

#[path = "Text/Expression_Lines.rs"]
pub(in crate::Render) mod Expression_Lines;

#[path = "Text/Fill.rs"]
pub(in crate::Render) mod Fill;

#[path = "Text/Is_Code.rs"]
pub(in crate::Render) mod Is_Code;

#[path = "Text/Key_Lines.rs"]
pub(in crate::Render) mod Key_Lines;

#[path = "Text/Plain.rs"]
pub(in crate::Render) mod Plain;

#[path = "Text/Value_Of.rs"]
pub(in crate::Render) mod Value_Of;

#[path = "Text/When_Lines.rs"]
pub(in crate::Render) mod When_Lines;
