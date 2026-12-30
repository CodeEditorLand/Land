//! # LibraryStore::Shard::Family

/// The family descriptors that belong to one shard, read from the one family
/// registry (`Foundation::Family::All`) instead of a parallel list.
pub fn Fn(Shard:super::Enum::Enum) -> Vec<Tabular::Record::Descriptor::Struct> {
	crate::Foundation::Family::All::Fn()
		.into_iter()
		.filter(|Each| super::Of::Family(Each).ok() == Some(Shard))
		.collect()
}
