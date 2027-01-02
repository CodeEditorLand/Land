//! # Tabular::Test::Descriptor::Key_Mode_Exposes_Three_Distinct_Copyable_Variants: key mode exposes three distinct copyable variants

#[test]
fn Fn() {
	let Full_Mode = Key_Mode::Full;

	let Summary_Mode = Key_Mode::Summary;

	let No_Keys = Key_Mode::None;

	assert_ne!(Full_Mode, Summary_Mode);

	assert_ne!(Summary_Mode, No_Keys);

	assert_ne!(Full_Mode, No_Keys);

	let Copied = Full_Mode;

	assert_eq!(Full_Mode, Copied);

	assert!(format!("{Full_Mode:?}").contains("Full"));

	assert!(format!("{Summary_Mode:?}").contains("Summary"));

	assert!(format!("{No_Keys:?}").contains("None"));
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
	Rows::Fn as Rows,
};
