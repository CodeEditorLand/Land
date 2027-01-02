//! # LibraryStore::Flow::Connection::Follow: follow the outgoing `Compose` and `After` edges of `From`: each `To` runs through `Reducer::Run` in order inside one transaction, and a failure rolls the unit back

/// Follow the outgoing `Compose` and `After` edges of `From`: each `To` runs
/// through `Reducer::Run` in `Order` inside one transaction, so a failing edge
/// rolls the whole unit back. `Before` edges are returned by `Of_Kind` for a
/// dispatcher to run before `From`.
pub fn Fn(
	Store: &std::path::Path,

	From: &str,
) -> Result<Vec<(String, String)>, String> {
	let Outgoing: Vec<Type> = Edges::Fn(Store, From)?
		.into_iter()
		.filter(|Each| Each.Kind == "Compose" || Each.Kind == "After")
		.collect();

	if Outgoing.is_empty() {
		return Ok(Vec::new());
	}

	crate::Foundation::Family::Txn::Fn(Store, || {
		let mut Ran: Vec<(String, String)> = Vec::new();

		for Each in &Outgoing {
			let Outcome = crate::Flow::Reducer::Run(Store, &Each.To)?;

			Ran.push((Each.ID.clone(), Outcome));
		}

		Ok(Ran)
	})
}

use super::*;
