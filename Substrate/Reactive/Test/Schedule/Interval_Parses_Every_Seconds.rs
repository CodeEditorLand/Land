//! # Reactive::Test::Schedule::Interval_Parses_Every_Seconds: interval parsing
//!
//! ## Contract
//!
//! - `Interval::Fn` MUST parse `Every:<seconds>` and
//!   `Every:<seconds>@<instant>` and MUST refuse a missing prefix or a
//!   non-numeric interval (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Six sample forms only.

#[test]
fn Fn() {

	assert_eq!(Interval("Every:60"), Some(60));

	assert_eq!(Interval("Every:5@2026-12-21T00:00:00Z"), Some(5));

	assert_eq!(Interval("Every:0"), Some(0));

	assert_eq!(Interval("Once:60"), None);

	assert_eq!(Interval("Every:soon"), None);

	assert_eq!(Interval("Every:"), None);
}

use Reactive::Schedule::Interval::Fn as Interval;
