//! # Constructive::Test::Static::Support::Routes: fixture route rows used by the static emit tests

pub fn Fn() -> Vec<Route::Type> {
	vec![
		Route::Type {
			Command: String::from("a.b"),

			Handler: String::from("H"),

			Owner: String::from("Sky"),

			Capability: String::from("CommandRelay"),

			State: String::from("Routed"),
		},
		Route::Type {
			Command: String::from("c.d"),

			Handler: String::from("H2"),

			Owner: String::from("Sky"),

			Capability: String::from("Window"),

			State: String::from("Routed"),
		},
	]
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
	Subscriptions::Fn as Subscriptions,
};
