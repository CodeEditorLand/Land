//! # Operational::Test::Reduce::By_Key_Sorts_And_Dedups_By_Key: `By_Key::Fn` MUST sort rows by key and keep one row per key (the first in the sorted order)
//!
//! ## Contract
//!
//! - `By_Key::Fn` MUST sort rows by key and keep one row per key (the first in
//!   the sorted order).
//!
//! ## Limits
//!
//! - One sample row set only.

#[test]
fn Fn() {
	assert_eq!(
		By_Key(
			vec![
				("b", "second"),
				("a", "first"),
				("b", "duplicate"),
				("c", "third"),
				("a", "duplicate"),
			],
			|Row| Row.0
		),
		vec![("a", "first"), ("b", "second"), ("c", "third")]
	);
}

use Operational::Reduce::By_Key::Fn as By_Key;
