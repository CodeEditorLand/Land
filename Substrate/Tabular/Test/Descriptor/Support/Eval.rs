//! # Tabular::Test::Descriptor::Support::Eval: an eval query returning a formatted fixture string for the key

pub fn Fn(_: &Path, Key: &str) -> Result<Option<String>, String> {
	Ok(Some(format!("Error {Key} code=E1")))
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
	Fixture::Fn as Fixture,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
