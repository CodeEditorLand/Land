//! # Tabular::Storage::Table::Derived: the typed derived-knowledge tables
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; the key is the row's semantic identity and the value is
//!   the versioned compact binary row owned by `LibraryStore::Derived`.
//! - The 21 table modules are generated from the single authored row list in
//!   `Declarations::Define_Derived_Kind_Table!`; no per-kind file or parallel
//!   table list exists.
//! - Values MUST NOT be JSON: the only encoder and decoder is
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definitions only; the row codec, validation, metadata and BBTreeMap views
//!   live in `LibraryStore::Derived`.

pub mod Declarations;

macro_rules! Table_Rows {
	(
		$(
			$Variant:ident {
				Doc: $Doc:literal,
				Name: $_Name:literal,
				Table: $Table:literal,
				$($Rest:tt)*
			}
		),* $(,)?
	) => {
		$(
			#[doc = $Doc]
			pub mod $Variant {
				/// One typed derived table.
				pub const Const: redb::TableDefinition<'static, &'static str, &'static [u8]> =
					redb::TableDefinition::new($Table);
			}
		)*
	};
}

crate::Define_Derived_Kind_Table!(Table_Rows);
