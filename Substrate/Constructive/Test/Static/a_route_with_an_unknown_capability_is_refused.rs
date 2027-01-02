//! # Constructive::Test::Static::a_route_with_an_unknown_capability_is_refused: a route with an unknown capability is refused

#[test]
fn Fn() {
	let Capabilities = Capabilities();

	let Compositions = Compositions();

	let Routes = vec![Route::Type {
		Command: String::from("bad.route"),

		Handler: String::from("H"),

		Owner: String::from("Sky"),

		Capability: String::from("Absent"),

		State: String::from("Routed"),
	}];

	let (Rails, _) =
		Rail::Reduce::Fn(&Capabilities, &Compositions, &Routes, "C", &[])
			.expect("reduces rails");

	assert!(
		Emit::Route_Registration_For::Fn(&Rails, &Routes, &Capabilities)
			.is_err(),
		"a route naming an unknown capability is refused"
	);
}

use Store::{
	Build::Emit,
	Contract::{Capability, Composition, Route},
	Flow::Rail,
	Projection::Subscription,
};

use crate::Support::{
	Capabilities::Fn as Capabilities,
	Compositions::Fn as Compositions,
	Routes::Fn as Routes,
	Subscriptions::Fn as Subscriptions,
};
