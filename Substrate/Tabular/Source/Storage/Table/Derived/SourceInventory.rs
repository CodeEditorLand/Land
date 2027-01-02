//! # Tabular::Storage::Table::Derived::SourceInventory: derived source-inventory rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed SourceInventory row keyed `File/<Path>`,
//!   `Module/<Path>#<Name>`, `Declaration/<TypeID>` or `Test/<Path>#<Name>`,
//!   encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definitions only; files, modules, declarations and tests are derived and
//!   published by `Maintain.SourceInventory`.

/// One typed source-inventory row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedSourceInventory");

use redb::TableDefinition;
