//! # Store::Schedule: reducers or procedures triggered at a time
//!
//! ## What this is
//!
//! `Schedule` rows: `{ Id, At, Target, Kind, Repeat }` - one record per
//! scheduled trigger. `At` is an ISO-8601 instant, or `Every:<seconds>` for a
//! repeating trigger (due at the first check), or `Every:<seconds>@<instant>`
//! for the next occurrence of a repeating trigger. `Target` names a `Reducer`
//! row (or a procedure port hook), `Kind` is `Reducer` or `Procedure`, and
//! `Repeat` is `Once` or `Every`. `Due(Store, Now)` returns the rows whose time
//! has come, ordered by `At`; `Run_Due(Store, Now)` runs each due target
//! through the dispatcher inside one transaction, removes the `Once` rows it
//! ran and advances the `Every` rows to `Now + seconds`.
//!
//! ## Why it exists
//!
//! Schedule tables bind a table row to a reducer or procedure that fires at a
//! time. Land had no such row: periodic work lived outside the store. A row
//! here makes a timed trigger a fact, visible to `Check`, `Keys`, projections
//! and the Console, and runnable by whichever driver owns the clock.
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

	Key_Mode: Summary,

	Field {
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

/// The interval of an `Every:<seconds>` (or `Every:<seconds>@<instant>`) time.
pub fn Interval(At:&str) -> Option<i64> {
	At.strip_prefix("Every:")?.split('@').next()?.parse::<i64>().ok()
}

/// Whether a schedule time is due at `Now`: an instant compares `<= Now`; an
/// `Every:<seconds>` with no `@` is due; an `Every:<seconds>@<instant>` is due
/// when `<instant> <= Now`.
pub fn Is_Due(At:&str, Now:&str) -> bool {
	match At.strip_prefix("Every:") {
		Some(Rest) => {
			match Rest.split_once('@') {
				Some((_, Next)) => Next <= Now,

				None => true,
			}
		},

		None => At <= Now,
	}
}

/// The schedules whose time has come at `Now`, ordered by `At` then `Id`.
pub fn Due(Store:&std::path::Path, Now:&str) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Is_Due(&Each.At, Now)).collect();

	crate::Family::Sort_By(&mut Out, |Each| (Each.At.clone(), Each.Id.clone()));

	Ok(Out)
}

/// Run every schedule due at `Now`: `Procedure` targets run outside any
/// transaction (`Procedure::Dispatch`, each opening its own), `Reducer`
/// targets run through `Reducer::Run` inside one transaction. Removes the
/// `Once` rows that ran and advances the `Every` rows to `Now + seconds`.
/// Returns `(Id, output)` per ran schedule.
pub fn Run_Due(
	Store:&std::path::Path,

	Now:&str,
) -> Result<Vec<(String, String)>, String> {
	let Due_Rows = Due(Store, Now)?;

	if Due_Rows.is_empty() {
		return Ok(Vec::new());
	}

	let mut Ran:Vec<(String, String)> = Vec::new();

	for Each in Due_Rows.iter().filter(|Each| Each.Kind == "Procedure") {
		let Outcome = crate::Procedure::Dispatch(Store, &Each.Target)?;

		Ran.push((Each.Id.clone(), Outcome));
	}

	crate::Family::Txn(Store, || {
		for Each in Due_Rows.iter().filter(|Each| Each.Kind == "Reducer") {
			let Outcome = crate::Reducer::Run(Store, &Each.Target)?;

			Ran.push((Each.Id.clone(), Outcome));
		}

		let Ran_Once:Vec<String> = Due_Rows
			.iter()
			.filter(|Each| Each.Repeat == "Once")
			.map(|Each| Each.Id.clone())
			.collect();

		let mut Rows:Vec<Type> = Read(Store)?
			.into_iter()
			.filter(|Each| !Ran_Once.contains(&Each.Id))
			.collect();

		for Each in Rows.iter_mut() {
			if Each.Repeat != "Every" {
				continue;
			}

			let Seconds = S!(Let_Some(Interval(&Each.At), Seconds, { continue; }));

			if let Some(Next) = After(Now, Seconds) {
				Each.At = format!("Every:{Seconds}@{Next}");
			}
		}

		Write(Store, &Rows)?;

		Ok(())
	})?;

	Ok(Ran)
}

