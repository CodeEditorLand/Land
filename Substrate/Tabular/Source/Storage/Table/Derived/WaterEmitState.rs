//! # Tabular::Storage::Table::Derived::WaterEmitState: Water Emit emitted-file state rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per file the Water Emit generators last
//!   emitted into one Element generated tree, keyed by `<Tree>/<File>` and
//!   encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row shape and the incremental stale-file cleanup
//!   live in the Water `Emit` crate.

/// One typed Water Emit emitted-file state row.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedWaterEmitState");

use redb::TableDefinition;
