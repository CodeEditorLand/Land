//! # Store::Cascade test: the cascade follows Connection Before and Compose edges

use std::path::PathBuf;

use Store::{Cascade, Connection};

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-cascade-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

fn Reducer_Row(Id:&str, Kind:&str, Writes:&[&str]) -> Store::Reducer::Type {
	Store::Reducer::Type {
		Id:Id.to_string(),

		Element:"Store".to_string(),

		Kind:Kind.to_string(),

		Lifecycle:String::new(),

		Reads:vec![],

		Writes:Writes.iter().map(|Each| Each.to_string()).collect(),
	}
}

fn Seed(At:&std::path::Path) {
	Store::Reducer::Write(
		At,
		&[
			Reducer_Row("Tree::Derive", "Reduce", &["Tree"]),
			Reducer_Row("Keys::Collect", "Derive", &["Keys"]),
		],
	)
	.expect("write reducers");
}

fn Edge(Id:&str, From:&str, To:&str, Kind:&str) -> Connection::Type {
	Connection::Type {
		Id:Id.to_string(),

		From:From.to_string(),

		To:To.to_string(),

		Kind:Kind.to_string(),

		Order:1,
	}
}

#[test]
fn a_compose_edge_runs_its_target_in_the_step() {
	let At = Scratch("compose");

	Seed(&At);

	Connection::Write(
		&At,
		&[Edge("C", "Tree::Derive", "Keys::Collect", "Compose")],
	)
	.expect("write connection");

	Cascade::Run(&At).expect("cascade");

	let Keys = Store::Keys::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Compose target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_before_edge_runs_its_target_before_the_step() {
	let At = Scratch("before");

	Seed(&At);

	Connection::Write(
		&At,
		&[Edge("B", "Tree::Derive", "Keys::Collect", "Before")],
	)
	.expect("write connection");

	Cascade::Run(&At).expect("cascade");

	let Keys = Store::Keys::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the Before target ran");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_failing_compose_edge_fails_the_step() {
	let At = Scratch("fail");

	Seed(&At);

	Connection::Write(
		&At,
		&[Edge("F", "Tree::Derive", "Nope::Run", "Compose")],
	)
	.expect("write connection");

	let Err(Why) = Cascade::Run(&At) else {
		panic!("a failing edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let _ = std::fs::remove_file(&At);
}
