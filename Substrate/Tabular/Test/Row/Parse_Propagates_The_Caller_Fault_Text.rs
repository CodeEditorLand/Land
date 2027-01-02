//! # Tabular::Test::Row::Parse_Propagates_The_Caller_Fault_Text: parse propagates the caller fault text

#[test]
fn Fn() {
	let Fault = Row::Parse::Fn(
		vec![(String::from("ok"), vec![1u8]), (String::from("bad"), vec![2u8])],
		|Key, _| {
			if Key == "bad" {
				Err(format!("row {Key} is unreadable"))
			} else {
				Ok(Key.to_string())
			}
		},
	)
	.expect_err("bad row must error");

	assert!(Fault.contains("row bad is unreadable"), "got: {Fault}");

	let Fault = Row::Parse::Fn(
		{
			let Eliminated: Vec<(String, Vec<u8>)> = (0..200)
				.map(|Index| (format!("{Index:03}"), vec![Index as u8]))
				.collect();

			Eliminated
		},
		|Key, _| {
			if Key == "150" {
				Err(String::from("parallel row failed"))
			} else {
				Ok(Key.to_string())
			}
		},
	)
	.expect_err("parallel bad row must error");

	assert!(Fault.contains("parallel row failed"), "got: {Fault}");
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::{Item::SupportItemRow as Item, Scratch::Fn as Scratch};
