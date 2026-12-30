//! # LibraryStore::Shard::Member

/// The number of knowledge members in one shard: family descriptors for a
/// domain shard, derived kinds for the `Derived` shard.
pub fn Count(Shard:super::Enum::Enum) -> usize {
	if Shard == super::Enum::Enum::Derived {
		crate::Derived::Kind::All().len()
	} else {
		super::Family::Fn(Shard).len()
	}
}
