//! # Tabular::Test::Open::Support::Scratch: a scratch redb file path for storage open tests

pub fn Fn(Name: &str) -> std::path::PathBuf {
	TestSupport::Scratch::File::Fn("TabularOpen", Name, "redb")
}

use redb::{ReadableDatabase, ReadableTable};
use Tabular::Storage::{Open, Table};
