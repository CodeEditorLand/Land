//! # Tabular::Test::Table::Metadata_For_Is_Distinct_Per_Projection

use std::collections::BTreeSet;
use redb::TableHandle;
use Tabular::Storage::Table;

#[test]
fn Fn() {
	assert_eq!(Table::Metadata_For::Fn("errors"), "Metadata/errors");

	assert_eq!(Table::Metadata_For::Fn("routes"), "Metadata/routes");

	assert_ne!(Table::Metadata_For::Fn("errors"), Table::Metadata_For::Fn("routes"));

	assert_ne!(Table::Metadata_For::Fn("errors"), Table::Foundation::Identity::MetadataKey::Const);
}
