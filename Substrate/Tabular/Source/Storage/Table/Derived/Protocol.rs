//! # Tabular::Storage::Table::Derived::Protocol: Mountain/Vine RPC protocol rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per ExtHostRPC handler, method, dispatch,
//!   gap and summary row derived from `Upstream.VSCodeProtocol`, keyed by
//!   `<RowKind>/<Surface>` (and `Summary`) and encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row derivation and projection emission live in
//!   `Maintain.Codegen.Protocol`.

/// One typed RPC protocol row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedProtocol");

use redb::TableDefinition;
