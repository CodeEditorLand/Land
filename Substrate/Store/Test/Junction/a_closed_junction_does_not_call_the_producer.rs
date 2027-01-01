//! # LibraryStore::Test::Junction::a_closed_junction_does_not_call_the_producer: a closed junction does not call the producer
//!
//! ## Contract
//!
//! - `Fn` pins the `a_closed_junction_does_not_call_the_producer` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("already");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),

		"Rest",

		"Tree",

		&Fixture.Tree(),

		"Server",
	)
	.expect("publishes");

	let Producer = Realize::New(Fixture.Tree());

	assert_eq!(
		Junction::Close::Fn(
			&Fixture.Store(),

			&Need("Rest", "Tree", ""),

			&Producer
		)
		.expect("closes")
		.State,

		State::JunctionStateEnum::Closed
	);

	assert_eq!(Producer.Calls.get(), 0);
}

use std::{cell::Cell, path::Path};

use LibraryStore::Runtime::Junction::{
	self,
	Producer,
	Producer::JunctionProducer as Producer_Trait,
	State,
};

use crate::Support::{
	Runtime::Junction::Realize::Struct as Realize,
	Shared::{Fixture::Struct as Fixture, Need::Fn as Need},
};
