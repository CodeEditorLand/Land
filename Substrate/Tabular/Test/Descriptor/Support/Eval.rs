//! # Tabular::Test::Descriptor::Support::Eval

pub fn Fn(_:&Path, Key:&str) -> Result<Option<String>, String> {
	Ok(Some(format!("Error {Key} code=E1")))
}

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Consistent::Fn as Consistent;
use crate::Support::Fixture::Fn as Fixture;
