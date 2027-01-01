//! # Reactor::Capability::CapabilitySet: sorted set of available capability ids
//!
//! ## Contract
//!
//! - `new()` MUST return an empty set.
//! - `insert(capability)` MUST keep the set sorted and duplicate-free and
//!   return `true` only when the capability was newly added.
//! - `remove(capability)` MUST remove a present capability and return `true`,
//!   or return `false` when absent.
//! - `contains(capability)` MUST binary-search the sorted ids.
//! - `iter()` and `as_slice()` MUST yield the ids in ascending order.
//! - `From<&[Capability]>`, `From<Vec<Capability>>`, `FromIterator<Capability>`
//!   and `Extend<Capability>` MUST build or extend the set through `insert`,
//!   ignoring duplicates.
//!
//! ## Limits
//!
//! - The set records availability by id only; it does not own implementations.
//! - Insertion and removal are `O(n)` because ids live in a sorted `Vec`;
//!   membership is `O(log n)` and plans are assembled once.

#[path = "CapabilitySet/As_Slice.rs"]
pub mod As_Slice;

#[path = "CapabilitySet/Contains.rs"]
pub mod Contains;

#[path = "CapabilitySet/Insert.rs"]
pub mod Insert;

#[path = "CapabilitySet/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "CapabilitySet/Iter.rs"]
pub mod Iter;

#[path = "CapabilitySet/Len.rs"]
pub mod Len;

#[path = "CapabilitySet/New.rs"]
pub mod New;

#[path = "CapabilitySet/Remove.rs"]
pub mod Remove;

/// A sorted, duplicate-free set of capability ids that are available.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapabilitySet {
	/// Available capability ids in ascending order.
	ids: Vec<super::Capability>,
}

impl From<&[super::Capability]> for CapabilitySet {
	fn from(ids: &[super::Capability]) -> Self { ids.iter().copied().collect() }
}

impl From<Vec<super::Capability>> for CapabilitySet {
	fn from(ids: Vec<super::Capability>) -> Self { ids.into_iter().collect() }
}

impl FromIterator<super::Capability> for CapabilitySet {
	fn from_iter<I: IntoIterator<Item = super::Capability>>(ids: I) -> Self {
		let mut set = Self::new();

		set.extend(ids);

		set
	}
}

impl Extend<super::Capability> for CapabilitySet {
	fn extend<I: IntoIterator<Item = super::Capability>>(&mut self, ids: I) {
		for id in ids {
			self.insert(id);
		}
	}
}
