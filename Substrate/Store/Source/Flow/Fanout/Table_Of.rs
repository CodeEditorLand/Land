//! # LibraryStore::Flow::Fanout::Table_Of: the table names of a commitlog write set (`Family:Count` entries)

/// The table names of a commitlog write set (`Family:Count` entries).
pub fn Fn(Writes: &[String]) -> Vec<String> {
	let mut Out: Vec<String> = Writes
		.iter()
		.filter_map(|Each| Each.split(':').next().map(|Name| Name.to_string()))
		.filter(|Each| !Each.is_empty())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}

use super::*;
