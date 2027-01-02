//! # Constructive::Test::Static::Support::Compositions: one fixture composition `C` providing `CommandRelay`

pub fn Fn() -> Vec<Composition::Type> {
	vec![Composition::Type {
		ID: String::from("C"),

		Capabilities: vec![String::from("CommandRelay")],

		Roots: Vec::new(),
	}]
}

use Store::{
	Build::Emit,
	Contract::{Capability, Composition, Route},
	Flow::Rail,
	Projection::Subscription,
};

use crate::Support::{
	Capabilities::Fn as Capabilities,
	Routes::Fn as Routes,
	Subscriptions::Fn as Subscriptions,
};
