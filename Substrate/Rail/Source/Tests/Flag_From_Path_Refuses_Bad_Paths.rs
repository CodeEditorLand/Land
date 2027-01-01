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

	assert!(
		Flag_From_Path("Capability/Window Close").is_err(),

		"a name with a space is refused instead of reaching Ident::new"
	);

	assert!(
		Flag_From_Path("Capability/9Lives").is_err(),

		"a name starting with a digit is refused"
	);

	assert!(
		Flag_From_Path("Capability/Window-Close").is_err(),

		"a name with punctuation is refused"
	);

	assert_eq!(
		Flag_From_Path("Capability/Window_2").expect("window_2 ability").Flag,

		"land_cap_window_2"
	);
}

use crate::Flag_From_Path::Fn as Flag_From_Path;
