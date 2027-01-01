//! # Hosted::Remap::Parallel::GroupByKey: deterministic parallel policy
//!
//! ## Contract
//!
//! - Destinations are computed in parallel and sorted by `(destination,
//!   source)` with Rayon's stable `par_sort_by`.
//! - `Reject` returns the deterministic minimum collision; `Reduce` folds each
//!   group with the core `FoldGrouped` and merges in group order; duplicate
//!   destination groups are `InvalidPlan`.
//! - `LastWinsSequential` always delegates to the sequential core, even when a
//!   pool is supplied.
//! - `None` or wasm calls the core `GroupByKey`; `Some(Pool)` uses
//!   `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - `Reject` and `LastWinsSequential` still require a `C: Combine` type
//!   parameter; their reducer value is never invoked.

/// Applies a collision policy with parallel projection and sorting.
pub fn Fn<R, V, C>(
	Entries:Vec<Entry<R::SourceKey, V>>,

	Plan:&R,

	Policy:CollisionPolicy<C>,

	Pool:super::Pool<'_>,
) -> Result<
	BBTreeMap<R::DestinationKey, V>,

	RemapError<R::SourceKey, R::DestinationKey>,

>
where
	R: RemapDescriptor + Sync,

	R::DestinationKey: Ord + Send,

	R::SourceKey: Ord + Send,

	V: Send,

	C: Combine<Value = V> + Send + Sync, {

	#[cfg(not(target_family = "wasm"))]
	{
		if matches!(&Policy, CollisionPolicy::LastWinsSequential) {
			let _ = Pool;

			return super::super::GroupByKey::Fn(Entries, Plan, Policy);
		}

		if Pool.is_none() {
			return super::super::GroupByKey::Fn(Entries, Plan, Policy);
		}

		return crate::Execution::Rayon::Install(Pool, || {
			GroupByKey_Parallel(Entries, Plan, Policy)
		});
	}

	#[cfg(target_family = "wasm")]
	{
		let _ = Pool;

		super::super::GroupByKey::Fn(Entries, Plan, Policy)
	}
}

#[cfg(not(target_family = "wasm"))]
fn GroupByKey_Parallel<R, V, C>(
	Entries:Vec<Entry<R::SourceKey, V>>,

	Plan:&R,

	Policy:CollisionPolicy<C>,
) -> Result<
	BBTreeMap<R::DestinationKey, V>,

	RemapError<R::SourceKey, R::DestinationKey>,

>
where
	R: RemapDescriptor + Sync,

	R::DestinationKey: Ord + Send,

	R::SourceKey: Ord + Send,

	V: Send,

	C: Combine<Value = V> + Send + Sync, {

	let Results:Vec<
		Result<
			(R::DestinationKey, R::SourceKey, V),

			RemapError<R::SourceKey, R::DestinationKey>,

		>,

	> = Entries
		.into_par_iter()
		.map(|Entry| {
			let Destination =
				Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

			Ok((Destination, Entry.Key, Entry.Value))
		})
		.collect();

	let mut Pairs = Vec::with_capacity(Results.len());

	for Item in Results {
		Pairs.push(Item?);
	}

	Pairs.par_sort_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
	});

	let mut Groups:Vec<Grouped<R::SourceKey, R::DestinationKey, V>> =
		Vec::new();

	for (Destination, Source, Value) in Pairs {
		if let Some(Group) = Groups.last_mut() {
			if Group.Destination == Destination {
				Group.Items.push((Source, Value));

				continue;
			}
		}

		Groups.push(Grouped::New(Destination, vec![(Source, Value)]));
	}

	match Policy {
		CollisionPolicy::Reject => {
			let mut Out:BBTreeMap<R::DestinationKey, V> = BBTreeMap::new();

			for Group in Groups {
				let Grouped { Destination, Items } = Group;

				if Items.len() > 1 {
					let First = Items[0].0.clone();

					let Second = Items[1].0.clone();

					return Err(RemapError::Collision(Collision::New(
						Destination,

						First,

						Second,
					)));
				}

				if let Some((_, Value)) = Items.into_iter().next() {
					if Out.insert(Destination, Value).is_some() {
						return Err(RemapError::InvalidPlan(
							"duplicate destination group",
						));
					}
				}
			}

			Ok(Out)
		},

		CollisionPolicy::Reduce { Combine, Order } => {
			let Partials:Vec<
				Result<
					BBTreeMap<R::DestinationKey, V>,

					RemapError<R::SourceKey, R::DestinationKey>,

				>,

			> = Groups
				.into_par_iter()
				.map(|Group| {
					super::super::FoldGrouped::Fn(vec![Group], &Combine, Order)
				})
				.collect();

			let mut Out:BBTreeMap<R::DestinationKey, V> = BBTreeMap::new();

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
		},

		CollisionPolicy::LastWinsSequential => {
			unreachable!(
				"LastWinsSequential is handled before parallel grouping"
			)
		},
	}
}

#[cfg(not(target_family = "wasm"))]
use bbtree::unsync::BBTreeMap;

use rayon::prelude::*;

use super::super::{
	Collision::Collision,
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	Entry::Entry,
	Grouped::Grouped,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
};
