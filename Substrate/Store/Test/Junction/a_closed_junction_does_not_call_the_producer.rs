//! # LibraryStore::Test::Junction::a_closed_junction_does_not_call_the_producer: a closed junction does not call the producer
//!
//! ## Contract
//!
//! - `Fn` pins the `a_closed_junction_does_not_call_the_producer` case as authored.

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
use crate::Support::Runtime::Junction::Realize::Struct as Realize;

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

	let One =
		Junction::Close::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""), &Producer)
			.expect("closes");

	assert_eq!(One.State, State::Enum::Closed);

	assert_eq!(Producer.Calls.get(), 0);
}
