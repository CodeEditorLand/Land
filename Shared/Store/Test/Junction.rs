//! The junction: a need meets the artefact that answers it.
//!
//! A junction is resolved from the store (closed, waiting or stale), and a
//! waiting junction is closed through the producer seam: the caller supplies
//! the producer, the store owns the match and the byte check.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals
)]

use std::{
	cell::Cell,
	path::{Path, PathBuf},
};

use Store::Junction::{self, Producer, State};

/// A need with no variant constraint.
fn Need(
	From:&'static str,

	Kind:&'static str,

	Variant:&'static str,
) -> Store::Poll::Need<'static> {
	Store::Poll::Need { From, Kind, Variant }
}

/// A scratch tree and store, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-junction-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("tree")).expect("tree");

		std::fs::write(Root.join("tree").join("one.js"), "alpha")
			.expect("file");

		Self { Root }
	}

	fn Tree(&self) -> String { self.Root.join("tree").display().to_string() }

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }

	/// Create an empty store: a consumer polls a store that exists, and an
	/// absent store is a different answer.
	fn Init(&self) {
		let _ = Store::Open::Write(&self.Store()).expect("store");
	}
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// A producer that publishes the fixture tree as `Rest/Tree`, counting calls.
struct Realize {
	Tree:String,

	Calls:Cell<usize>,
}

impl Realize {
	fn New(Tree:String) -> Self { Self { Tree, Calls:Cell::new(0) } }
}

impl Producer for Realize {
	fn Produce(
		&self,

		_Need:Store::Poll::Need<'_>,

		Store:&Path,
	) -> Result<(), String> {
		self.Calls.set(self.Calls.get() + 1);

		Store::Publish::Fn(Store, "Rest", "Tree", &self.Tree, "Server")
			.map(|_| ())
	}
}

/// A producer that returns success and realizes nothing.
struct Silent {
	Calls:Cell<usize>,
}

impl Silent {
	fn New() -> Self { Self { Calls:Cell::new(0) } }
}

impl Producer for Silent {
	fn Produce(
		&self,

		_Need:Store::Poll::Need<'_>,

		_Store:&Path,
	) -> Result<(), String> {
		self.Calls.set(self.Calls.get() + 1);

		Ok(())
	}
}

#[test]
fn a_published_artefact_closes_its_junction() {
	let Fixture = Fixture::New("closed");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(One.State, State::Closed);

	assert_eq!(One.At.as_deref(), Some("tree"));

	assert_eq!(One.Digest.as_ref().map(String::len), Some(64));

	assert!(One.Why.is_none());
}

#[test]
fn an_unpublished_need_waits_and_is_named() {
	let Fixture = Fixture::New("waiting");

	Fixture.Init();

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(One.State, State::Waiting);

	assert_eq!(One.Label(), "Rest/Tree");

	assert_eq!(One.Sentence(), "Rest/Tree");

	let Board = Junction::All(
		&Fixture.Store(),
		&[Need("Rest", "Tree", ""), Need("Sky", "Pages", "")],
	)
	.expect("resolves");

	assert_eq!(Board.Published, 0);

	assert_eq!(Board.Junctions.len(), 2);

	assert_eq!(Board.Junctions[0].State, State::Waiting);

	assert_eq!(Board.Junctions[1].Sentence(), "Sky/Pages");
}

#[test]
fn changed_bytes_make_the_junction_stale() {
	let Fixture = Fixture::New("stale");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", "Server"))
		.expect("resolves");

	assert_eq!(One.State, State::Stale);

	assert!(
		One.Sentence().contains("digest mismatch"),
		"the refusal must name the mismatch, got: {}",
		One.Sentence()
	);
}

#[test]
fn a_variant_constraint_is_named_not_silently_loosened() {
	let Fixture = Fixture::New("variant");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Static",
	)
	.expect("publishes");

	let One = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", "Server"))
		.expect("resolves");

	assert_eq!(One.State, State::Waiting);

	assert_eq!(One.Sentence(), "Rest/Tree (variant Server)");

	// An empty variant means "any": the same artefact closes a loose need.
	let Loose = Junction::Fn(&Fixture.Store(), &Need("Rest", "Tree", ""))
		.expect("resolves");

	assert_eq!(Loose.State, State::Closed);
}

#[test]
fn a_producer_closes_a_waiting_junction_once() {
	let Fixture = Fixture::New("produce");

	Fixture.Init();

	let Producer = Realize::New(Fixture.Tree());

	let One =
		Junction::Close(&Fixture.Store(), &Need("Rest", "Tree", ""), &Producer)
			.expect("closes");

	assert_eq!(One.State, State::Closed);

	assert_eq!(Producer.Calls.get(), 1);

	assert_eq!(One.At.as_deref(), Some("tree"));
}

#[test]
fn a_closed_junction_does_not_call_the_producer() {
	let Fixture = Fixture::New("already");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Producer = Realize::New(Fixture.Tree());

	let One =
		Junction::Close(&Fixture.Store(), &Need("Rest", "Tree", ""), &Producer)
			.expect("closes");

	assert_eq!(One.State, State::Closed);

	assert_eq!(Producer.Calls.get(), 0);
}

#[test]
fn a_producer_that_does_not_close_the_junction_is_refused_by_name() {
	let Fixture = Fixture::New("silent");

	Fixture.Init();

	let Producer = Silent::New();

	let Fault =
		Junction::Close(&Fixture.Store(), &Need("Rest", "Tree", ""), &Producer)
			.unwrap_err();

	assert_eq!(Producer.Calls.get(), 1);

	assert!(
		Fault.contains("Rest/Tree") && Fault.contains("still waiting"),
		"the refusal must name the junction and its state, got: {Fault}"
	);
}

#[test]
fn poll_reads_the_same_board() {
	let Fixture = Fixture::New("poll");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Ready = Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
		.expect("polls");

	assert!(Ready.Ready);

	assert_eq!(Ready.Published, 1);

	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let Stale =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "Server")])
			.expect("polls");

	assert!(!Stale.Ready);

	assert!(
		Stale.Waiting[0].contains("digest mismatch"),
		"the refusal must name the mismatch, got: {:?}",
		Stale.Waiting
	);
}
