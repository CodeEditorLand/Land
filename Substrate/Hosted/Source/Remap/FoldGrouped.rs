//! # Hosted::Remap::FoldGrouped: fold every destination group
//!
//! ## Contract
//!
//! - Each group is folded with `FoldCanonical` using the supplied order;
//!   `SourceOrder` preserves supplied item order, while `SortedKey` and
//!   `BalancedTree` sort items by source key first.
//! - A duplicate destination group is `InvalidPlan`, never a silent overwrite.
//! - The result is a `BTreeMap` keyed by destination.
//!
//! ## Limits
//!
//! - O(n log n) for sorted groups and O(n) result storage.

/// Folds grouped values into one value per destination.
pub fn Fn<S, D, V, C>(
	Groups:Vec<Grouped<S, D, V>>,

	Combine:&C,

	Order:FoldOrder,
) -> Result<BTreeMap<D, V>, RemapError<S, D>>
where
	D: Ord,
	S: Ord,
	C: Combine<Value = V>, {
	let mut Out:BTreeMap<D, V> = BTreeMap::new();

	for Group in Groups {
		let Grouped { Destination, Items } = Group;

		let mut Items = Items;

		if !matches!(Order, FoldOrder::SourceOrder) {
			Items.sort_by(|Left, Right| Left.0.cmp(&Right.0));
		}

		let Values:Vec<V> = Items.into_iter().map(|(_, Value)| Value).collect();

		let Some(Value) = super::FoldCanonical::Fn(Values, Combine, Order)
		else {
			continue;
		};

		if Out.insert(Destination, Value).is_some() {
			return Err(RemapError::InvalidPlan("duplicate destination group"));
		}
	}

	Ok(Out)
}

use std::collections::BTreeMap;

use super::{
	Combine::Combine,
	FoldOrder::FoldOrder,
	Grouped::Grouped,
	RemapError::RemapError,
};
