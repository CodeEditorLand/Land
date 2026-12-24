//! # LibraryStore::Test::Junction::a_producer_closes_a_waiting_junction_once: a producer closes a waiting junction once
//!
//! ## Contract
//!
//! - `Fn` pins the `a_producer_closes_a_waiting_junction_once` case as authored.

use std::{cell::Cell, path::Path};
use LibraryStore::Runtime::Junction::{self, Producer, State};
use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
use crate::Support::Runtime::Junction::Realize::Struct as Realize;

#[test]
fn Fn() {
	let Fixture = Fixture::New("produce");

	Fixture.Init();

	let Producer = Realize::New(Fixture.Tree());

	let One =
		Junction::Close::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""), &Producer)
			.expect("closes");

	assert_eq!(One.State, State::Enum::Closed);

	assert_eq!(Producer.Calls.get(), 1);

	assert_eq!(One.At.as_deref(), Some("tree"));
}
