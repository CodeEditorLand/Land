//! # LibraryStore::Workflow::Workaround::Census: count unretired workaround rows per Element: the census the projection reports and the retirement gate expects to shrink, never grow

/// Count unretired workaround rows per Element: the census the projection
/// reports and the retirement gate expects to shrink, never grow.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<(String, usize)>, String> {
	let Row = Read(Store)?;

	let mut Map: bbtree::unsync::BBTreeMap<String, usize> =
		bbtree::unsync::BBTreeMap::new();

	for Each in Row {
		if Each.Status == "Retired" {
			continue;
		}

		*Map.entry(Each.Element).or_default() += 1;
	}

	Ok(Map.into_iter().collect())
}

use super::*;
