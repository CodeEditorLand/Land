//! # Tabular::Test::Descriptor::Support::Rows: a rows query returning one fixture object

pub fn Fn(_: &Path) -> Result<Vec<serde_json::Value>, String> {
	Ok(vec![serde_json::json!({ "ID": "Error/E1", "Code": "E1" })])
}

use std::path::Path;

use redb::TableHandle;
use Tabular::Record::Descriptor::{
	Key_Mode::DescriptorKey_Mode as Key_Mode,
	RecordDescriptor as Descriptor,
};

use crate::Support::{
	Consistent::Fn as Consistent,
	Count::Fn as Count,
	Eval::Fn as Eval,
	Fixture::Fn as Fixture,
	IDs::Fn as IDs,
};
