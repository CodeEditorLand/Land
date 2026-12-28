//! # Tabular::Test::Descriptor::Support::Count

pub fn Fn(_:&Path) -> Result<usize, String> { Ok(1) }

use std::path::Path;

use redb::TableHandle;

use Tabular::Record::Descriptor::{
	Key_Mode::Enum as Key_Mode,
	Struct as Descriptor,
};

use crate::Support::{
	Consistent::Fn as Consistent,
	Eval::Fn as Eval,
	Fixture::Fn as Fixture,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
