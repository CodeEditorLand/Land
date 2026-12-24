//! # Constructive::Test::Static::a_route_with_an_unknown_capability_is_refused

#[test]
fn Fn() {
	let Capabilities = Capabilities();

	let Compositions = Compositions();

	let Routes = vec![Route::Type {
		Command:String::from("bad.route"),

		Handler:String::from("H"),

		Owner:String::from("Sky"),

		Capability:String::from("Absent"),

		State:String::from("Routed"),
	}];

	let (Rails, _) =
		Rail::Reduce::Fn(&Capabilities, &Compositions, &Routes, "C", &[])
			.expect("reduces rails");

	assert!(
		Emit::Route_Registration_For::Fn(&Rails, &Routes, &Capabilities).is_err(),
		"a route naming an unknown capability is refused"
	);
}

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
