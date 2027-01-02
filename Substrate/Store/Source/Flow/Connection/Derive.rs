//! # LibraryStore::Flow::Connection::Derive: fold the reducer graph into `Connection` rows: every reducer whose `Reads` include a table another writes gets an `After` edge unless one exists

/// Fold the Reducer graph into Connection rows: for every reducer `A` and
/// reducer `B` whose `Reads` include a table `A` writes, add `A->B`
/// (`After`, order 0) unless an edge with the same `From`/`To` exists. Only
/// forward edges in the cascade order (then the declaration order) are
/// emitted, so the derived graph is acyclic. Existing rows win; the result is
/// sorted by `ID`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Stored = crate::Flow::Reducer::Read(Store)?;

	let Reducers = if Stored.is_empty() {
		crate::Flow::Reducer::Defaults()
	} else {
		Stored
	};

	let Defaults = crate::Flow::Reducer::Defaults();

	let Cascade = S!(crate::Flow::Cascade::Run::Order::Fn(Store) |> Default);

	let Rank = |ID: &str| -> usize {
		S!(Take_Some_Or(Cascade.iter().position(|Each| Each == ID), At, {
			Cascade.len()
				+ Defaults
					.iter()
					.position(|Each| Each.ID == ID)
					.unwrap_or(usize::MAX / 2)
		}))
	};

	let mut Out: Vec<Type> = Read(Store)?;

	for A in &Reducers {
		for B in &Reducers {
			if A.ID == B.ID {
				continue;
			}

			if Rank(&A.ID) >= Rank(&B.ID) {
				continue;
			}

			if !A.Writes.iter().any(|Write| B.Reads.contains(Write)) {
				continue;
			}

			if Out.iter().any(|Each| Each.From == A.ID && Each.To == B.ID) {
				continue;
			}

			Out.push(Type {
				From: A.ID.clone(),
				ID: format!("{}->{}", A.ID, B.ID),
				Kind: String::from("Order"),
				Order: 0,
				To: B.ID.clone(),
			});
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
