//! # Hosted::Remap::Parallel::FoldGrouped: parallel per-destination folds
//!
//! ## Contract
//!
//! - Each non-empty group is folded by the core `FoldGrouped` for one group; an
//!   empty group contributes `(destination, None)`. Groups are processed in
//!   parallel and merged in group order through one destination tracker.
//! - Every destination group, including an empty group, is tracked exactly
//!   once; a duplicate destination group is `InvalidPlan`, never a silent
//!   overwrite.
//! - `None` or wasm calls the core `FoldGrouped`; `Some(Pool)` uses
//!   `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - Per-group fold order is unchanged from the core; only groups are parallel.

/// Folds groups in parallel and merges the deterministic results.
pub fn Fn<S, D, V, C>(
	Groups: Vec<Grouped<S, D, V>>,

	Combine: &C,

	Order: FoldOrder,

	Pool: super::Pool<'_>,
) -> Result<BBTreeMap<D, V>, RemapError<S, D>>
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
	Groups: Vec<Grouped<S, D, V>>,

	Combine: &C,

	Order: FoldOrder,
) -> Result<BBTreeMap<D, V>, RemapError<S, D>>
where
	D: Ord + Send,
	S: Ord + Send,
	V: Send,
	C: Combine<Value = V> + Sync, {
	let Partials: Vec<Result<Option<(D, Option<V>)>, RemapError<S, D>>> =
		Groups
			.into_par_iter()
			.map(|Group| Fold_Group(Group, Combine, Order))
			.collect();

	let mut Tracked: BBTreeMap<D, Option<V>> = BBTreeMap::new();

	for Partial in Partials {
		if let Some((Destination, Value)) = Partial? {
			match Tracked.entry(Destination) {
				Entry::Vacant(Slot) => {
					Slot.insert(Value);
				},

				Entry::Occupied(_) => {
					return Err(RemapError::InvalidPlan(
						"duplicate destination group",
					));
				},
			}
		}
	}

	let mut Out: BBTreeMap<D, V> = BBTreeMap::new();

	for (Destination, Value) in Tracked {
		if let Some(Value) = Value {
			Out.insert(Destination, Value);
		}
	}

	Ok(Out)
}

#[cfg(not(target_family = "wasm"))]
fn Fold_Group<S, D, V, C>(
	Group: Grouped<S, D, V>,

	Combine: &C,

	Order: FoldOrder,
) -> Result<Option<(D, Option<V>)>, RemapError<S, D>>
where
	D: Ord,
	S: Ord,
	C: Combine<Value = V>, {
	if Group.Items.is_empty() {
		return Ok(Some((Group.Destination, None)));
	}

	let Partial = super::super::FoldGrouped::Fn(vec![Group], Combine, Order)?;

	Ok(Partial
		.into_iter()
		.next()
		.map(|(Destination, Value)| (Destination, Some(Value))))
}

#[cfg(not(target_family = "wasm"))]
use bbtree::unsync::{BBTreeMap, bbtree_map::Entry};
use rayon::prelude::*;

use super::super::{
	Combine::Combine,
	FoldOrder::FoldOrder,
	Grouped::Grouped,
	RemapError::RemapError,
};
