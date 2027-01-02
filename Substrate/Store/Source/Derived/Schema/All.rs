//! # LibraryStore::Derived::Schema::All: every derived kind's declared schema
//!
//! ## Contract
//!
//! - Fn returns one declaration for every Kind::DerivedKindEnum, in stable kind
//!   order, generated from the single authored row list in
//!   Tabular::Storage::Table::Derived::Declarations; the column sets and order
//!   are the producers' declared contract.
//! - Each declaration carries version 2 with a registered 1 -> 2 canonical-slot
//!   migration step generated from the same row; canonical slot columns are
//!   accepted for every kind through Derived::Slot::Is_Declared.
//! - Slot_Set(Kind) returns the canonical Container slot set declared on the
//!   kind's generated descriptor row; Declaration::Slot_Descriptors filters its
//!   descriptors through that set.
//!
//! ## Limits
//!
//! - Lookup/lookup wrappers only; declarations live in Kind::Table and row
//!   validation in Derived::Schema::Declaration.

/// The closed canonical Container slot set one derived kind binds.
pub fn Slot_Set(Kind: Kind::DerivedKindEnum) -> &'static [Carrier::Slot::Enum] {
	crate::Derived::Kind::Table::Rows
		.iter()
		.find(|Each| Each.Kind == Kind)
		.map(|Each| Each.Slots)
		.unwrap_or(&[])
}

/// Every declared derived schema, in Kind::All order.
pub fn Fn() -> &'static [Declaration::SchemaDeclaration] {
	crate::Derived::Kind::Table::Declarations
}

use super::Declaration;
use crate::Derived::Kind;
