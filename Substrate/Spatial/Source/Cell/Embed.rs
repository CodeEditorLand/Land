//! # Spatial::Cell::Embed: the deterministic text-to-cell embedding
//!
//! ## Contract
//!
//! - `Hash::Fn` is FNV-1a 64-bit over the text.
//! - `Cell_Of_Hash::Fn` and `Cell_Of_Path::Fn` walk from the face-0 root down
//!   levels two bits at a time; `Key_Of::Fn` and `Key_Of_Path::Fn` render the
//!   canonical key.
//!
//! ## Limits
//!
//! - Pure arithmetic; no external S2 crate.

pub mod Cell_Of_Hash;

pub mod Cell_Of_Path;

pub mod Hash;

pub mod Key_Of;

pub mod Key_Of_Path;

pub mod Part_Levels;
