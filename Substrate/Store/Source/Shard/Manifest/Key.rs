//! # LibraryStore::Shard::Manifest::Key: the metadata key of one shard's manifest row

/// The metadata key of one shard's manifest row.
pub fn Fn(Shard: super::super::Enum::StoreShardEnum) -> String {
	format!("Metadata/shard/{}", Shard.Name())
}
