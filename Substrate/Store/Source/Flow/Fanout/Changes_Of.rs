//! # LibraryStore::Flow::Fanout::Changes_Of: parse commitlog write-set entries (`Name:Count\u{1}added\u{1}removed`) into per-table row changes

/// Parse commitlog write-set entries (`Name:Count\u{1}added\u{1}removed`) into
/// per-table row changes. An entry with only `Name:Count` (older rows) has no
/// keys: it yields a change with empty lists.
pub fn Fn(Writes: &[String]) -> Vec<Change::FanoutChangeRow> {
	let mut Out: Vec<Change::FanoutChangeRow> = Vec::new();

	for Entry in Writes {
		let Table = Entry.split(':').next().unwrap_or("").to_string();

		if Table.is_empty() {
			continue;
		}

		let mut Parts = Entry.split('\u{1}');

		let _ = Parts.next();

		Out.push(Change::FanoutChangeRow {
			Added: {
				let Eliminated: Vec<String> = S!(Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})

			|> Default);

				Eliminated
			},
			Removed: {
				let Eliminated: Vec<String> = S!(Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})

			|> Default);

				Eliminated
			},
			Table,
		});
	}

	Out
}

use super::*;
