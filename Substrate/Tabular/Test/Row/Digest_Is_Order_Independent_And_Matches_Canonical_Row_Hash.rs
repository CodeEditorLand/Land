//! # Tabular::Test::Row::Digest_Is_Order_Independent_And_Matches_Canonical_Row_Hash: digest is order independent and matches canonical row hash

#[test]
fn Fn() {
	let First = vec![
		Item { ID: String::from("b"), N: 2 },
		Item { ID: String::from("a"), N: 1 },
	];

	let Second = vec![
		Item { ID: String::from("a"), N: 1 },
		Item { ID: String::from("b"), N: 2 },
	];

	let One =
		Row::Digest::Fn(&First, |Each| Each.ID.clone()).expect("digest first");

	assert_eq!(
		One,
		Row::Digest::Fn(&Second, |Each| Each.ID.clone())
			.expect("digest second")
	);

	assert_eq!(One.len(), 64);

	assert!(
		One.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);

	assert_eq!(
		One,
		Kernel::Identity::DigestRows::Fn(vec![
			(
				String::from("a"),
				serde_json::to_vec(&Second[0]).expect("encode a")
			),
			(
				String::from("b"),
				serde_json::to_vec(&Second[1]).expect("encode b")
			),
		])
	);

	assert_ne!(
		One,
		Row::Digest::Fn(
			&vec![
				Item { ID: String::from("b"), N: 2 },
				Item { ID: String::from("a"), N: 9 },
			],
			|Each| Each.ID.clone()
		)
		.expect("digest changed")
	);
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::{Item::SupportItemRow as Item, Scratch::Fn as Scratch};
