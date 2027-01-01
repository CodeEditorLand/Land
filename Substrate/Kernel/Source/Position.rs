//! # Kernel::Position: a zero-based position in a sequence
//!
//! ## Contract
//!
//! - `Struct(<Index>)` is a zero-based cursor; `New::Fn(<Index>)` MUST keep the
//!   index unchanged.
//! - `Index::Fn()` MUST return the stored index; `IsStart::Fn()` MUST be true
//!   iff it is 0.
//! - `Next::Fn()` MUST return `Some(Position(Index + 1))`, or `None` when it
//!   would overflow.
//! - `Previous::Fn()` MUST return `Some(Position(Index - 1))` for `Index > 0`,
//!   else `None`.
//! - `Offset::Fn(<Delta>)` MUST add a signed delta with checked bounds; a
//!   result below zero or above `usize::MAX` MUST be `None`.
//! - `Distance::Fn(<Other>)` MUST return `Some(Other - Self)` when `Other >=
//!   Self`, else `None`.
//!
//! ## Limits
//!
//! - A position knows no sequence length: callers check the upper bound.
//! - No iterator, no allocation, no I/O.
//!
//! Schema index: this file holds `Position::KernelPosition` and declares its
//! children.

pub mod Distance;

pub mod Index;

pub mod IsStart;

pub mod New;

pub mod Next;

pub mod Offset;

pub mod Previous;

/// A zero-based position in a sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KernelPosition(usize);
