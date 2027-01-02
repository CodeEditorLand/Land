//! # LibraryStore::Shard::All: every declared knowledge shard in canonical order

/// Every declared knowledge shard in canonical order.
pub fn Fn() -> Vec<super::Enum::StoreShardEnum> {
	vec![
		super::Enum::StoreShardEnum::Foundation,
		super::Enum::StoreShardEnum::Contract,
		super::Enum::StoreShardEnum::Interface,
		super::Enum::StoreShardEnum::Inventory,
		super::Enum::StoreShardEnum::Lifecycle,
		super::Enum::StoreShardEnum::Projection,
		super::Enum::StoreShardEnum::Workflow,
		super::Enum::StoreShardEnum::Runtime,
		super::Enum::StoreShardEnum::Flow,
		super::Enum::StoreShardEnum::Build,
		super::Enum::StoreShardEnum::Knowledge,
		super::Enum::StoreShardEnum::Upstream,
		super::Enum::StoreShardEnum::Derived,
	]
}
