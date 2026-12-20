//! # Reactive::Schedule: pure schedule-time arithmetic
//!
//! ## Contract
//!
//! - `Interval` MUST parse `Every:<seconds>` or `Every:<seconds>@<instant>` and
//!   return the seconds.
//! - `Is_Due` MUST compare an instant as `<= Now`; an `Every:<seconds>` with no
//!   `@` is due; an `Every:<seconds>@<instant>` is due when `<instant> <= Now`.
//! - `After` MUST advance an ISO-8601 UTC instant by seconds; `Epoch`/`Stamp`
//!   MUST convert between ISO-8601 UTC and Unix seconds.
//!
//! ## Limits
//!
//! - Pure string/time arithmetic; no store reads or row types.

/// The interval of an `Every:<seconds>` (or `Every:<seconds>@<instant>`) time.
pub fn Interval(At:&str) -> Option<i64> {

	At.strip_prefix("Every:")?.split('@').next()?.parse::<i64>().ok()
}

/// Whether a schedule time is due at `Now`: an instant compares `<= Now`; an
/// `Every:<seconds>` with no `@` is due; an `Every:<seconds>@<instant>` is due
/// when `<instant> <= Now`.
pub fn Is_Due(At:&str, Now:&str) -> bool {

	let Instant = match At.strip_prefix("Every:") {
		Some(Rest) => {
			match Rest.split_once('@') {
				Some((_, Next)) => Next,

				None => return true,
			}
		},

		None => At,
	};

	match (Epoch(Instant), Epoch(Now)) {
		(Some(Due), Some(Current)) => Due <= Current,

		(None, Some(_)) => false,

		_ => Instant <= Now,
	}
}

/// `At` advanced by `Seconds`, when `At` is an ISO-8601 UTC instant
/// (`YYYY-MM-DDTHH:MM:SSZ`, optional `+HH:MM` offset).
pub fn After(At:&str, Seconds:i64) -> Option<String> {

	Epoch(At).map(|Base| Stamp(Base + Seconds))
}

/// Seconds since the Unix epoch for an ISO-8601 instant.
pub fn Epoch(At:&str) -> Option<i64> {

	let Text = At.trim();

	let Sign_At = Text
		.bytes()
		.enumerate()
		.skip(10)
		.find(|(_, Byte)| *Byte == b'+' || *Byte == b'-')
		.map(|(Index, _)| Index);

	let (Body, Offset) = match Sign_At {
		Some(Pos) => {
			let Sign = if Text.as_bytes()[Pos] == b'+' { 1 } else { -1 };

			let Tail = Text.get(Pos + 1..)?;

			let (Hours_Text, Minutes_Text) = match Tail.split_once(':') {
				Some(Pair) => Pair,

				None if Tail.len() == 4 => (&Tail[..2], &Tail[2..]),

				None if Tail.len() == 2 => (Tail, "00"),

				None => return None,
			};

			if Hours_Text.len() != 2
				|| Minutes_Text.len() != 2
				|| !Hours_Text.bytes().all(|Byte| Byte.is_ascii_digit())

				|| !Minutes_Text.bytes().all(|Byte| Byte.is_ascii_digit())

			{
				return None;
			}

			let Hours:i64 = Hours_Text.parse().ok()?;

			let Minutes:i64 = Minutes_Text.parse().ok()?;

			if Hours > 23 || Minutes > 59 {
				return None;
			}

			(&Text[..Pos], Sign * (Hours * 3600 + Minutes * 60))
		},

		None => (Text, 0),
	};

	let Body = Body.strip_suffix('Z').unwrap_or(Body);

	let (Date, Time) = Body.split_once('T')?;

	let mut Parts = Date.split('-');

	let Year:i64 = Parts.next()?.parse().ok()?;

	let Month:i64 = Parts.next()?.parse().ok()?;

	let Day:i64 = Parts.next()?.parse().ok()?;

	if Parts.next().is_some() || !(1..=12).contains(&Month) {
		return None;
	}

	if Day < 1 || Day > Days_In_Month(Year, Month) {
		return None;
	}

	let mut Clock = Time.split(':');

	let Hour:i64 = Clock.next()?.parse().ok()?;

	let Minute:i64 = Clock.next()?.parse().ok()?;

	let Second:i64 = match Clock.next() {
		Some(Text) => Text.parse().ok()?,

		None => 0,
	};

	if Clock.next().is_some()

		|| !(0..=23).contains(&Hour)

		|| !(0..=59).contains(&Minute)

		|| !(0..=59).contains(&Second)

	{
		return None;
	}

	Some(
		Days_From_Civil(Year, Month, Day) * 86_400
			+ Hour * 3600
			+ Minute * 60
			+ Second
			- Offset,
	)
}

/// The ISO-8601 UTC instant for seconds since the Unix epoch.
pub fn Stamp(Seconds:i64) -> String {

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

fn Days_In_Month(Year:i64, Month:i64) -> i64 {

	match Month {
		1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,

		4 | 6 | 9 | 11 => 30,

		2 => {
			if (Year % 4 == 0 && Year % 100 != 0) || Year % 400 == 0 {
				29
			} else {
				28
			}
		},

		_ => 0,
	}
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
