//! # Hosted::Line: line-oriented output composition
//!
//! ## Contract
//!
//! - `Join::Fn(<Lines>) -> String`: joins lines with one newline.
//! - `End::Fn(<Text>) -> String`: returns `<Text>` followed by one newline.
//! - `Block::Fn(<Lines>) -> String`: joins lines and terminates the block with
//!   one newline; empty input yields `""`.
//!
//! ## Limits
//!
//! - No trailing whitespace is trimmed and no line is wrapped.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Block;

pub mod End;

pub mod Join;
