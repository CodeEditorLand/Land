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
pub enum StoreShardEnum {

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

impl StoreShardEnum {

	/// The canonical shard name.
	pub fn Name(&self) -> &'static str {
		match self {
			StoreShardEnum::Foundation => "Foundation",

			StoreShardEnum::Contract => "Contract",

			StoreShardEnum::Interface => "Interface",

			StoreShardEnum::Inventory => "Inventory",

			StoreShardEnum::Lifecycle => "Lifecycle",

			StoreShardEnum::Projection => "Projection",

			StoreShardEnum::Workflow => "Workflow",

			StoreShardEnum::Runtime => "Runtime",

			StoreShardEnum::Flow => "Flow",

			StoreShardEnum::Build => "Build",

			StoreShardEnum::Knowledge => "Knowledge",

			StoreShardEnum::Upstream => "Upstream",

			StoreShardEnum::Derived => "Derived",
		}
	}
}
