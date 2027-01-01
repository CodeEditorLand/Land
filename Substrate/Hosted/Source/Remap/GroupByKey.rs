//! # Hosted::Remap::GroupByKey: apply a collision policy to grouped entries
//!
//! ## Contract
//!
//! - `Reject` returns the deterministic minimum collision from the sorted
//!   groups; it never overwrites.
//! - `Reduce` folds each group with its `Combine` and `FoldOrder`.
//! - `LastWinsSequential` iterates the input in order and overwrites; it is the
//!   explicit sequential compatibility policy.
//! - A projection failure is returned as `RemapError::Project` before any
//!   output is built.
//!
//! ## Limits
//!
//! - `Reject` and `LastWinsSequential` still require a `C: Combine` type
//!   parameter; their reducer value is never invoked.

/// Applies the selected collision policy and returns one value per destination.
pub fn Fn<R, V, C>(
	Entries:Vec<Entry<R::SourceKey, V>>,

	Plan:&R,

	Policy:CollisionPolicy<C>,
) -> Result<
	BBTreeMap<R::DestinationKey, V>,

	RemapError<R::SourceKey, R::DestinationKey>,

>
where
	R: RemapDescriptor,

	R::DestinationKey: Ord,

	R::SourceKey: Ord,

	C: Combine<Value = V>, {

	if matches!(&Policy, CollisionPolicy::LastWinsSequential) {
		let mut Out:BBTreeMap<R::DestinationKey, V> = BBTreeMap::new();

		for Entry in Entries {
			let Destination =
				Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

			Out.insert(Destination, Entry.Value);
		}

		return Ok(Out);
	}

	let Groups = super::SortGroup::Fn(Entries, Plan)?;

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
			super::FoldGrouped::Fn(Groups, &Combine, Order)
		},

		CollisionPolicy::LastWinsSequential => {
			unreachable!("LastWinsSequential is handled before grouping")
		},
	}
}

use bbtree::unsync::BBTreeMap;

use super::{
	Collision::Collision,
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	Entry::Entry,
	Grouped::Grouped,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
};
