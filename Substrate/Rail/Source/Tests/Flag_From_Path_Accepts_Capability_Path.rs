//! # Rail::Tests::Flag_From_Path_Accepts_Capability_Path: capability paths
//!
//! ## Contract
//!
//! - `Flag_From_Path::Fn` MUST map `Capability/Window` to `land_cap_window` and
//!   `Capability/CommandRelay` to `land_cap_command_relay`.
//!
//! ## Limits
//!
//! - Two capability paths only.

#[test]
fn Fn() {

	assert_eq!(
		Flag_From_Path("Capability/Window"),

		Ok(String::from("land_cap_window"))
	);

	assert_eq!(
		Flag_From_Path("Capability/CommandRelay"),

		Ok(String::from("land_cap_command_relay"))
	);
}

use crate::Flag_From_Path::Fn as Flag_From_Path;
