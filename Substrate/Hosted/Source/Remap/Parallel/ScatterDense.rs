//! # Hosted::Remap::Parallel::ScatterDense: safe parallel dense scatter
//!
//! ## Contract
//!
//! - `Verified` and `Scanned` compute destination indices, return the first
//!   projection or destination-bounds error in source order, reserve each
//!   destination slot with a `Vec<AtomicUsize>` winner index, and gather only
//!   after the parallel region joins.
//! - The CAS uses `Relaxed` success and failure because it publishes only a
//!   unique source index, never a payload; the join establishes happens-before
//!   for the gather. A collision flag is defense in depth.
//! - Holes in the dense destination are `None`.
//! - Dense winner/output reservations are fallible: an oversized layout returns
//!   `InvalidPlan("dense destination allocation failed")` instead of panicking.
//! - `None` or wasm runs the same algorithm sequentially; `Some(Pool)` uses
//!   `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - The safe gather clones values from the borrowed entries; moving values
//!   without cloning is not provided in this slice.

/// Scatters entries through a structurally verified dense descriptor.
pub fn Verified<R, V>(
	Entries: &[Entry<R::SourceKey, V>],

	Plan: &VerifiedToken<R>,

	Layout: &Layout,

	Pool: super::Pool<'_>,
) -> Result<Vec<Option<V>>, RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor + StructuralInjectivity + Sync,
	R::DestinationKey: DenseKey,
	V: Clone + Send + Sync, {
	Scatter(Entries, Plan.Plan(), Layout, Pool)
}

/// Scatters entries through a runtime-scanned dense descriptor.
pub fn Scanned<'a, R, V>(
	Scan: &ScannedToken<'a, R, V>,

	Layout: &Layout,

	Pool: super::Pool<'_>,
) -> Result<Vec<Option<V>>, RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor + Sync,
	R::DestinationKey: DenseKey,
	V: Clone + Send + Sync, {
	Scatter(Scan.Entries(), Scan.Plan(), Layout, Pool)
}

fn Scatter<'a, R, V>(
	Entries: &'a [Entry<R::SourceKey, V>],

	Plan: &R,

	Layout: &Layout,

	Pool: super::Pool<'_>,
) -> Result<Vec<Option<V>>, RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor + Sync,
	R::DestinationKey: DenseKey,
	V: Clone + Send + Sync, {
	#[cfg(not(target_family = "wasm"))]
	{
		if Pool.is_none() {
			return Scatter_Sequential(Entries, Plan, Layout);
		}

		return crate::Execution::Rayon::Install(Pool, || {
			Scatter_Parallel(Entries, Plan, Layout)
		});
	}

	#[cfg(target_family = "wasm")]
	{
		let _ = Pool;

		Scatter_Sequential(Entries, Plan, Layout)
	}
}

fn Scatter_Sequential<R, V>(
	Entries: &[Entry<R::SourceKey, V>],

	Plan: &R,

	Layout: &Layout,
) -> Result<Vec<Option<V>>, RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor,
	R::DestinationKey: DenseKey,
	V: Clone, {
	let Length = Layout.Length();

	let mut Slots: Vec<usize> = Vec::with_capacity(Entries.len());

	for Entry in Entries {
		let Destination =
			Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

		let Slot = match Destination.Index(Length) {
			Ok(Slot) => Slot,

			Err(ProjectError::OutOfBounds) => {
				return Err(RemapError::DestinationOutOfBounds {
					Destination,
					Length,
				});
			},

			Err(Error) => return Err(RemapError::Project(Error)),
		};

		Slots.push(Slot);
	}

	let mut Winners: Vec<usize> = Vec::new();

	Winners.try_reserve_exact(Length).map_err(|_| {
		RemapError::InvalidPlan("dense destination allocation failed")
	})?;

	Winners.resize(Length, usize::MAX);

	for (Index, Slot) in Slots.iter().enumerate() {
		if Winners[*Slot] != usize::MAX {
			return Err(RemapError::InvalidPlan("dense scatter collision"));
		}

		Winners[*Slot] = Index;
	}

	let mut Out: Vec<Option<V>> = Vec::new();

	Out.try_reserve_exact(Length).map_err(|_| {
		RemapError::InvalidPlan("dense destination allocation failed")
	})?;

	for Winner in Winners {
		if Winner == usize::MAX {
			Out.push(None);
		} else {
			Out.push(Some(Entries[Winner].Value.clone()));
		}
	}

	Ok(Out)
}

#[cfg(not(target_family = "wasm"))]
fn Scatter_Parallel<R, V>(
	Entries: &[Entry<R::SourceKey, V>],

	Plan: &R,

	Layout: &Layout,
) -> Result<Vec<Option<V>>, RemapError<R::SourceKey, R::DestinationKey>>
where
	R: RemapDescriptor + Sync,
	R::DestinationKey: DenseKey,
	V: Clone + Send + Sync, {
	let Length = Layout.Length();

	let Results: Vec<
		Result<usize, RemapError<R::SourceKey, R::DestinationKey>>,
	> = Entries
		.par_iter()
		.map(|Entry| {
			let Destination =
				Plan.Project(&Entry.Key).map_err(RemapError::Project)?;

			match Destination.Index(Length) {
				Ok(Slot) => Ok(Slot),

				Err(ProjectError::OutOfBounds) => {
					Err(RemapError::DestinationOutOfBounds {
						Destination,
						Length,
					})
				},

				Err(Error) => Err(RemapError::Project(Error)),
			}
		})
		.collect();

	let mut Slots: Vec<usize> = Vec::with_capacity(Results.len());

	for Item in Results {
		Slots.push(Item?);
	}

	let mut Winners: Vec<AtomicUsize> = Vec::new();

	Winners.try_reserve_exact(Length).map_err(|_| {
		RemapError::InvalidPlan("dense destination allocation failed")
	})?;

	for _ in 0..Length {
		Winners.push(AtomicUsize::new(usize::MAX));
	}

	let Collision = AtomicBool::new(false);

	Slots.par_iter().enumerate().for_each(|(Index, Slot)| {
		if Winners[*Slot]
			.compare_exchange(
				usize::MAX,
				Index,
				Ordering::Relaxed,
				Ordering::Relaxed,
			)
			.is_err()
		{
			Collision.store(true, Ordering::Relaxed);
		}
	});

	if Collision.load(Ordering::Relaxed) {
		return Err(RemapError::InvalidPlan("dense scatter collision"));
	}

	let mut Out: Vec<Option<V>> = Vec::new();

	Out.try_reserve_exact(Length).map_err(|_| {
		RemapError::InvalidPlan("dense destination allocation failed")
	})?;

	Out.resize(Length, None);

	Out.par_iter_mut().zip(Winners.par_iter()).for_each(|(Slot, Winner)| {
		let Index = Winner.load(Ordering::Relaxed);

		if Index != usize::MAX {
			*Slot = Some(Entries[Index].Value.clone());
		}
	});

	Ok(Out)
}

#[cfg(not(target_family = "wasm"))]
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[cfg(not(target_family = "wasm"))]
use rayon::prelude::*;

use super::{
	super::{
		Entry::Entry,
		Layout::Layout,
		ProjectError::ProjectError,
		RemapDescriptor::RemapDescriptor,
		RemapError::RemapError,
		Scanned::Scanned as ScannedToken,
		StructuralInjectivity::StructuralInjectivity,
		Verified::Verified as VerifiedToken,
	},
	DenseKey::DenseKey,
};
