//! # Constructive::Test::Static::Support::Subscriptions: fixture cfg subscriptions used by the static emit tests

pub fn Fn() -> Vec<Subscription::Type> {
	vec![
		Subscription::Type {
			ID: String::from("cfg:CommandRelay"),

			Rail: String::from("Capability/CommandRelay"),

			Consumer: String::from("Cfg"),

			Detail: String::from("land_cap_command_relay"),
		},
		Subscription::Type {
			ID: String::from("cfg:Window"),

			Rail: String::from("Capability/Window"),

			Consumer: String::from("Cfg"),

			Detail: String::from("land_cap_window"),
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
	Routes::Fn as Routes,
};
