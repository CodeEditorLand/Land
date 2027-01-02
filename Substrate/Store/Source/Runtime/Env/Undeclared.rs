//! # LibraryStore::Runtime::Env::Undeclared: keys the source reads in a Land-owned namespace that the store's `Env` table does not declare

/// Keys the source reads in a Land-owned namespace that the store's `Env`
/// table does not declare.
pub fn Fn(Store: &std::path::Path, Root: &std::path::Path) -> Vec<String> {
	let Declared: bbtree::unsync::BBTreeSet<String> =
		S!(crate::Runtime::Env::Read(Store)
		|> Default)
		.into_iter()
		.map(|Each| Each.Key)
		.collect();

	Read_Keys::Fn(Root)
		.into_iter()
		.filter(|Each| !Declared.contains(Each))
		.collect()
}

use super::*;
