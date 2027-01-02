//! # Tabular::Test::Descriptor::Support::Count: a count query returning one

pub fn Fn(_: &Path) -> Result<usize, String> { Ok(1) }

use std::path::Path;

use redb::TableHandle;
use Tabular::Record::Descriptor::{
	Key_Mode::DescriptorKey_Mode as Key_Mode,
	RecordDescriptor as Descriptor,
};

use crate::Support::{
	Consistent::Fn as Consistent,
	Eval::Fn as Eval,
	Fixture::Fn as Fixture,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
