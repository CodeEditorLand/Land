//! # LibraryStore::Foundation::Spec::All

use super::*;

/// The store's requirements, each gated by a real test or check.
pub const Const:&[Spec] = &[
	Spec {
		Expected:"Write then Read returns the rows",

		Gate:"cargo test -p Store",

		ID:"Service_Roundtrip",

		Predicate:"RoundTrip",

		Subject:"Substrate/Store::Service",
	},
