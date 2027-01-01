//! # Hosted::Remap::FoldCanonical: fold values in a declared order
//!
//! ## Contract
//!
//! - Empty input returns `None`.
//! - `SourceOrder` and `SortedKey` both fold left in the supplied order: values
//!   carry no keys here, so `SortedKey` cannot sort.
//! - `BalancedTree` uses `ReduceTree::Fn` over the supplied order with the
//!   fixed canonical split; it does not sort either.
//! - Callers that need source-key order use `FoldGrouped`, which sorts grouped
//!   items for `SortedKey` and `BalancedTree`, or pass values already sorted.
//!
//! ## Limits
//!
//! - No key sorting happens here; `FoldGrouped` owns source-key sorting.

/// Folds values in the selected order.
pub fn Fn<V, C>(Values: Vec<V>, Combine: &C, Order: FoldOrder) -> Option<V>
where
	C: Combine<Value = V>, {
	if Values.is_empty() {
		return None;
	}

	match Order {
		FoldOrder::BalancedTree => super::ReduceTree::Fn(Values, Combine),

		FoldOrder::SourceOrder | FoldOrder::SortedKey => {
			let mut Iter = Values.into_iter();

			let mut Accumulator = Iter.next()?;

			for Value in Iter {
				Accumulator = Combine.Combine(Accumulator, Value);
			}

			Some(Accumulator)
		},
	}
}

use super::{Combine::Combine, FoldOrder::FoldOrder};
