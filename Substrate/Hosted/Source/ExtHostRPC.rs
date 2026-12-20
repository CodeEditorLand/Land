//! # Hosted::ExtHostRPC: ExtHostRPC surface split and grouping
//!
//! ## Contract
//!
//! - `Split(<Surface>) -> Option<(String, Option<String>)>`: splits an
//!   `ExtHostRPC/<Shape>` surface into `(Shape, None)` or an
//!   `ExtHostRPC/<Shape>/$<method>` surface into `(Shape, Some("$<method>"))`.
//! - `Group(<Surfaces>) -> BBTreeMap<String, Vec<String>>`: groups `ExtHostRPC`
//!   surfaces by shape, retaining shape-only surfaces as empty method lists and
//!   sorting/deduplicating method names per shape.
//! - Refuses malformed, non-RPC or extra-segment surfaces with `None`/skipped
//!   entries (mechanism: `Option` and iterator filtering).
//!
//! ## Limits
//!
//! - Only recognizes the exact `ExtHostRPC/` prefix and one optional
//!   `/$<method>` segment; it does not validate shape or method identifiers
//!   beyond that shape.
//! - `Group` returns only shape -> methods; callers keep the full surface names
//!   themselves when they need `ExtHostRPC/<Shape>/$<method>`.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// Splits an `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
pub fn Split(Surface:&str) -> Option<(String, Option<String>)> {

	let Rest = Surface.strip_prefix("ExtHostRPC/")?;

	let (Shape, Method) = match Rest.split_once('/') {
		Some((Shape, Method)) => {
			if !Method.starts_with('$')

				|| Method.len() < 2
				|| Method.contains('/')

			{
				return None;
			}

			(Shape, Some(Method.to_string()))
		},

		None => (Rest, None),
	};

	if Shape.is_empty() || Shape.contains('/') {
		return None;
	}

	Some((Shape.to_string(), Method))
}

/// Groups `ExtHostRPC` surfaces by shape with sorted, deduplicated methods.
pub fn Group<'a, I>(Surfaces:I) -> BBTreeMap<String, Vec<String>>
where
	I: IntoIterator<Item = &'a str>, {

	let mut Out:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Surface in Surfaces {
		let Some((Shape, Method)) = Split(Surface) else {
			continue;
		};

		let Entry = Out.entry(Shape).or_default();

		if let Some(Method) = Method {
			Entry.insert(Method);
		}
	}

	Out.into_iter()
		.map(|(Shape, Methods)| {
			(Shape, Methods.into_iter().collect::<Vec<_>>())
		})
		.collect()
}
