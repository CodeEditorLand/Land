//! # LibraryStore::Shard::Enum: the closed set of knowledge shards
//!
//! ## Contract
//!
//! - One variant per Store knowledge domain; `Name` returns the canonical shard
//!   name carried by family descriptors and shard manifests.
//!
//! ## Limits
//!
//! - Declaration only; membership comes from `Family::All` descriptors.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
	Foundation,

	Contract,

	Interface,

	Inventory,

	Lifecycle,

	Projection,

	Workflow,

	Runtime,

	Flow,

	Build,

	Knowledge,

	Upstream,

	Derived,
}

impl Enum {
	/// The canonical shard name.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::Foundation => "Foundation",

			Enum::Contract => "Contract",

			Enum::Interface => "Interface",

			Enum::Inventory => "Inventory",

			Enum::Lifecycle => "Lifecycle",

			Enum::Projection => "Projection",

			Enum::Workflow => "Workflow",

			Enum::Runtime => "Runtime",

			Enum::Flow => "Flow",

			Enum::Build => "Build",

			Enum::Knowledge => "Knowledge",

			Enum::Upstream => "Upstream",

			Enum::Derived => "Derived",
		}
	}
}
