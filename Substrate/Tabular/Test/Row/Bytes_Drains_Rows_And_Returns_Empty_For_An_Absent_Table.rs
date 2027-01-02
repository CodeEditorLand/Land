//! # Tabular::Test::Row::Bytes_Drains_Rows_And_Returns_Empty_For_An_Absent_Table: bytes drains rows and returns empty for an absent table

#[test]
fn Fn() {
	let At = Scratch("bytes");

	let DB = Open::Access::Write::Fn(&At).expect("create store");

	{
		let Write = DB.begin_write().expect("begin write");

		{
			let mut Source = Write
				.open_table(Table::Structure::Record::Source::Const)
				.expect("open table");

			Source.insert("c", b"{\"n\":3}".as_slice()).expect("insert c");

			Source.insert("a", b"{\"n\":1}".as_slice()).expect("insert a");

			Source.insert("b", b"{\"n\":2}".as_slice()).expect("insert b");
		}

		Write.commit().expect("commit");
	}

	drop(DB);

	let DB = Open::Access::Read::Fn(&At).expect("open read-only");

	let Read = DB.begin_read().expect("begin read");

	assert_eq!(
		Row::Bytes::Fn(&Read, Table::Structure::Record::Source::Const)
			.expect("read rows"),
		vec![
			(String::from("a"), b"{\"n\":1}".to_vec()),
			(String::from("b"), b"{\"n\":2}".to_vec()),
			(String::from("c"), b"{\"n\":3}".to_vec()),
		]
	);

	assert!(
		Row::Bytes::Fn(&Read, Table::Structure::Record::Route::Const)
			.unwrap()
			.is_empty()
	);

	let _ = std::fs::remove_file(&At);
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::{Item::SupportItemRow as Item, Scratch::Fn as Scratch};
