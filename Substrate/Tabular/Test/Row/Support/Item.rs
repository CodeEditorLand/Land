//! # Tabular::Test::Row::Support::Item

use redb::{ReadableDatabase, ReadableTable};
use serde::Serialize;
use Tabular::Storage::{Open, Row, Table};

use crate::Support::Scratch::Fn as Scratch;

#[derive(Serialize)]
pub struct Struct {
	pub ID:String,

	pub N:u32,
}
