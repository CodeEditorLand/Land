//! # Reactive::Schedule::Calendar::Convert::Epoch: ISO-8601 instant to seconds
//!
//! ## Contract
//!
//! - `Fn(<At>) -> Option<i64>` MUST return seconds since the Unix epoch for an
//!   ISO-8601 instant, honouring `+HH:MM`/`-HH:MM` offsets and refusing invalid
//!   calendar or clock fields.
//!
//! ## Limits
//!
//! - `YYYY-MM-DDTHH:MM:SSZ` and optional offsets only.

/// Seconds since the Unix epoch for an ISO-8601 instant.
pub fn Fn(At: &str) -> Option<i64> {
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

			let Hours: i64 = Hours_Text.parse().ok()?;

			let Minutes: i64 = Minutes_Text.parse().ok()?;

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

	let Year: i64 = Parts.next()?.parse().ok()?;

	let Month: i64 = Parts.next()?.parse().ok()?;

	let Day: i64 = Parts.next()?.parse().ok()?;

	if Parts.next().is_some() || !(1..=12).contains(&Month) {
		return None;
	}

	if Day < 1 || Day > super::super::Civil::Days_In_Month::Fn(Year, Month) {
		return None;
	}

	let mut Clock = Time.split(':');

	let Hour: i64 = Clock.next()?.parse().ok()?;

	let Minute: i64 = Clock.next()?.parse().ok()?;

	let Second: i64 = match Clock.next() {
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
		super::super::Civil::Days_From_Civil::Fn(Year, Month, Day) * 86_400
			+ Hour * 3600
			+ Minute * 60
			+ Second
			- Offset,
	)
}
