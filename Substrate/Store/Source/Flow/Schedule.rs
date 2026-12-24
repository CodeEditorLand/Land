//! # LibraryStore::Flow::Schedule: reducers or procedures triggered at a time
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

	Table: Tabular::Storage::Table::Model::Boundary::Schedule::Const,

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

#[path = "Schedule/Due.rs"]
pub mod Due;

#[path = "Schedule/Run_Due.rs"]
pub mod Run_Due;

