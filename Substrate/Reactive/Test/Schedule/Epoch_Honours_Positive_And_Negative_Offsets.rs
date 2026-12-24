//! # Reactive::Test::Schedule::Epoch_Honours_Positive_And_Negative_Offsets: offsets
//!
//! ## Contract
//!
//! - `Calendar::Convert::Epoch::Fn` MUST honour positive and negative
//!   `+HH:MM`/`-HH:MM` offsets, including two- and four-digit tails.
//! - `Due::After::Fn` MUST advance an offset instant into UTC.
//!
//! ## Limits
//!
//! - Sample offsets only.

#[test]
fn Fn() {
	let Utc = Epoch("2026-12-21T05:00:00Z");

	assert_eq!(Epoch("2026-12-21T00:00:00-05:00"), Utc);

	assert_eq!(Epoch("2026-12-21T10:30:00+05:30"), Utc);

	assert_eq!(
		Epoch("2026-12-20T18:30:00-10:30"),
		Epoch("2026-12-21T05:00:00Z")
	);

	let Midnight = Epoch("2026-12-21T00:00:00Z");

	assert_eq!(Epoch("2026-12-21T05:00:00+05"), Midnight);

	assert_eq!(Epoch("2026-12-21T05:00:00+0500"), Midnight);

	assert_eq!(
		After("2026-12-21T00:00:00-05:00", 3600),
		Some(String::from("2026-12-21T06:00:00Z"))
	);

	assert_eq!(
		After("2026-12-21T10:30:00+05:30", -3600),
		Some(String::from("2026-12-21T04:00:00Z"))
	);
}

use Reactive::Schedule::Calendar::Convert::Epoch::Fn as Epoch;

use Reactive::Schedule::Due::After::Fn as After;
