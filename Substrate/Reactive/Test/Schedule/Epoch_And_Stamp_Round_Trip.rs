//! # Reactive::Test::Schedule::Epoch_And_Stamp_Round_Trip: ISO-8601 round trip
//!
//! ## Contract
//!
//! - `Calendar::Convert::Epoch::Fn` and `Calendar::Convert::Stamp::Fn` MUST
//!   round-trip ISO-8601 UTC instants.
//!
//! ## Limits
//!
//! - Six sample instants only.

use Reactive::Schedule::Calendar::Convert::Epoch::Fn as Epoch;

use Reactive::Schedule::Calendar::Convert::Stamp::Fn as Stamp;

#[test]
fn Fn() {
	assert_eq!(Epoch("1970-01-01T00:00:00Z"), Some(0));

	assert_eq!(Epoch("2000-01-01T00:00:00Z"), Some(946_684_800));

	assert_eq!(Epoch("2024-02-29T12:34:56Z"), Some(1_709_210_096));

	assert_eq!(Stamp(0), "1970-01-01T00:00:00Z");

	assert_eq!(Stamp(946_684_800), "2000-01-01T00:00:00Z");

	assert_eq!(Stamp(-1), "1969-12-31T23:59:59Z");

	for Seconds in [0, 1, -1, 946_684_800, 1_709_210_096, 1_800_000_000] {
		assert_eq!(Epoch(&Stamp(Seconds)), Some(Seconds));
	}
}
