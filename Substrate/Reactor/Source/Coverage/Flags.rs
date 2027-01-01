//! # Reactor::Coverage::Flags: metadata flags a rule may test
//!
//! ## Contract
//!
//! - `NOTIFICATION` marks a fire-and-forget event; `REQUEST` marks a call that
//!   expects a value; `KNOWN` marks a method present in a known registry;
//!   `EXTENSION_HOST` marks a method claimed by an extension host;
//!   `HIGH_PRIORITY` and `LOW_PRIORITY` carry a caller's scheduling lane.
//! - `contains(flag)` MUST be true only when every bit of `flag` is set.
//! - `insert` MUST be idempotent and `union` MUST return the combined flags.
//!
//! ## Limits
//!
//! - Flags carry no payload, arguments or implementation state.

/// Metadata flags supplied to rule predicates and flag requirements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Flags(u32);

impl Flags {
	/// No flags set.
	pub const EMPTY: Self = Self(0);

	/// A fire-and-forget event or notification.
	pub const NOTIFICATION: Self = Self(1 << 0);

	/// A call that expects a returned value.
	pub const REQUEST: Self = Self(1 << 1);

	/// The method is present in a known channel registry.
	pub const KNOWN: Self = Self(1 << 2);

	/// An extension host claims the method.
	pub const EXTENSION_HOST: Self = Self(1 << 3);

	/// The caller's scheduling lane is high priority.
	pub const HIGH_PRIORITY: Self = Self(1 << 4);

	/// The caller's scheduling lane is low priority.
	pub const LOW_PRIORITY: Self = Self(1 << 5);

	/// Build flags from raw bits.
	pub const fn new(bits: u32) -> Self { Self(bits) }

	/// The raw bits.
	pub const fn bits(self) -> u32 { self.0 }

	/// Empty flags.
	pub const fn empty() -> Self { Self(0) }

	/// Whether every bit of `flag` is set.
	pub const fn contains(self, flag: Self) -> bool {
		self.0 & flag.0 == flag.0
	}

	/// Set every bit of `flag`.
	pub const fn insert(&mut self, flag: Self) { self.0 |= flag.0; }

	/// Clear every bit of `flag`.
	pub const fn remove(&mut self, flag: Self) { self.0 &= !flag.0; }

	/// Return the combined flags without mutating `self`.
	pub const fn union(self, flag: Self) -> Self { Self(self.0 | flag.0) }

	/// Whether no flag is set.
	pub const fn is_empty(self) -> bool { self.0 == 0 }

	/// Whether `NOTIFICATION` is set.
	pub const fn is_notification(self) -> bool {
		self.contains(Self::NOTIFICATION)
	}

	/// Whether `REQUEST` is set.
	pub const fn is_request(self) -> bool { self.contains(Self::REQUEST) }
}

impl std::ops::BitOr for Flags {
	type Output = Self;

	fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

impl std::ops::BitOrAssign for Flags {
	fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
