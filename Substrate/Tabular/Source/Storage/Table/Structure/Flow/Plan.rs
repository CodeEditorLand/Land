//! # Tabular::Storage::Table::Structure::Flow::Plan: Plan

use redb::TableDefinition;

/// A derivation plan: id, schema, revision, text, digest, derivation.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Plan");
