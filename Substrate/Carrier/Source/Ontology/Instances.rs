//! # Carrier::Ontology::Instances: TypeSchema and TypeInstance aliases
//!
//! ## Contract
//!
//! - `TypeSchema` is the canonical `Kind` schema trait: a type's schema is its
//!   `Kind` (typed slots + `Name` + `Validate` hook). `TypeSchemaRow` is the
//!   schema carrier payload (`SchemaFields::Struct { Name, Columns, Shape,
//!   Version }`).
//! - `TypeInstance<Subject: TypeSchema>` is a `Container` row instance of that
//!   schema; the default `TypeInstance` is the `TypeDescriptor` row.
//!   `TypeInstanceID` is the canonical `TypeID` identity of an instance.
//! - No parallel instance type exists: every instance is a `Container<Subject>`
//!   row.
//!
//! ## Limits
//!
//! - Aliases only; construction/validation live in `Descriptor` and
//!   `Validation`.

/// Canonical type schema: the `Kind` trait (typed slots + Name + Validate
/// hook).
pub use crate::Kind as TypeSchema;
/// Canonical schema carrier payload row.
pub use crate::SchemaFields::Struct as TypeSchemaRow;

/// Canonical typed instance of one schema: a `Container<Subject>` row.
pub type TypeInstance<Subject = super::Descriptor::TypeDescriptorKind> =
	crate::Container<Subject>;

/// Canonical instance identity: the `TypeID` identity space.
pub type TypeInstanceID = super::Identity::TypeID;
