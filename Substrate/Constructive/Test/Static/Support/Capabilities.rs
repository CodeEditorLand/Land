//! # Constructive::Test::Static::Support::Capabilities

use Store::{
	Build::Emit,
	Contract::{Capability, Composition, Route},
	Flow::Rail,
	Projection::Subscription,
};

use crate::Support::Compositions::Fn as Compositions;
use crate::Support::Routes::Fn as Routes;
use crate::Support::Subscriptions::Fn as Subscriptions;

pub fn Fn() -> Vec<Capability::Type> {
	vec![
		Capability::Type {
			ID:String::from("CommandRelay"),

			Provided_By:String::from("Store"),

			Compiled:true,

			Feature:String::from("command_relay"),

			Tree:String::from("commands"),

			Tokens:Vec::new(),
		},
		Capability::Type {
			ID:String::from("Window"),

			Provided_By:String::from("Store"),

			Compiled:true,

			Feature:String::from("window"),

			Tree:String::from("windows"),

			Tokens:Vec::new(),
		},
	]
}
