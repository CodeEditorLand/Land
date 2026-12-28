//! # Hosted::Text::Builder: one canonical text accumulator
//!
//! ## Contract
//!
//! - `Struct`: accumulates text through one canonical interface.
//! - `New::Fn`/`Text::Fn`/`Line::Fn`/`Char::Fn`/`Finish::Fn` live in the child
//!   modules.
//!
//! ## Limits
//!
//! - Concatenates only; no formatting or parsing is performed.

pub mod Char;

pub mod Finish;

pub mod Line;

pub mod New;

pub mod Text;

/// Accumulates text through one canonical interface.
#[derive(Default)]
pub struct Struct {

	Parts:Vec<String>,
}
