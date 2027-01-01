//! # Tabular::Record::Descriptor::Key_Mode: Key_Mode

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptorKey_Mode {

	/// One key per row (the default).
	Full,

	/// One key per table: `<Count>@<digest12>` over the sorted row keys.
	Summary,

	/// No keys.
	None,
}

impl DescriptorKey_Mode {

	/// Canonical key mode label.
	pub const fn As_Str(self) -> &'static str {
		match self {
			DescriptorKey_Mode::Full => "Full",

			DescriptorKey_Mode::Summary => "Summary",

			DescriptorKey_Mode::None => "None",
		}
	}
}

use std::path::Path;

use redb::TableDefinition;
