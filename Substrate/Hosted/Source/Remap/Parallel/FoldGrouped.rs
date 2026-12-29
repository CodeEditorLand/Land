//! # Hosted::Remap::Parallel::FoldGrouped: parallel per-destination folds
//!
//! ## Contract
//!
//! - Each group is folded by the core `FoldGrouped` for one group; groups are
//!   processed in parallel and their maps are merged in group order.
//! - A duplicate destination group is `InvalidPlan`, never a silent overwrite.
//! - `None` or wasm calls the core `FoldGrouped`; `Some(Pool)` uses
//!   `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - Per-group fold order is unchanged from the core; only groups are parallel.

/// Folds groups in parallel and merges the deterministic results.
pub fn Fn<S, D, V, C>(
	Groups:Vec<Grouped<S, D, V>>,
	Combine:&C,
	Order:FoldOrder,
	Pool:super::Pool<'_>,
) -> Result<BTreeMap<D, V>, RemapError<S, D>>
where
	D: Ord + Send,
	S: Ord + Send,
	V: Send,
	C: Combine<Value = V> + Sync, {
	#[cfg(not(target_family = "wasm"))]
	{
		if Pool.is_none() {
			return super::super::FoldGrouped::Fn(Groups, Combine, Order);
		}

		return crate::Execution::Rayon::Install(Pool, || {
			FoldGrouped_Parallel(Groups, Combine, Order)
		});
	}

	#[cfg(target_family = "wasm")]
	{
		let _ = Pool;

		super::super::FoldGrouped::Fn(Groups, Combine, Order)
	}
}

#[cfg(not(target_family = "wasm"))]
fn FoldGrouped_Parallel<S, D, V, C>(
	Groups:Vec<Grouped<S, D, V>>,
	Combine:&C,
	Order:FoldOrder,
) -> Result<BTreeMap<D, V>, RemapError<S, D>>
where
	D: Ord + Send,
	S: Ord + Send,
	V: Send,
	C: Combine<Value = V> + Sync, {
	let Partials:Vec<Result<BTreeMap<D, V>, RemapError<S, D>>> = Groups
		.into_par_iter()
		.map(|Group| super::super::FoldGrouped::Fn(vec![Group], Combine, Order))
		.collect();

	let mut Out:BTreeMap<D, V> = BTreeMap::new();

	for Partial in Partials {
		for (Destination, Value) in Partial? {
			if Out.insert(Destination, Value).is_some() {
				return Err(RemapError::InvalidPlan(
					"duplicate destination group",
				));
			}
		}
	}

	Ok(Out)
}

use std::collections::BTreeMap;

#[cfg(not(target_family = "wasm"))]
use rayon::prelude::*;

use super::super::{
	Combine::Combine,
	FoldOrder::FoldOrder,
	Grouped::Grouped,
	RemapError::RemapError,
};
