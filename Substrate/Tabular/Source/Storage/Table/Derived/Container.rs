//! # Tabular::Storage::Table::Derived::Container: the canonical Container rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed Container row per
//!   `Carrier::Container<SurfaceKind>` (SurfaceDescriptor) derived by
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor` and emitted by
//!   `Maintain Codegen Transport`, keyed by `<SurfaceKind>:<Shape>.<Member>`
//!   plus one `Summary` measurement row; encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; derivation and emission live in the transport generator
//!   owner and row validation lives in `Common::Surface::Validate`.

/// One typed Container row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedContainer");

use redb::TableDefinition;
