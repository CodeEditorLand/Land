//! # Store::Schedule: reducers or procedures triggered at a time
//!
//! ## What this is
//!
//! `Schedule` rows: `{ Id, At, Target, Kind, Repeat }` - one record per
//! scheduled trigger. `At` is an ISO-8601 instant (or `Every:<seconds>` for a
//! repeating trigger), `Target` names a `Reducer` row (or a procedure port
//! hook), `Kind` is `Reducer` or `Procedure`, and `Repeat` is `Once` or
//! `Every`. `Due(Store, Now)` returns the rows whose time has come, ordered by
//! `At`; `Run_Due(Store, Now)` runs each due target through the dispatcher
//! inside one transaction and removes the `Once` rows it ran.
//!
//! ## Why it exists
//!
//! SpacetimeDB schedule tables bind a table row to a reducer or procedure that
//! fires at a time. Land had no such row: periodic work lived outside the
//! store. A row here makes a timed trigger a fact, visible to `Check`, `Keys`,
//! projections and the REPL, and runnable by whichever driver owns the clock.
//!
//! ## What it refuses
//!
//! - A schedule without an id, a time or a target: refused at write.
//! - A kind other than `Reducer` / `Procedure`, or a repeat other than `Once` /
//!   `Every`: refused at write.
//! - A `Procedure` target: refused by `Run_Due` by name until a procedure
//!   dispatcher exists (procedures are non-transactional and manual).

Family! {

	Schedule,

	Schema: "Land.Knowledge.Schedule/dev",

	Table: Schedule,

	Title: "Schedules",

	Projection: "schedules",

	Keys: Summary,

	Fields {
		/// The trigger id.
		Id: String,

		/// The instant (`2026-12-18T02:00:00Z`) or `Every:<seconds>`.
		At: String,

		/// The `Reducer` id (or procedure name) to run.
		Target: String,

		/// `Reducer` | `Procedure`.
		Kind: String,

		/// `Once` | `Every`.
		Repeat: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.At.is_empty() || Each.Target.is_empty() {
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

/// The schedules whose time has come at `Now`, ordered by `At` then `Id`.
pub fn Due(Store:&std::path::Path, Now:&str) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| {
			if Each.At.starts_with("Every:") {
				false
			} else {
				Each.At.as_str() <= Now
			}
		})
		.collect();

	Out.sort_by(|A, B| {
		(A.At.as_str(), A.Id.as_str()).cmp(&(B.At.as_str(), B.Id.as_str()))
	});

	Ok(Out)
}

/// Run every schedule due at `Now` through `Reducer::Run` inside one
/// transaction and remove the `Once` rows that ran. Returns `(Id, output)` per
/// ran schedule.
pub fn Run_Due(
	Store:&std::path::Path,

	Now:&str,
) -> Result<Vec<(String, String)>, String> {
	let Due_Rows = Due(Store, Now)?;

	if Due_Rows.is_empty() {
		return Ok(Vec::new());
	}

	crate::Family::Txn(Store, || {
		let mut Ran:Vec<(String, String)> = Vec::new();

		for Each in &Due_Rows {
			if Each.Kind != "Reducer" {
				return Err(format!(
					"schedule `{}` targets a {}; only Reducer targets are \
					 dispatched in this build",
					Each.Id, Each.Kind
				));
			}

			let Outcome = crate::Reducer::Run(Store, &Each.Target)?;

			Ran.push((Each.Id.clone(), Outcome));
		}

		let Ran_Once:Vec<String> = Due_Rows
			.iter()
			.filter(|Each| Each.Repeat == "Once")
			.map(|Each| Each.Id.clone())
			.collect();

		if !Ran_Once.is_empty() {
			let Remaining:Vec<Type> = Read(Store)?
				.into_iter()
				.filter(|Each| !Ran_Once.contains(&Each.Id))
				.collect();

			Write(Store, &Remaining)?;
		}

		Ok(Ran)
	})
}
