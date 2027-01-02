//! # Tabular::Test::Descriptor::Support::IDs: an ids query returning the fixture id `Error/E1`

pub fn Fn(_: &Path) -> Result<Vec<String>, String> {
	Ok(vec![String::from("Error/E1")])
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
	Rows::Fn as Rows,
};
