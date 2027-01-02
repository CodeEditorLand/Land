//! # LibraryStore::Shard::Member: the number of knowledge members in one shard: family descriptors for a domain shard, derived kinds for the `Derived` shard

/// The number of knowledge members in one shard: family descriptors for a
/// domain shard, derived kinds for the `Derived` shard.
pub fn Count(Shard: super::Enum::StoreShardEnum) -> usize {
	if Shard == super::Enum::StoreShardEnum::Derived {
		crate::Derived::Kind::All().len()
	} else {
		super::Family::Fn(Shard).len()
	}
}
