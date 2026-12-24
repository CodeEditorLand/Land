//! # Constructive::Test::Static::Support::Compositions

use Store::{Capability, Composition, Emit, Rail, Route, Subscription};

use crate::Support::Capabilities::Fn as Capabilities;
use crate::Support::Routes::Fn as Routes;
use crate::Support::Subscriptions::Fn as Subscriptions;

pub fn Fn() -> Vec<Composition::Type> {
	vec![Composition::Type {
		ID:String::from("C"),

		Capabilities:vec![String::from("CommandRelay")],

		Roots:Vec::new(),
	}]
}
