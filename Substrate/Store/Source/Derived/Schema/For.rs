//! # LibraryStore::Derived::Schema::For: the declared schema of one derived kind
//!
//! ## Contract
//!
//! - `Fn(<Kind>) -> &'static Declaration::Type` MUST return the registry
//!   declaration for the kind; the registry is closed and covers every
//!   `Kind::Enum`, guarded by
//!   `Derived::Test::schema_registry_covers_every_kind`.
//!
//! ## Limits
//!
//! - Read-only lookup; declarations live in `Derived::Schema::All`.

/// The declared schema of one derived kind.
pub fn Fn(Kind:Kind::Enum) -> &'static Declaration::Type {

	All::Fn()
		.iter()
		.find(|Each| Each.Kind == Kind)
		.expect("every derived kind declares a schema")
}

use super::All;

use crate::Derived::{Kind, Schema::Declaration};
