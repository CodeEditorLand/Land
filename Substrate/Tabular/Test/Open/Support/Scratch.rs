//! # Tabular::Test::Open::Support::Scratch: scratch

pub fn Fn(Name: &str) -> std::path::PathBuf {
	TestSupport::Scratch::File::Fn("TabularOpen", Name, "redb")
}

use redb::{ReadableDatabase, ReadableTable};
use Tabular::Storage::{Open, Table};
