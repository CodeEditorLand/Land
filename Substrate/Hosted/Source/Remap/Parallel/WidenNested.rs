//! # Hosted::Remap::Parallel::WidenNested: parallel nested widening
//!
//! ## Contract
//!
//! - Each entry is widened by `Widen<D>` to `(inner, source)` and placed in a
//!   nested `BTreeMap<inner, BTreeMap<source, value>>`; the source key is the
//!   inner residue, so distinct sources cannot collide.
//! - `Some(Pool)` computes and sorts widened pairs in parallel; `None` or wasm
//!   runs the same sequential algorithm. A duplicate `(inner, source)` pair is
//!   `InvalidPlan`, never a silent overwrite.
//! - No new executor; `Some(Pool)` uses `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - The nested map is built sequentially from the sorted pairs; projection and
//!   sorting are the parallel phases.

/// Widens entries into a nested map, in parallel when a pool is supplied.
pub fn Fn<D, V>(
	Entries:Vec<Entry<D::SourceKey, V>>,
	Plan:&WidenToken<D>,
	Pool:super::Pool<'_>,
) -> Result<
	BTreeMap<D::DestinationKey, BTreeMap<D::SourceKey, V>>,
	RemapError<D::SourceKey, (D::DestinationKey, D::SourceKey)>,
>
where
	D: RemapDescriptor + Sync,
	D::DestinationKey: Ord + Send,
	D::SourceKey: Ord + Send,
	V: Send, {
	#[cfg(not(target_family = "wasm"))]
	{
		if Pool.is_none() {
			return Widen_Sequential(Entries, Plan);
		}

		return crate::Execution::Rayon::Install(Pool, || {
			Widen_Parallel(Entries, Plan)
		});
	}

	#[cfg(target_family = "wasm")]
	{
		let _ = Pool;

		Widen_Sequential(Entries, Plan)
	}
}

fn Widen_Sequential<D, V>(
	Entries:Vec<Entry<D::SourceKey, V>>,
	Plan:&WidenToken<D>,
) -> Result<
	BTreeMap<D::DestinationKey, BTreeMap<D::SourceKey, V>>,
	RemapError<D::SourceKey, (D::DestinationKey, D::SourceKey)>,
>
where
	D: RemapDescriptor,
	D::DestinationKey: Ord,
	D::SourceKey: Ord, {
	let mut Out:BTreeMap<D::DestinationKey, BTreeMap<D::SourceKey, V>> =
		BTreeMap::new();

	for Entry in Entries {
		let (Inner, Source) =
			Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

		let Nested = Out.entry(Inner).or_default();

		if Nested.insert(Source, Entry.Value).is_some() {
			return Err(RemapError::InvalidPlan("duplicate widened entry"));
		}
	}

	Ok(Out)
}

#[cfg(not(target_family = "wasm"))]
fn Widen_Parallel<D, V>(
	Entries:Vec<Entry<D::SourceKey, V>>,
	Plan:&WidenToken<D>,
) -> Result<
	BTreeMap<D::DestinationKey, BTreeMap<D::SourceKey, V>>,
	RemapError<D::SourceKey, (D::DestinationKey, D::SourceKey)>,
>
where
	D: RemapDescriptor + Sync,
	D::DestinationKey: Ord + Send,
	D::SourceKey: Ord + Send,
	V: Send, {
	let Results:Vec<
		Result<
			(D::DestinationKey, D::SourceKey, V),
			RemapError<D::SourceKey, (D::DestinationKey, D::SourceKey)>,
		>,
	> = Entries
		.into_par_iter()
		.map(|Entry| {
			let (Inner, Source) =
				Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

			Ok((Inner, Source, Entry.Value))
		})
		.collect();

	let mut Pairs = Vec::with_capacity(Results.len());

	for Item in Results {
		Pairs.push(Item?);
	}

	Pairs.par_sort_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
	});

	let mut Out:BTreeMap<D::DestinationKey, BTreeMap<D::SourceKey, V>> =
		BTreeMap::new();

	for (Inner, Source, Value) in Pairs {
		let Nested = Out.entry(Inner).or_default();

		if Nested.insert(Source, Value).is_some() {
			return Err(RemapError::InvalidPlan("duplicate widened entry"));
		}
	}

	Ok(Out)
}

use std::collections::BTreeMap;

#[cfg(not(target_family = "wasm"))]
use rayon::prelude::*;

use super::super::{
	Entry::Entry,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
	Widen::Widen as WidenToken,
};
