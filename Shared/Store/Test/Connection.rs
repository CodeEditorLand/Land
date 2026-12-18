//! # Store::Connection test: reducer-to-reducer edges are rows

use std::path::PathBuf;

use Store::Connection;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-connection-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}

fn Row(Id:&str, From:&str, To:&str, Kind:&str, Order:u32) -> Connection::Type {
	Connection::Type {
		Id: Id.to_string(),
		From: From.to_string(),
		To: To.to_string(),
		Kind: Kind.to_string(),
		Order,
	}
}

#[test]
fn edges_returns_outgoing_edges_in_order() {
	let At = Scratch("edges");

	Connection::Write(
		&At,
		&[
			Row("B", "Tree::Derive", "Keys::Collect", "After", 2),
			Row("A", "Tree::Derive", "Check::Run", "After", 1),
			Row("Other", "Cascade::Run", "Check::Run", "Compose", 1),
		],
	)
	.expect("write connections");

	let Edges = Connection::Edges(&At, "Tree::Derive").expect("edges");

	let Ids:Vec<&str> = Edges.iter().map(|Each| Each.Id.as_str()).collect();

	assert_eq!(Ids, vec!["A", "B"]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_self_edge_is_refused() {
	let At = Scratch("self");

	assert!(
		Connection::Write(
			&At,
			&[Row("Loop", "Tree::Derive", "Tree::Derive", "Compose", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_bad_kind_is_refused() {
	let At = Scratch("kind");

	assert!(
		Connection::Write(
			&At,
			&[Row("Bad", "Tree::Derive", "Keys::Collect", "Calls", 1)]
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&At);
}
