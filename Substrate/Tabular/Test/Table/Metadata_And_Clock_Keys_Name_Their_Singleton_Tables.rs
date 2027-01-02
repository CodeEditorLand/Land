//! # Tabular::Test::Table::Metadata_And_Clock_Keys_Name_Their_Singleton_Tables: metadata and clock keys name their singleton tables

#[test]
fn Fn() {
	assert_eq!(Table::Foundation::Identity::MetadataKey::Const, "Metadata");

	assert_eq!(Table::Foundation::Identity::ClockKey::Const, "Clock");

	assert_eq!(
		Table::Foundation::Identity::Metadata::Const.name(),
		Table::Foundation::Identity::MetadataKey::Const
	);

	assert_eq!(
		Table::Foundation::Identity::Clock::Const.name(),
		Table::Foundation::Identity::ClockKey::Const
	);
}

use redb::TableHandle;
use Tabular::Storage::Table;
