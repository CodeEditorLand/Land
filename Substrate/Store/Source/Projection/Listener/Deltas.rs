//! # LibraryStore::Projection::Listener::Deltas: the row deltas committed after `After`: for every commit and listener whose table changed, the keys the transaction added and removed (`Fanout::Changes_Of`)

/// The row deltas committed after `After`: for every commit and every
/// listener whose table changed, the keys the transaction added and removed
/// (`Fanout::Changes_Of`). A listener's own `Where` predicate is not applied
/// (keys carry no row values); `Rows` evaluates the query.
pub fn Fn(
	Store: &std::path::Path,

	After: u64,
) -> Result<Vec<Delta::ListenerDelta>, String> {
	let Listeners = Read(Store)?;

	let mut Out: Vec<Delta::ListenerDelta> = Vec::new();

	for Row in crate::Flow::Commitlog::Read(Store)? {
		if Row.Seq <= After {
			continue;
		}

		let Changes = crate::Flow::Fanout::Changes_Of::Fn(&Row.Writes);

		for Each in &Listeners {
			let mut Inserts: Vec<String> = Vec::new();

			let mut Deletes: Vec<String> = Vec::new();

			for Change in &Changes {
				if Change.Table != Each.Table {
					continue;
				}

				Inserts.extend(Change.Added.iter().cloned());

				Deletes.extend(Change.Removed.iter().cloned());
			}

			if Inserts.is_empty() && Deletes.is_empty() {
				continue;
			}

			Inserts.sort();

			Deletes.sort();

			Out.push(Delta::ListenerDelta {
				Deletes,
				Inserts,
				Listener: Each.ID.clone(),
				Seq: Row.Seq,
			});
		}
	}

	Out.sort_by(|A, B| {
		(A.Seq, A.Listener.as_str()).cmp(&(B.Seq, B.Listener.as_str()))
	});

	Ok(Out)
}

use super::*;
