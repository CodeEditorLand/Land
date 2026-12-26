//! # Rail::Tests::Flag_From_Path_Refuses_Bad_Paths: bad capability paths
//!
//! ## Contract
//!
//! - `Flag_From_Path::Fn` MUST refuse a raw `land_cap_*` flag, a path without
//!   `Capability/`, and an empty name.
//!
//! ## Limits
//!
//! - Three refusal shapes only.

#[test]
fn Fn() {

	assert!(
		Flag_From_Path("land_cap_window")
			.expect_err("a raw flag is refused")
			.contains("raw `land_cap_*` flag refused")
	);

	assert_eq!(
		Flag_From_Path("Window"),

		Err(String::from("expected a `Capability/<Name>` path"))
	);

	assert_eq!(
		Flag_From_Path("Capability/"),

		Err(String::from("capability path has no name"))
	);
}

use crate::Flag_From_Path::Fn as Flag_From_Path;
