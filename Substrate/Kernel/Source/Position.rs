//! # Kernel::Position: a zero-based position in a sequence
//!
//! ## Contract
//!
//! - `Position(<Index>)` is a zero-based cursor; `New(<Index>)` MUST keep the
//!   index unchanged.
//! - `Index()` MUST return the stored index; `Is_Start()` MUST be true iff it
//!   is 0.
//! - `Next()` MUST return `Some(Position(Index + 1))`, or `None` when it would
//!   overflow.
//! - `Previous()` MUST return `Some(Position(Index - 1))` for `Index > 0`, else
//!   `None`.
//! - `Offset(<Delta>)` MUST add a signed delta with checked bounds; a result
//!   below zero or above `usize::MAX` MUST be `None`.
//! - `Distance(<Other>)` MUST return `Some(Other - Self)` when `Other >= Self`,
//!   else `None`.
//!
//! ## Limits
//!
//! - A position knows no sequence length: callers check the upper bound.
//! - No iterator, no allocation, no I/O.

/// A zero-based position in a sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(usize);

impl Position {

	/// Build a position at `Index`.
	pub fn New(Index:usize) -> Self { Self(Index) }

	/// The stored zero-based index.
	pub fn Index(self) -> usize { self.0 }

	/// Whether this is the first position.
	pub fn Is_Start(self) -> bool { self.0 == 0 }

	/// The next position, or `None` at `usize::MAX`.
	pub fn Next(self) -> Option<Self> { self.0.checked_add(1).map(Self) }

	/// The previous position, or `None` at zero.
	pub fn Previous(self) -> Option<Self> { self.0.checked_sub(1).map(Self) }

	/// Move by a signed delta, returning `None` when the result is out of
	/// range.
	pub fn Offset(self, Delta:isize) -> Option<Self> {
		if Delta >= 0 {
			self.0.checked_add(Delta as usize).map(Self)
		} else {
			self.0.checked_sub(Delta.unsigned_abs()).map(Self)
		}
	}

	/// The distance from this position to `Other`, when `Other >= Self`.
	pub fn Distance(self, Other:Self) -> Option<usize> {
		Other.0.checked_sub(self.0)
	}
}
