//! # Tabular::Test::Descriptor::Support::Rows

pub fn Fn(_:&Path) -> Result<Vec<serde_json::Value>, String> {
	Ok(vec![serde_json::json!({ "Id": "Error/E1", "Code": "E1" })])
}

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Consistent::Fn as Consistent;
use crate::Support::Fixture::Fn as Fixture;
