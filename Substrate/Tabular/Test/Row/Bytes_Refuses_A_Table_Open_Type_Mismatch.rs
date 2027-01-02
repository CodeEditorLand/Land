//! # Tabular::Test::Row::Bytes_Refuses_A_Table_Open_Type_Mismatch: bytes refuses a table open type mismatch

#[test]
fn Fn() {
	let At = Scratch("mismatch");

	const Odd: redb::TableDefinition<'static, &'static str, u64> =
		redb::TableDefinition::new("Metadata");

	let DB = Open::Access::Write::Fn(&At).expect("create store");

	{
		let Write = DB.begin_write().expect("begin write");

		{
			let mut Table = Write.open_table(Odd).expect("open odd table");

			Table.insert("k", 1u64).expect("insert odd row");
		}

		Write.commit().expect("commit");
	}

	drop(DB);

	assert!(
		!Row::Bytes::Fn(
			&Open::Access::Read::Fn(&At)
				.expect("open read-only")
				.begin_read()
				.expect("begin read"),
			Table::Foundation::Identity::Metadata::Const
		)
		.expect_err("type mismatch")
		.is_empty()
	);

	let _ = std::fs::remove_file(&At);
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::{Item::SupportItemRow as Item, Scratch::Fn as Scratch};
