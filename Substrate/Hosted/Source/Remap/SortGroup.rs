//! # Hosted::Remap::SortGroup: deterministic destination grouping
//!
//! ## Contract
//!
//! - Entries project to `(destination, source, value)` and sort by
//!   `(destination, source)`.
//! - Adjacent equal destinations form one `Grouped`; items inside a group
//!   remain sorted by source key.
//! - No destination is dropped and no collision is reduced; `GroupByKey`
//!   applies the policy.
//!
//! ## Limits
//!
//! - O(n log n) time and O(n) group storage; values are moved, not cloned.

/// Sorts entries into deterministic destination groups.
pub fn Fn<R, V>(
	Entries:Vec<Entry<R::SourceKey, V>>,

	Plan:&R,
) -> Result<
	Vec<Grouped<R::SourceKey, R::DestinationKey, V>>,

	RemapError<R::SourceKey, R::DestinationKey>,

>
where
	R: RemapDescriptor,

	R::DestinationKey: Ord,

	R::SourceKey: Ord, {

	let mut Pairs:Vec<(R::DestinationKey, R::SourceKey, V)> =
		Vec::with_capacity(Entries.len());

	for Entry in Entries {
		let Destination =
			Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

		Pairs.push((Destination, Entry.Key, Entry.Value));
	}

	Pairs.sort_by(|Left, Right| {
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

	Ok(Groups)
}

use super::{
	Entry::Entry,
	Grouped::Grouped,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
};
