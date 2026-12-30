//! # LibraryStore::Cache::FactScan::Shard::All: every source-group shard in fixed order
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Enum>`: every shard in the fixed order `Base`, `Editor`,
//!   `Platform`, `Workbench`, `Extensions`, `Server`, `Code`, `Other`.
//!
//! ## Limits
//!
//! - The order is part of the deterministic `Keys()` merge and per-shard
//!   iteration; do not reorder without updating the shard layout contract.

/// Every source-group shard in fixed order.
pub fn Fn() -> Vec<Enum> {
	vec![
		Enum::Base,

		Enum::Editor,

		Enum::Platform,

		Enum::Workbench,

		Enum::Extensions,

		Enum::Server,

		Enum::Code,

		Enum::Other,
	]
}

use super::Enum;