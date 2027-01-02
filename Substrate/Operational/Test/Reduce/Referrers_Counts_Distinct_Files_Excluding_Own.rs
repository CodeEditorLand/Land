//! # Operational::Test::Reduce::Referrers_Counts_Distinct_Files_Excluding_Own: `Referrers::Fn` MUST count distinct referrer files, excluding the declaring file, regardless of duplicate entries in the input
//!
//! ## Contract
//!
//! - `Referrers::Fn` MUST count distinct referrer files, excluding the
//!   declaring file, regardless of duplicate entries in the input.
//!
//! ## Limits
//!
//! - One sample file list only.

#[test]
fn Fn() {
	assert_eq!(
		Referrers(
			vec![
				"Source/Own.rs",
				"Source/A.rs",
				"Source/A.rs",
				"Source/B.rs",
				"Source/Own.rs",
				"Source/C.rs",
			],
			"Source/Own.rs"
		),
		3
	);
}

use Operational::Reduce::Referrers::Fn as Referrers;
