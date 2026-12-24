//! # Constructive::Test::Static::the_rails_reduce_and_the_emitters_follow

use Store::{
	Build::Emit,
	Contract::{Capability, Composition, Route},
	Flow::Rail,
	Projection::Subscription,
};

use crate::Support::Capabilities::Fn as Capabilities;
use crate::Support::Compositions::Fn as Compositions;
use crate::Support::Routes::Fn as Routes;
use crate::Support::Subscriptions::Fn as Subscriptions;

#[test]
fn Fn() {
	let Capabilities = Capabilities();

	let Compositions = Compositions();

	let Routes = Routes();

	let (Rails, _) =
		Rail::Reduce::Fn(&Capabilities, &Compositions, &Routes, "C", &[])
			.expect("reduces rails");

	let State = |ID:&str| -> String {
		Rails
			.iter()
			.find(|Each| Each.ID == ID)
			.map(|Each| Each.State.clone())
			.unwrap_or_default()
	};

	assert_eq!(State("Capability/CommandRelay"), "On");

	assert_eq!(State("Capability/Window"), "Off");

	assert_eq!(State("Route/a.b"), "On");

	assert_eq!(State("Route/c.d"), "Off");

	let Flags = Emit::Cfg_Flags_From::Fn(&Rails, &Subscriptions());

	assert!(
		Flags.contains("cargo:rustc-check-cfg=cfg(land_cap_command_relay)"),
		"{Flags}"
	);

	assert!(
		Flags.contains("cargo:rustc-cfg=land_cap_command_relay"),
		"{Flags}"
	);

	assert!(
		!Flags.contains("cargo:rustc-cfg=land_cap_window"),
		"the Off capability emits no cfg: {Flags}"
	);

	let Text = Emit::Route_Registration_For::Fn(&Rails, &Routes, &Capabilities)
		.expect("renders routes");

	assert_eq!(
		Text,
		Emit::Route_Registration_For::Fn(&Rails, &Routes, &Capabilities)
			.expect("renders routes again"),
		"the emitter is deterministic"
	);

	assert!(Text.contains("\"a.b\""), "{Text}");

	assert!(Text.contains("\"H\""), "{Text}");

	assert!(Text.contains("\"c.d\""), "{Text}");

	assert!(Text.contains("ROUTES_CommandRelay"), "{Text}");
}
