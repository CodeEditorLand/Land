//! # Hosted::ExtensionManifest::Section::Section_Entries: project one contributes section into typed entry rows

/// Project one contributes section value into typed section entry rows. Arrays
/// yield one row per element, object-grouped sections one row per group key and
/// scalar sections one row, so the row count always equals
/// `Section_Count(Value)`.
pub fn Fn(
	Section: &str,

	Value: &Value,

	Out: &mut Vec<SectionEntryRow>,
) {
	match Value {
		Value::Array(Items) => {
			for (Index, Entry) in Items.iter().enumerate() {
				Out.push(SectionEntryRow {
					Section: Section.to_string(),

					Group: String::new(),

					Index: Index as u32,

					ID: Entry_ID(Entry),

					Value: Entry.clone(),
				});
			}
		},

		Value::Object(Entries) => {
			let mut Keys: Vec<&String> = Entries.keys().collect();

			Keys.sort();

			for (Index, Group) in Keys.iter().enumerate() {
				let Entry = &Entries[*Group];

				Out.push(SectionEntryRow {
					Section: Section.to_string(),

					Group: (*Group).clone(),

					Index: Index as u32,

					ID: Entry_ID(Entry),

					Value: Entry.clone(),
				});
			}
		},

		_ => {
			Out.push(SectionEntryRow {
				Section: Section.to_string(),

				Group: String::new(),

				Index: 0,

				ID: Entry_ID(Value),

				Value: Value.clone(),
			});
		},
	}
}

use serde_json::Value;

use super::super::Raw::Entry_ID::Fn as Entry_ID;
use super::super::Row::SectionEntryRow::Struct as SectionEntryRow;
