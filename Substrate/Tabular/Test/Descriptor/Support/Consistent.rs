//! # Tabular::Test::Descriptor::Support::Consistent

pub fn Fn(_:&Path) -> Result<Vec<(String, String)>, String> {

	Ok(vec![(String::from("Error/E1"), String::from("bad code"))])
}

use std::path::Path;

use redb::TableHandle;

use Tabular::Record::Descriptor::{
	Key_Mode::Enum as Key_Mode,
	Struct as Descriptor,
};

use crate::Support::{
	Count::Fn as Count,
	Eval::Fn as Eval,
	Fixture::Fn as Fixture,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
