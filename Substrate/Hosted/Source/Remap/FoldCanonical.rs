//! # Hosted::Remap::FoldCanonical: fold values in a declared order
//!
//! ## Contract
//!
//! - Empty input returns `None`.
//! - `SourceOrder` and `SortedKey` fold left in the supplied order; the caller
//!   supplies source-key order where `SortedKey` is required.
//! - `BalancedTree` uses `ReduceTree::Fn` with the fixed canonical split.
//!
//! ## Limits
//!
//! - No key sorting happens here; `FoldGrouped` sorts items when its order
//!   requires it.

/// Folds values in the selected order.
pub fn Fn<V, C>(Values:Vec<V>, Combine:&C, Order:FoldOrder) -> Option<V>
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
