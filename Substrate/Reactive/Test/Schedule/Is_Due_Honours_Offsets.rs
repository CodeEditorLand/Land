//! # Reactive::Test::Schedule::Is_Due_Honours_Offsets: offset-aware due comparison
//!
//! ## Contract
//!
//! - `Due::Is_Due::Fn` MUST compare parsed instants so offsets are honoured
//!   rather than compared as raw text.
//!
//! ## Limits
//!
//! - One fixed `Now` and two offsets only.

#[test]
fn Fn() {

	let Now = "2026-12-21T00:00:00Z";

	// 00:00 at -05:00 is 05:00 UTC, after Now.
	assert!(!Is_Due("2026-12-21T00:00:00-05:00", Now));

	// 00:00 at +05:00 is 19:00 UTC on the previous day, before Now.
	assert!(Is_Due("2026-12-21T00:00:00+05:00", Now));

	// 06:00 at +05:00 is 01:00 UTC, after Now.
	assert!(!Is_Due("2026-12-21T06:00:00+05:00", Now));

	// The same offset rule applies to an Every@instant schedule.
	assert!(!Is_Due("Every:60@2026-12-21T00:00:00-05:00", Now));

	assert!(Is_Due("Every:60@2026-12-21T00:00:00+05:00", Now));
}

use Reactive::Schedule::Due::Is_Due::Fn as Is_Due;
