//! # Tabular::Record::Descriptor::Key_Mode: Key_Mode

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// One key per row (the default).
	Full,

	/// One key per table: `<Count>@<digest12>` over the sorted row keys.
	Summary,

	/// No keys.
	None,
}

use std::path::Path;

use redb::TableDefinition;
