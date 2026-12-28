//! # Tabular::Test::Descriptor::Support::IDs

pub fn Fn(_:&Path) -> Result<Vec<String>, String> {

	Ok(vec![String::from("Error/E1")])
}

use std::path::Path;

use redb::TableHandle;

use Tabular::Record::Descriptor::{
	Key_Mode::Enum as Key_Mode,
	Struct as Descriptor,
};

use crate::Support::{
	Consistent::Fn as Consistent,
	Count::Fn as Count,
	Eval::Fn as Eval,
	Fixture::Fn as Fixture,
	Rows::Fn as Rows,
};
