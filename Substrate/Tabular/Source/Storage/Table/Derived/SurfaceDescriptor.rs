//! # Tabular::Storage::Table::Derived::SurfaceDescriptor: the canonical SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per `Common::Surface::Descriptor::Struct`
//!   derived by `DeriveTransport::Transport::Project::SurfaceDescriptor` and
//!   emitted by `Maintain Codegen Transport`, keyed by `<SurfaceKind>:<Shape>.<Member>`
//!   plus one `Summary` measurement row; encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; derivation and emission live in the transport generator
//!   owner and row validation lives in `Common::Surface::Validate`.

/// One typed SurfaceDescriptor row.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedSurfaceDescriptor");

use redb::TableDefinition;
