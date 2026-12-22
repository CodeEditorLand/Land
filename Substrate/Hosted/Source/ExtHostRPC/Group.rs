//! # Hosted::ExtHostRPC::Group: surfaces grouped by shape
//!
//! ## Contract
//!
//! - `Fn(<Surfaces>) -> BBTreeMap<String, Vec<String>>`: groups `ExtHostRPC`
//!   surfaces by shape through `Split::Fn`, retaining shape-only surfaces as
//!   empty method lists and sorting/deduplicating method names per shape.
//! - Refuses a malformed, non-RPC or extra-segment surface by skipping it
//!   (mechanism: `Split::Fn` `None`/`continue`).
//!
//! ## Limits
//!
//! - Returns only shape -> methods; callers keep the full surface names
//!   themselves when they need `ExtHostRPC/<Shape>/$<method>`.
//! - Shapes are ordered by the map, methods by the set.

use bbtree::unsync::{
	BBTreeMap,
	BBTreeSet,
};

/// Groups `ExtHostRPC` surfaces by shape with sorted, deduplicated methods.
pub fn Fn<'a, I>(Surfaces:I) -> BBTreeMap<String, Vec<String>>
where
	I: IntoIterator<Item = &'a str>, {
	let mut Out:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Surface in Surfaces {
		let Some((Shape, Method)) = super::Split::Fn(Surface) else {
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
