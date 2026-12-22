//! # LibraryStore::Schedule: reducers or procedures triggered at a time
//!
//! ## Contract
//!
//! - `Schedule` rows `{ ID, At, Target, Kind, Repeat }` MUST record one
//!   trigger; `At` is ISO-8601 or `Every:<seconds>` /
//!   `Every:<seconds>@<instant>`; `Kind` is `Reducer`/`Procedure`; `Repeat` is
//!   `Once`/`Every`.
//! - `Due(Store, Now)` MUST return due rows ordered by `At`; `Run_Due` MUST run
//!   each due target in one transaction, remove `Once` rows and advance `Every`
//!   rows to `Now + seconds`.
//! - A schedule without id, time or target, an unknown kind/repeat, or a
//!   `Procedure` target MUST be refused (the latter by `Run_Due` by name).
//!
//! ## Limits
//!
//! - A timed trigger is a fact visible to `Check`, `Keys`, projections and
//!   Console.
//! - Procedures are non-transactional and manual until a dispatcher exists.

Family! {

	Schedule,

	Schema: "Land.Knowledge.Schedule/dev",

	Table: Schedule,

	Title: "Schedules",

	Projection: "schedules",

	Key_Mode: Summary,

	Field {
		/// The trigger id.
		ID: String,

		/// The instant (`2026-12-18T02:00:00Z`) or `Every:<seconds>`.
		At: String,

		/// The `Reducer` id (or procedure name) to run.
		Target: String,

		/// `Reducer` | `Procedure`.
		Kind: String,

		/// `Once` | `Every`.
		Repeat: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.At.is_empty() || Each.Target.is_empty() {
			return Err(String::from(
				"a schedule needs an id, a time and a target",
			));
		}

		if Each.Kind != "Reducer" && Each.Kind != "Procedure" {
			return Err(format!(
				"a schedule kind is Reducer or Procedure (got `{}`)",

				Each.Kind
			));
		}

		if Each.Repeat != "Once" && Each.Repeat != "Every" {
			return Err(format!(
				"a schedule repeat is Once or Every (got `{}`)",

				Each.Repeat
			));
		}

		Ok(())
	},

	Message: "every schedule names its id, time, target, kind and repeat",
}

/// The schedules whose time has come at `Now`, ordered by `At` then `ID`.
pub fn Due(Store:&std::path::Path, Now:&str) -> Result<Vec<Type>, String> {

	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Reactive::Schedule::Is_Due(&Each.At, Now))
		.collect();

	crate::Family::Sort_By(&mut Out, |Each| (Each.At.clone(), Each.ID.clone()));

	Ok(Out)
}

/// Run every schedule due at `Now`: `Procedure` targets run outside any
/// transaction (`Procedure::Dispatch`, each opening its own), `Reducer`
/// targets run through `Reducer::Run` inside one transaction. Removes the
/// `Once` rows that ran and advances the `Every` rows to `Now + seconds`.
/// Returns `(ID, output)` per ran schedule.
pub fn Run_Due(
	Store:&std::path::Path,

	Now:&str,
) -> Result<Vec<(String, String)>, String> {

	let Due_Row = Due(Store, Now)?;

	if Due_Row.is_empty() {
		return Ok(Vec::new());
	}

	let mut Ran:Vec<(String, String)> = Vec::new();

	for Each in Due_Row.iter().filter(|Each| Each.Kind == "Procedure") {
		let Outcome = crate::Procedure::Dispatch(Store, &Each.Target)?;

		Ran.push((Each.ID.clone(), Outcome));
	}

	crate::Family::Txn(Store, || {
		for Each in Due_Row.iter().filter(|Each| Each.Kind == "Reducer") {
			let Outcome = crate::Reducer::Run(Store, &Each.Target)?;

			Ran.push((Each.ID.clone(), Outcome));
		}

		let Ran_Once:Vec<String> = Due_Row
			.iter()
			.filter(|Each| Each.Repeat == "Once")
			.map(|Each| Each.ID.clone())
			.collect();

		let mut Row:Vec<Type> = Read(Store)?
			.into_iter()
			.filter(|Each| !Ran_Once.contains(&Each.ID))
			.collect();

		for Each in Row.iter_mut() {
			if Each.Repeat != "Every" {
				continue;
			}

			let Seconds = S!(Let_Some(
				Reactive::Schedule::Interval(&Each.At),

				Seconds,

				{
					continue;
				}
			));

			if let Some(Next) = Reactive::Schedule::After(Now, Seconds) {
				Each.At = format!("Every:{Seconds}@{Next}");
			}
		}

		Write(Store, &Row)?;

		Ok(())
	})?;

	Ok(Ran)
}
