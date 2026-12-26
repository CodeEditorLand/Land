//! # Tabular::Test::Row::Support::Scratch

pub fn Fn(Name:&str) -> std::path::PathBuf {

	let At = std::env::temp_dir()
		.join(format!("TabularRow-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

use redb::{ReadableDatabase, ReadableTable};

use serde::Serialize;

use Tabular::Storage::{Open, Row, Table};

use crate::Support::Item::Struct as Item;
