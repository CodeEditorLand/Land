//! # LibraryStore::Flow::Schedule::Run_Due: run every schedule due at `Now`: procedure targets run outside any transaction and reducer targets run through `Reducer::Run` inside one transaction

/// Run every schedule due at `Now`: `Procedure` targets run outside any
/// transaction (`Procedure::Dispatch`, each opening its own), `Reducer`
/// targets run through `Reducer::Run` inside one transaction. Removes the
/// `Once` rows that ran and advances the `Every` rows to `Now + seconds`.
/// Returns `(ID, output)` per ran schedule.
pub fn Fn(
	Store: &std::path::Path,

	Now: &str,
) -> Result<Vec<(String, String)>, String> {
	let Due_Row = Due::Fn(Store, Now)?;

	if Due_Row.is_empty() {
		return Ok(Vec::new());
	}

	let mut Ran: Vec<(String, String)> = Vec::new();

	for Each in Due_Row.iter().filter(|Each| Each.Kind == "Procedure") {
		let Outcome =
			crate::Workflow::Procedure::Dispatch::Fn(Store, &Each.Target)?;

		Ran.push((Each.ID.clone(), Outcome));
	}

	crate::Foundation::Family::Txn::Fn(Store, || {
		for Each in Due_Row.iter().filter(|Each| Each.Kind == "Reducer") {
			let Outcome = crate::Flow::Reducer::Run(Store, &Each.Target)?;

			Ran.push((Each.ID.clone(), Outcome));
		}

		let Ran_Once: Vec<String> = Due_Row
			.iter()
			.filter(|Each| Each.Repeat == "Once")
			.map(|Each| Each.ID.clone())
			.collect();

		let mut Row: Vec<Type> = Read(Store)?
			.into_iter()
			.filter(|Each| !Ran_Once.contains(&Each.ID))
			.collect();

		for Each in Row.iter_mut() {
			if Each.Repeat != "Every" {
				continue;
			}

			let Seconds = S!(Let_Some(
				Reactive::Schedule::Interval::Fn(&Each.At),
				Seconds,
				{
					continue;
				}
			));

			if let Some(Next) = Reactive::Schedule::Due::After::Fn(Now, Seconds)
			{
				Each.At = format!("Every:{Seconds}@{Next}");
			}
		}

		Write(Store, &Row)?;

		Ok(())
	})?;

	Ok(Ran)
}

use super::*;
