//! # Tabular::Test::Row::Parse_Preserves_Order_On_Inline_And_Parallel_Paths: parse preserves order on inline and parallel paths

#[test]
fn Fn() {
	assert_eq!(
		Row::Parse::Fn(
			vec![
				(String::from("b"), vec![2u8]),
				(String::from("a"), vec![1u8]),
				(String::from("c"), vec![3u8]),
			],
			|Key, Bytes| Ok(format!("{Key}:{}", Bytes[0]))
		)
		.expect("small parse"),
		vec!["b:2", "a:1", "c:3"]
	);

	let Expected: Vec<String> =
		(0..200).map(|Index| format!("{Index:03}:{}", Index as u8)).collect();

	assert_eq!(
		Row::Parse::Fn(
			{
				let Eliminated: Vec<(String, Vec<u8>)> = (0..200)
					.map(|Index| (format!("{Index:03}"), vec![Index as u8]))
					.collect();

				Eliminated
			},
			|Key, Bytes| Ok(format!("{Key}:{}", Bytes[0]))
		)
		.expect("large parse"),
		Expected
	);
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::{Item::SupportItemRow as Item, Scratch::Fn as Scratch};
