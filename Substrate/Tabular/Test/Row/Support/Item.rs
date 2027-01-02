//! # Tabular::Test::Row::Support::Item: item

#[derive(Serialize)]
pub struct SupportItemRow {
	pub ID: String,

	pub N: u32,
}

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::Scratch::Fn as Scratch;
