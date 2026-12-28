//! # Reactive::Test::Schedule::Is_Due_Compares_Instants_And_Every_Forms: due comparison
//!
//! ## Contract
//!
//! - `Due::Is_Due::Fn` MUST be true for an `Every:<seconds>` with no `@`, and
//!   MUST compare an `Every:<seconds>@<instant>` and a bare instant as `<=
//!   Now`.
//!
//! ## Limits
//!
//! - One fixed `Now` only.

#[test]
fn Fn() {

	let Now = "2026-12-21T00:00:00Z";

	assert!(Is_Due("2026-12-20T23:59:59Z", Now));

	assert!(Is_Due("2026-12-21T00:00:00Z", Now));

	assert!(!Is_Due("2026-12-21T00:00:01Z", Now));

	assert!(Is_Due("Every:60", Now));

	assert!(Is_Due("Every:60@2026-12-20T23:00:00Z", Now));

	assert!(Is_Due("Every:60@2026-12-21T00:00:00Z", Now));

	assert!(!Is_Due("Every:60@2026-12-21T00:00:01Z", Now));

	assert!(!Is_Due("Every:60@not-an-instant", Now));

	assert!(!Is_Due("not-an-instant", Now));
}

use Reactive::Schedule::Due::Is_Due::Fn as Is_Due;
