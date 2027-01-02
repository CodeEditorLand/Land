//! # Tabular::Test::Open::Write_Creates_An_Absent_Store_And_Reopens_Existing_Rows: write creates an absent store and reopens existing rows

#[test]
fn Fn() {
	let At = Scratch("create-reopen");

	assert!(!At.is_file());

	let DB = Open::Access::Write::Fn(&At).expect("create store");

	assert!(At.is_file());

	{
		let Write = DB.begin_write().expect("begin write");

		{
			let mut Source = Write
				.open_table(Table::Structure::Record::Source::Const)
				.expect("open table");

			Source
				.insert("Element/File", b"{\"Path\":\"a.rs\"}".as_slice())
				.expect("insert row");
		}

		Write.commit().expect("commit");
	}

	drop(DB);

	assert_eq!(
		Open::Access::Write::Fn(&At)
			.expect("reopen store")
			.begin_read()
			.expect("begin read")
			.open_table(Table::Structure::Record::Source::Const)
			.expect("open table")
			.get("Element/File")
			.expect("get row")
			.expect("row exists")
			.value(),
		b"{\"Path\":\"a.rs\"}"
	);

	let _ = std::fs::remove_file(&At);
}

use redb::{ReadableDatabase, ReadableTable};
use Tabular::Storage::{Open, Table};

use crate::Support::Scratch::Fn as Scratch;
