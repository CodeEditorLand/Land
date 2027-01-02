//! # Tabular::Test::Row::Support::Item: the serializable row fixture for storage row tests

#[derive(Serialize)]
pub struct SupportItemRow {
	pub ID: String,

	pub N: u32,
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::Scratch::Fn as Scratch;