/// `At` advanced by `Seconds`, when `At` is an ISO-8601 UTC instant
/// (`YYYY-MM-DDTHH:MM:SSZ`, optional `+HH:MM` offset).
pub fn After(At:&str, Seconds:i64) -> Option<String> {
	Epoch(At).map(|Base| Stamp(Base + Seconds))
}

/// Seconds since the Unix epoch for an ISO-8601 instant.
fn Epoch(At:&str) -> Option<i64> {
	let Text = At.trim();

	let (Body, Offset) = match Text.find(['+', '-']) {
		Some(Pos) if Pos > 10 => {
			let Sign = if Text.as_bytes()[Pos] == b'+' { 1 } else { -1 };

			let Hours:i64 = Text.get(Pos + 1..Pos + 3)?.parse().ok()?;

			let Minutes:i64 =
				Text.get(Pos + 4..Pos + 6).unwrap_or("00").parse().ok()?;

			(&Text[..Pos], Sign * (Hours * 3600 + Minutes * 60))
		},

		_ => (Text, 0),
	};

	let Body = Body.strip_suffix('Z').unwrap_or(Body);

	let (Date, Time) = Body.split_once('T')?;

	let mut Parts = Date.split('-');

	let Year:i64 = Parts.next()?.parse().ok()?;

	let Month:i64 = Parts.next()?.parse().ok()?;

	let Day:i64 = Parts.next()?.parse().ok()?;

	let mut Clock = Time.split(':');

	let Hour:i64 = Clock.next()?.parse().ok()?;

	let Minute:i64 = Clock.next()?.parse().ok()?;

	let Second:i64 = Clock.next().unwrap_or("0").parse().ok()?;

	Some(
		Days_From_Civil(Year, Month, Day) * 86_400
			+ Hour * 3600
			+ Minute * 60
			+ Second
			- Offset,
	)
}

/// The ISO-8601 UTC instant for seconds since the Unix epoch.
fn Stamp(Seconds:i64) -> String {
	let Days = Seconds.div_euclid(86_400);

	let Rest = Seconds.rem_euclid(86_400);

	let (Year, Month, Day) = Civil_From_Days(Days);

	format!(
		"{Year:04}-{Month:02}-{Day:02}T{:02}:{:02}:{:02}Z",
		Rest / 3600,
		(Rest % 3600) / 60,
		Rest % 60
	)
}

fn Days_From_Civil(Year:i64, Month:i64, Day:i64) -> i64 {
	let Year = if Month <= 2 { Year - 1 } else { Year };

	let Era = if Year >= 0 { Year } else { Year - 399 } / 400;

	let Yoe = Year - Era * 400;

	let Doy =
		(153 * (Month + if Month > 2 { -3 } else { 9 }) + 2) / 5 + Day - 1;

	let Doe = Yoe * 365 + Yoe / 4 - Yoe / 100 + Doy;

	Era * 146_097 + Doe - 719_468
}

fn Civil_From_Days(Days:i64) -> (i64, i64, i64) {
	let Z = Days + 719_468;

	let Era = if Z >= 0 { Z } else { Z - 146_096 } / 146_097;

	let Doe = Z - Era * 146_097;

	let Yoe = (Doe - Doe / 1460 + Doe / 36_524 - Doe / 146_096) / 365;

	let Year = Yoe + Era * 400;

	let Doy = Doe - (365 * Yoe + Yoe / 4 - Yoe / 100);

	let Mp = (5 * Doy + 2) / 153;

	let Day = Doy - (153 * Mp + 2) / 5 + 1;

	let Month = Mp + if Mp < 10 { 3 } else { -9 };

	(if Month <= 2 { Year + 1 } else { Year }, Month, Day)
}
