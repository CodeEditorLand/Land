//! # Hosted::Remap::Parallel::FoldCanonical: parallel canonical tree fold
//!
//! ## Contract
//!
//! - `BalancedTree` uses the same fixed split as `ReduceTree` (largest power of
//!   two strictly less than `n`) and joins the two recursive halves, so
//!   floating-point bits match the sequential canonical tree.
//! - `SourceOrder` and `SortedKey` remain sequential because their order is the
//!   contract; `None` or wasm always calls the core `FoldCanonical`.
//! - `Some(Pool)` uses `Hosted::Execution::Rayon::Install`; nested joins run on
//!   the installed pool.
//!
//! ## Limits
//!
//! - Only `BalancedTree` is parallel; left folds are intentionally unchanged.

/// Folds values, parallelizing only the canonical balanced tree.
pub fn Fn<V, C>(
	Values: Vec<V>,

	Combine: &C,

	Order: FoldOrder,

	Pool: super::Pool<'_>,
) -> Option<V>
where
	V: Send,
	C: Combine<Value = V> + Sync, {
	#[cfg(not(target_family = "wasm"))]
	{
		if Pool.is_some() && matches!(Order, FoldOrder::BalancedTree) {
			return crate::Execution::Rayon::Install(Pool, || {
				Reduce_Parallel(Values, Combine)
			});
		}

		let _ = Pool;

		super::super::FoldCanonical::Fn(Values, Combine, Order)
	}

	#[cfg(target_family = "wasm")]
	{
		let _ = Pool;

		super::super::FoldCanonical::Fn(Values, Combine, Order)
	}
}

#[cfg(not(target_family = "wasm"))]
fn Reduce_Parallel<V, C>(Values: Vec<V>, Combine: &C) -> Option<V>
where
	V: Send,
	C: Combine<Value = V> + Sync, {
	if Values.is_empty() {
		return None;
	}

	if Values.len() == 1 {
		return Values.into_iter().next();
	}

	let Split = Split_At(Values.len());

	let mut Left = Values;

	let Right = Left.split_off(Split);

	let (Left_Value, Right_Value) = rayon::join(
		|| Reduce_Parallel(Left, Combine),
		|| Reduce_Parallel(Right, Combine),
	);

	let Left_Value = Left_Value?;

	let Right_Value = Right_Value?;

	Some(Combine.Combine(Left_Value, Right_Value))
}

#[cfg(not(target_family = "wasm"))]
fn Split_At(Count: usize) -> usize {
	let mut Split = 1usize;

	while Split.saturating_mul(2) < Count {
		Split = Split.saturating_mul(2);
	}

	Split
}

use super::super::{Combine::Combine, FoldOrder::FoldOrder};
