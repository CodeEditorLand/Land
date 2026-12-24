//! # Tabular::Test::Descriptor::Key_Mode_Exposes_Three_Distinct_Copyable_Variants

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Consistent::Fn as Consistent;
use crate::Support::Fixture::Fn as Fixture;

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
