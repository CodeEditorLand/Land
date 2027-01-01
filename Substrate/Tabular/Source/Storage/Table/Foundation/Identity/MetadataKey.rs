//! # Tabular::Storage::Table::Foundation::Identity::MetadataKey: MetadataKey

/// The key a single-projection database's own metadata record is stored under.
///
/// A reader must find the metadata before it knows anything else about the
/// file, so the key cannot be derived from the record it names.
pub const Const: &str = "Metadata";

use redb::TableDefinition;
