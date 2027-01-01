//! # Hosted::Text::Builder: one canonical text accumulator
//!
//! ## Contract
//!
//! - `TextBuilderRow`: accumulates text through one canonical interface, appending
//!   every fragment into one owned `String` buffer so composing a large
//!   document never retains a vector of fragments or joins a second copy.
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
pub struct TextBuilderRow {

	Buffer:String,
}
