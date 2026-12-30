//! # LibraryStore::Runtime::Env::Read_Keys

/// Every key the source reads literally in the Land-owned namespaces.
pub fn Fn(Root:&std::path::Path) -> Vec<String> {

	let mut Out:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for At in Sources::Fn(Root) {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		Scan::Fn(&Text, &mut Out);
	}

	Out.into_iter().collect()
}

use super::*;
