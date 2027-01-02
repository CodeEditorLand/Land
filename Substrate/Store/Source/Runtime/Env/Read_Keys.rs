//! # LibraryStore::Runtime::Env::Read_Keys: every key the source reads literally in the Land-owned namespaces

/// Every key the source reads literally in the Land-owned namespaces.
pub fn Fn(Root: &std::path::Path) -> Vec<String> {
	let mut Out: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for At in Sources::Fn(Root) {
		let mut Local: bbtree::unsync::BBTreeSet<String> =
			bbtree::unsync::BBTreeSet::new();

		if Scan::Read(&At, &mut Local).is_err() {
			continue;
		}

		for Each in Local {
			Out.insert(Each);
		}
	}

	Out.into_iter().collect()
}

use super::*;
