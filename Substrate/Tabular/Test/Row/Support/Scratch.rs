//! # Tabular::Test::Row::Support::Scratch: scratch

pub fn Fn(Name: &str) -> std::path::PathBuf {
	TestSupport::Scratch::File::Fn("TabularRow", Name, "redb")
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::Item::SupportItemRow as Item;
