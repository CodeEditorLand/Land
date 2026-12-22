//! # Operational::Migration: the closed allow-list of safe schema changes
//!
//! ## Contract
//!
//! - `Safe_Changes` MUST list only adding tables/indexes/auto-inc, dropping
//!   auto-inc/unique, private-to-public, adding reducers and changing cache
//!   policy.
//! - `Safe` MUST allow only those names; any other change MUST be refused.
//!
//! ## Limits
//!
//! - Pure allow-list only; store reads and drift comparison stay in
//!   `Store::Migration`.
//! - No migration step is invented.

pub const Safe_Changes:&[&str] = &[
	"AddTable",

	"AddIndex",

	"AddAutoInc",

	"RemoveAutoInc",

	"PrivateToPublic",

	"AddReducer",

	"RemoveUnique",

	"ChangeCachePolicy",
];

pub fn Safe(Change:&str) -> bool {

	Safe_Changes.iter().any(|Each| *Each == Change)
}
