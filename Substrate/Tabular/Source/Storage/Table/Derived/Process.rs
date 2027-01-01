//! # Tabular::Storage::Table::Derived::Process: derived ProcessSchema rows
//!
//! ## Contract
//! - `Const` holds one typed row per
//!   `Common::Surface::Schema::ProcessRow::Struct` derived by
//!   `DeriveTransport::Transport::Project::Process` and emitted by `Maintain
//!   Codegen Transport`; encoded by `LibraryStore::Derived::Codec`.
//! ## Limits
//! - Definition only; derivation/emission live in the transport generator
//!   owner.

/// One typed Process row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedProcess");

use redb::TableDefinition;
