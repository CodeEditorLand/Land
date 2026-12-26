//! # Tabular::Test::Open::Support::Scratch

pub fn Fn(Name:&str) -> std::path::PathBuf {

	let At = std::env::temp_dir()
		.join(format!("TabularOpen-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

use redb::{ReadableDatabase, ReadableTable};

use Tabular::Storage::{Open, Table};
