//! # Tabular::Test::Descriptor::Support::Consistent

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Fixture::Fn as Fixture;

pub fn Fn(_:&Path) -> Result<Vec<(String, String)>, String> {
	Ok(vec![(String::from("Error/E1"), String::from("bad code"))])
}
