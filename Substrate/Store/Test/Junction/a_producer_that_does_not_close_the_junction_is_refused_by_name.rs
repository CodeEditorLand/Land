//! # LibraryStore::Test::Junction::a_producer_that_does_not_close_the_junction_is_refused_by_name: a producer that does not close the junction is refused by name
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `a_producer_that_does_not_close_the_junction_is_refused_by_name` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("silent");

	Fixture.Init();

	let Producer = Silent::New();

	let Fault = Junction::Close::Fn(
		&Fixture.Store(),

		&Need("Rest", "Tree", ""),

		&Producer,
	)
	.unwrap_err();

	assert_eq!(Producer.Calls.get(), 1);

	assert!(
		Fault.contains("Rest/Tree") && Fault.contains("still waiting"),

		"the refusal must name the junction and its state, got: {Fault}"
	);
}

use std::{cell::Cell, path::Path};

use LibraryStore::Runtime::Junction::{
	self,
	Producer,
	Producer::JunctionProducer as Producer_Trait,
	State,
};

use crate::Support::{
	Runtime::Junction::Silent::Struct as Silent,
	Shared::{Fixture::Struct as Fixture, Need::Fn as Need},
};
