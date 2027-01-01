//! # LibraryStore::Derived::Schema::For: the declared schema of one derived kind
//!
//! ## Contract
//!
//! - `Fn(<Kind>) -> &'static Declaration::SchemaDeclaration` MUST return the
//!   registry declaration for the kind in constant time through the kind's enum
//!   index, falling back to the declaration scan when an order ever disagrees;
//!   the registry is closed and covers every `Kind::DerivedKindEnum`, guarded
//!   by `Derived::Test::schema_registry_covers_every_kind`.
//!
//! ## Limits
//!
//! - Read-only lookup; declarations live in `Derived::Schema::All`.

/// The declared schema of one derived kind.
pub fn Fn(
	Kind: Kind::DerivedKindEnum,
) -> &'static Declaration::SchemaDeclaration {
	let Declarations = All::Fn();

	if let Some(Found) = Declarations.get(Kind as usize) {
		if Found.Kind == Kind {
			return Found;
		}
	}

	Declarations
		.iter()
		.find(|Each| Each.Kind == Kind)
		.expect("every derived kind declares a schema")
}

use super::All;
use crate::Derived::{Kind, Schema::Declaration};
