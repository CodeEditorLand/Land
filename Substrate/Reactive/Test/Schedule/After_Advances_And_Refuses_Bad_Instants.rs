//! # Reactive::Test::Schedule::After_Advances_And_Refuses_Bad_Instants: advancing
//!
//! ## Contract
//!
//! - `Due::After::Fn` MUST advance an instant by positive or negative seconds
//!   and MUST refuse an unparsable instant.
//!
//! ## Limits
//!
//! - Three samples only.

#[test]
fn Fn() {

	assert_eq!(
		After("2026-12-31T23:30:00Z", 3600),

		Some(String::from("2027-01-01T00:30:00Z"))
	);

	assert_eq!(
		After("1970-01-01T00:00:00Z", -1),

		Some(String::from("1969-12-31T23:59:59Z"))
	);

	assert_eq!(After("not-an-instant", 60), None);
}

use Reactive::Schedule::Due::After::Fn as After;
