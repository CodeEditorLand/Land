//! # Operational::Test::Reduce::Referrers_Handles_Empty_And_Own_Only: `Referrers::Fn` MUST count zero for an empty list, an own-only list and the sample two-referrer list
//!
//! ## Contract
//!
//! - `Referrers::Fn` MUST count zero for an empty list, an own-only list and
//!   the sample two-referrer list.
//!
//! ## Limits
//!
//! - Three sample lists only.

#[test]
fn Fn() {
	let Empty: Vec<&str> = Vec::new();

	assert_eq!(Referrers(Empty, "Source/Own.rs"), 0);

	assert_eq!(
		Referrers(vec!["Source/Own.rs", "Source/Own.rs"], "Source/Own.rs"),
		0
	);

	assert_eq!(
		Referrers(vec!["Source/A.rs", "Source/B.rs"], "Source/Own.rs"),
		2
	);
}

use Operational::Reduce::Referrers::Fn as Referrers;
