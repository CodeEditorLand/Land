//! # Tabular::Test::Open::Read_Sees_Committed_Rows: read sees committed rows

#[test]
fn Fn() {
	let At = Scratch("read");

	let DB = Open::Access::Write::Fn(&At).expect("create store");

	{
		let Write = DB.begin_write().expect("begin write");

		{
			let mut Route = Write
				.open_table(Table::Structure::Record::Route::Const)
				.expect("open table");

			Route.insert("main", b"{}".as_slice()).expect("insert row");
		}

		Write.commit().expect("commit");
	}

	drop(DB);

	assert_eq!(
		Open::Access::Read::Fn(&At)
			.expect("open read-only")
			.begin_read()
			.expect("begin read")
			.open_table(Table::Structure::Record::Route::Const)
			.expect("open table")
			.get("main")
			.expect("get row")
			.expect("row exists")
			.value(),
		b"{}"
	);

	let _ = std::fs::remove_file(&At);
}

use redb::{ReadableDatabase, ReadableTable};
use Tabular::Storage::{Open, Table};

use crate::Support::Scratch::Fn as Scratch;
