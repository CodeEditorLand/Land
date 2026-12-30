//! # Hosted::Remap::VerifyInjectivity: deterministic runtime injectivity scan
//!
//! ## Contract
//!
//! - Every entry projects to `(destination, source)`; pairs sort by
//!   `(destination, source)` and adjacent equal destinations are collisions.
//! - The returned collision is the minimum by destination, then first source,
//!   then second source; parallel or hash iteration order is never consulted.
//! - A projection failure is returned as `RemapError::Project` before any
//!   collision is reported.
//!
//! ## Limits
//!
//! - O(n log n) time and O(n) pair storage; it does not allocate output.

/// Verifies that no two entries share a destination key.
pub fn Fn<R, V>(
	Plan:&R,

	Entries:&[Entry<R::SourceKey, V>],
) -> Result<(), RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor,

	R::DestinationKey: Ord,

	R::SourceKey: Ord, {

	let mut Pairs:Vec<(R::DestinationKey, R::SourceKey)> =
		Vec::with_capacity(Entries.len());

	for Entry in Entries {
		let Destination =
			Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

		Pairs.push((Destination, Entry.Key.clone()));
	}

	Pairs.sort_unstable_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
	});

	for Pair in Pairs.windows(2) {
		if Pair[0].0 == Pair[1].0 {
			return Err(RemapError::Collision(Collision::New(
				Pair[0].0.clone(),

				Pair[0].1.clone(),

				Pair[1].1.clone(),
			)));
		}
	}

	Ok(())
}

use super::{
	Collision::Collision,
	Entry::Entry,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
};
