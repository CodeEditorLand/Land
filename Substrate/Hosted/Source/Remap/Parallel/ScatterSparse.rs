//! # Hosted::Remap::Parallel::ScatterSparse: safe parallel sparse scatter
//!
//! ## Contract
//!
//! - `Verified` delegates to parallel `GroupByKey` with
//!   `CollisionPolicy::Reject`; the `Verified` token proves distinct sources
//!   cannot collide, and any collision is still an explicit error rather than
//!   an overwrite.
//! - The result is a `BBTreeMap` keyed by destination.
//! - `None` or wasm uses the sequential core `GroupByKey`; `Some(Pool)` uses
//!   `Hosted::Execution::Rayon::Install`.
//!
//! ## Limits
//!
//! - The helper's `Combine` type parameter is never invoked under `Reject`.

/// Scatters verified injective entries into a sparse destination map.
pub fn Verified<R, V>(
	Entries:&[Entry<R::SourceKey, V>],

	Plan:&VerifiedToken<R>,

	Pool:super::Pool<'_>,
) -> Result<
	BBTreeMap<R::DestinationKey, V>,

	RemapError<R::SourceKey, R::DestinationKey>,

>
where
	R: RemapDescriptor + StructuralInjectivity + Sync,

	R::DestinationKey: Ord + Send,

	R::SourceKey: Ord + Send,

	V: Clone + Send + Sync, {

	super::GroupByKey::Fn(
		Entries.to_vec(),

		Plan.Plan(),

		CollisionPolicy::<NeverCombine<V>>::Reject,

		Pool,
	)
}

struct NeverCombine<V> {

	Marker:PhantomData<fn() -> V>,
}

impl<V> Combine for NeverCombine<V> {

	type Value = V;

	fn Combine(&self, _Left:V, _Right:V) -> V {
		unreachable!("Reject never combines")
	}
}

use std::marker::PhantomData;

use bbtree::unsync::BBTreeMap;

use super::super::{
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	Entry::Entry,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
	StructuralInjectivity::StructuralInjectivity,
	Verified::Verified as VerifiedToken,
};
