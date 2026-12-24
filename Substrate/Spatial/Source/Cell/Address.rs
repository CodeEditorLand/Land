//! # Spatial::Cell::Address: cell key, level, face and token
//!
//! ## Contract
//!
//! - `Key::Fn` renders a canonical 16-hex u64; `Parse_Key::Fn` MUST refuse
//!   anything else.
//! - `Level::Fn`, `Face::Fn` and `Token::Fn` read the u64 S2 layout.
//!
//! ## Limits
//!
//! - Pure u64 arithmetic only.

pub mod Face;

pub mod Key;

pub mod Level;

pub mod Parse_Key;

pub mod Token;
