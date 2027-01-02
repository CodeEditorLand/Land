//! # Hosted::Certificate::Current_Section_Root: Merkle section identity over current row states
//!
//! ## Contract
//!
//! - `With_Resolver(Root, Rows, Resolver) -> String`: one canonical state row
//!   per recorded row through `Row_State::{Resolve_Current, State_Row}` with
//!   `Error_Digest::Bytes`, folded through `Hosted::Digest::Certificate_Rows`
//!   (the retained `Hosted::Digest::Certificate_Rows` fold), in parallel on the bounded
//!   derivation worker pool with results reassembled in row order.
//! - `Fn(Root, Rows, Resolve: &F) -> String`: closure-view adapter over
//!   `With_Resolver`; the existing closure-taking API is unchanged.
//! - `MUST` keep the exact fold (`land.stage-rows/1\0` sorted state rows) and
//!   state-row encoding: an unchanged section keeps its exact root; any changed
//!   byte, path, kind, policy or read state changes it. This is an additional
//!   verification identity and is never written into a certificate.
//!
//! ## Limits
//!
//! - Pure read-only state fold; row classification stays with `Row_State` and
//!   the caller's `Resolver` owns custom rows.

use std::path::Path;

use super::{DigestRow, Resolver::{Fn_Resolver, Resolver}, Row_State};

/// Merkle section root over the current state of one recorded row section under
/// one resolver.
pub fn With_Resolver(
	Root: &Path,

	Rows: &[DigestRow],

	Resolver: &dyn Resolver,
) -> String {
	let States: Vec<DigestRow> = crate::Execution::Parallel::Parallel_Map(
		Rows,
		crate::Execution::Worker::Derivation_Workers(),
		|_, Row| {
			let Current = Row_State::Resolve_Current(Row, Root, Resolver);

			Row_State::State_Row(Row, &Current, Row_State::Error_Digest::Bytes)
		},
	);

	crate::Digest::Certificate_Rows::Fn(&States)
}

/// Closure-view adapter: `With_Resolver` over one closure resolver.
pub fn Fn<F>(Root: &Path, Rows: &[DigestRow], Resolve: &F) -> String
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let Adapter = Fn_Resolver(Resolve);

	With_Resolver(Root, Rows, &Adapter)
}
