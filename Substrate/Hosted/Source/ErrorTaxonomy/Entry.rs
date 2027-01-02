//! # Hosted::ErrorTaxonomy::Entry: one authored error-taxonomy row
//!
//! ## Contract
//!
//! - `Struct` is the authored taxonomy row: stable `Code`, Rust `Variant`,
//!   legacy `Error_Common::Enum` origin and conversion fields, `Shape`, payload
//!   `Fields`, legacy TS tag, `Category`, `Severity`, message template and
//!   gRPC/HTTP/Tauri/RPC codes.
//! - `Into_Container`, `NLS_Key`, `Default_Template`, `Field_Names`,
//!   `Render_Default`, `Telemetry_Event` and `Log_Tag` are its method leaves;
//!   `Table::Const` is the one authored table; `Kind`, `Container` and `Notice`
//!   are its Carrier row identity.
//!
//! ## Limits
//!
//! - A read-only authored row; lookup, rendering and wire mappings live in the
//!   sibling category modules.

/// One authored row of the taxonomy.
#[derive(Clone, Copy, Debug)]
pub struct Struct {
	/// Stable dotted code, e.g. `common.filesystem.not-found`.
	pub Code: &'static str,

	/// Generated Rust enum variant name, e.g. `FileSystemNotFound`.
	pub Variant: &'static str,

	/// `Error_Common::Enum` variant that converts into this code; empty when
	/// the code is boundary-only and has no direct legacy origin.
	pub From_Enum: &'static str,

	/// `Error_Common::Enum` variant this code converts back to.
	pub To_Enum: &'static str,

	/// Payload shape of the `To_Enum` variant.
	pub Shape: Shape,

	/// Named payload fields of the `To_Enum` variant (empty for tuple
	/// variants).
	pub Fields: &'static [&'static str],

	/// Legacy TS tagged `type` literal, empty when there is none.
	pub Legacy: &'static str,

	/// Coarse error family.
	pub Category: Category,

	/// Severity of the error.
	pub Severity: Severity,

	/// Message template with `{Placeholder}` names.
	pub Message: &'static str,

	/// Numeric gRPC status code.
	pub gRPC: u32,

	/// Canonical gRPC status name.
	pub gRPC_Name: &'static str,

	/// HTTP status code.
	pub HTTP: u16,

	/// Tauri invoke error code.
	pub Tauri: &'static str,

	/// RPC error-frame code.
	pub RPC: &'static str,
}

pub mod Container;

pub mod Default_Template;

pub mod Field_Names;

pub mod Into_Container;

pub mod Kind;

pub mod Log_Tag;

pub mod NLS_Key;

pub mod Notice;

pub mod Render_Default;

pub mod Table;

pub mod Telemetry_Event;

use super::Vocabulary::Category::Enum as Category;
use super::Vocabulary::Severity::Enum as Severity;
use super::Vocabulary::Shape::Enum as Shape;
