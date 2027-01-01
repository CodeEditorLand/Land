//! # Operational::Migration::Safe_Changes: the closed safe-change list
//!
//! ## Contract
//!
//! - `Const` MUST list only adding tables/indexes/auto-inc, dropping
//!   auto-inc/unique, private-to-public, adding reducers and changing cache
//!   policy.
//!
//! ## Limits
//!
//! - A closed allow-list; no migration step is invented.

pub const Const:&[&str] = &[
	"AddTable",

	"AddIndex",

	"AddAutoInc",

	"RemoveAutoInc",

	"PrivateToPublic",

	"AddReducer",

	"RemoveUnique",

	"ChangeCachePolicy",
];
