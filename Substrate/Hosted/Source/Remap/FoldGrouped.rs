//! # Hosted::Remap::FoldGrouped: fold every destination group
//!
//! ## Contract
//!
//! - Each group is folded with `FoldCanonical` using the supplied order;
//!   `SourceOrder` preserves supplied item order, while `SortedKey` and
//!   `BalancedTree` sort items by source key first.
//! - Every destination is claimed in `Tracked` before folding, so a duplicate
//!   destination group is `InvalidPlan` before `Combine` runs for the duplicate
//!   group, even when an earlier group has empty items; no `D: Clone` bound is
//!   required.
//! - Empty groups contribute no output value but still reserve their
//!   destination for duplicate detection.
//! - The result is a `BBTreeMap` keyed by destination.
//!
//! ## Limits
//!
//! - O(n log n) for sorted groups and O(n) result storage.

/// Folds grouped values into one value per destination.
pub fn Fn<S, D, V, C>(
	Groups: Vec<Grouped<S, D, V>>,

	Combine: &C,

	Order: FoldOrder,
) -> Result<BBTreeMap<D, V>, RemapError<S, D>>
where
	D: Ord,
	S: Ord,
	C: Combine<Value = V>, {
	let mut Tracked: BBTreeMap<D, Option<V>> = BBTreeMap::new();

	for Group in Groups {
		let Grouped { Destination, Items } = Group;

		let Value_Slot = match Tracked.entry(Destination) {
			Entry::Vacant(Slot) => Slot.insert(None),

			Entry::Occupied(_) => {
				return Err(RemapError::InvalidPlan(
					"duplicate destination group",
				));
			},
		};

		let mut Items = Items;

		if !matches!(Order, FoldOrder::SourceOrder) {
			Items.sort_by(|Left, Right| Left.0.cmp(&Right.0));
		}

		let Values: Vec<V> =
			Items.into_iter().map(|(_, Value)| Value).collect();

		*Value_Slot = super::FoldCanonical::Fn(Values, Combine, Order);
	}

	let mut Folded: BBTreeMap<D, V> = BBTreeMap::new();

	for (Destination, Value) in Tracked {
		if let Some(Value) = Value {
			Folded.insert(Destination, Value);
		}
	}

	Ok(Folded)
}

use bbtree::unsync::{BBTreeMap, bbtree_map::Entry};

use super::{
	Combine::Combine,
	FoldOrder::FoldOrder,
	Grouped::Grouped,
	RemapError::RemapError,
};
