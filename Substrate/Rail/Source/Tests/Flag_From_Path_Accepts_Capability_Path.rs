//! # Rail::Tests::Flag_From_Path_Accepts_Capability_Path: capability paths
//!
//! ## Contract
//!
//! - `Flag_From_Path::Fn` MUST map `Capability/Window` to the `Ability`
//!   `Window`/`land_cap_window` and `Capability/CommandRelay` to
//!   `CommandRelay`/`land_cap_command_relay`.
//!
//! ## Limits
//!
//! - Two capability paths only.

#[test]
fn Fn() {
	let Window = Flag_From_Path("Capability/Window").expect("window ability");

	assert_eq!(Window.Name, "Window");

	assert_eq!(Window.Flag, "land_cap_window");

	let Relay =
		Flag_From_Path("Capability/CommandRelay").expect("relay ability");

	assert_eq!(Relay.Name, "CommandRelay");

	assert_eq!(Relay.Flag, "land_cap_command_relay");
}

use crate::Flag_From_Path::Fn as Flag_From_Path;
