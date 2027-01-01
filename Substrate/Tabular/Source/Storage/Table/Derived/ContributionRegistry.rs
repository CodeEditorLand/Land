//! # Tabular::Storage::Table::Derived::ContributionRegistry: contribution registry rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per contribution registry entry, keyed by
//!   `<Table>/<Index>` (commands, menus, keybindings, when-clauses,
//!   configurations, views and activations), encoded by
//!   `LibraryStore::Derived::Codec`.
//! - The runtime command gateway (`ContributionRegistry.rs`) keeps only the
//!   folded routed/relay/argument-bearing command rows; every full row lives
//!   here.
//!
//! ## Limits
//!
//! - Definition only; the row shape and projection live in Rest's
//!   `Fact::Upstream::Contribution::Projection`.

/// One typed contribution registry row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedContributionRegistry");

use redb::TableDefinition;
