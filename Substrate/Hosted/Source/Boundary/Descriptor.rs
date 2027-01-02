//! # Hosted::Boundary::Descriptor: opt-in JSON crossing helpers over canonical Carrier::Boundary
//!
//! ## Contract
//!
//! - The one opt-in crossing descriptor row is `Carrier::Boundary =
//!   Container<BoundarySubject>` with `Carrier::BoundaryFields::Struct { Kind,
//!   Trust, Encoding, ErrorTaxonomy, Isolation, Cancellation, Versioning }` and
//!   closed `Carrier::BoundaryKind::Enum`; Hosted defines no parallel Boundary
//!   Kind or body row.
//! - `BoundaryDescriptor = Carrier::Boundary` and `BoundaryNotice =
//!   Carrier::Notice<BoundarySubject>` are the canonical aliases used by the
//!   strict JSON boundary runtime.
//! - `Json(Name)` builds one opt-in Serialization boundary row whose Encoding
//!   is `JSON`, Trust is `Hosted::Boundary`, ErrorTaxonomy is
//!   `Hosted::ErrorTaxonomy`, Isolation is `InProcess`, Cancellation is
//!   `Hosted::Time::Scope::Scope` and Versioning is `1`.
//! - `Decode`, `Encode`, `Check`, `Check_Text` and `Record` accept one
//!   canonical Boundary row plus the runtime `BoundaryLimit`/allowed-field
//!   mechanism parameters and delegate to the shared `Boundary::{Decode,
//!   Encode, Check, Record}` leaves. Limits and allowed fields are operational
//!   mechanism configuration, not Container fields.
//! - Only an `Encoding` of `JSON` (ASCII case-insensitive) is executable; any
//!   other encoding returns a typed `InvalidType` boundary error.
//! - `Validate_Json` refuses a boundary whose Encoding is not `JSON` or whose
//!   Trust/Encoding text is empty.
//!
//! ## Limits
//!
//! - The descriptor row is an in-memory typed value; persistence and generated
//!   projections stay with Store::Derived and Maintain.
//! - Non-JSON crossings stay declarative only; this runtime never encodes or
//!   decodes them.

/// Canonical opt-in crossing descriptor row (owned by
/// `Carrier::ContainerBoundary`).
pub type BoundaryDescriptor = Carrier::ContainerBoundary;

/// Canonical Item-role alias for one boundary crossing descriptor.
pub type BoundaryNotice = Carrier::Notice<Carrier::ContainerBoundaryKind>;

/// Builds one opt-in JSON Serialization boundary descriptor row.
pub fn Json(Name: impl Into<String>) -> BoundaryDescriptor {
	let Name = Name.into();

	Carrier::ContainerBoundary::From_Body(
		format!("Boundary/{Name}"),
		Carrier::BoundaryRowFields::Struct {
			Name,
			Kind: String::from("Serialization"),
			Direction: String::from("InProcess"),
			Protocol: String::from("Hosted::Boundary"),
			Endpoint: String::from("Hosted::Time::Scope::Scope"),
			Codec: String::from("JSON"),
			Owner: String::from("Hosted::Boundary"),
		},
	)
}

/// Validates that one boundary descriptor is executable by the strict JSON
/// runtime.
pub fn Validate_Json(Boundary: &BoundaryDescriptor) -> Result<(), String> {
	if Boundary.Body.Owner.trim().is_empty() {
		return Err(String::from("boundary: owner must not be empty"));
	}

	if !Boundary.Body.Codec.eq_ignore_ascii_case("JSON") {
		return Err(format!(
			"boundary: encoding `{}` is not executable by the JSON runtime",
			Boundary.Body.Codec
		));
	}

	Ok(())
}

/// Refuses an encoding the strict JSON runtime cannot execute.
fn Require_JSON(
	Boundary: &BoundaryDescriptor,
) -> Result<(), super::Error::BoundaryError> {
	if !Boundary.Body.Codec.eq_ignore_ascii_case("JSON") {
		return Err(super::Error::BoundaryError::New(
			super::Error::ErrorCode::InvalidType,
			"$",
			format!(
				"boundary encoding `{}` is not executable by the JSON runtime",
				Boundary.Body.Codec
			),
		));
	}

	Ok(())
}

/// Decodes and validates JSON text through one opt-in boundary descriptor.
pub fn Decode(
	Boundary: &BoundaryDescriptor,

	Text: &str,

	Limit: &super::Limit::BoundaryLimit,
) -> Result<serde_json::Value, super::Error::BoundaryError> {
	Require_JSON(Boundary)?;

	super::Decode::Fn(Text, Limit)
}

/// Validates and encodes one JSON value through one opt-in boundary descriptor.
pub fn Encode(
	Boundary: &BoundaryDescriptor,

	Value: &serde_json::Value,

	Limit: &super::Limit::BoundaryLimit,
) -> Result<String, super::Error::BoundaryError> {
	Require_JSON(Boundary)?;

	super::Encode::Fn(Value, Limit)
}

/// Validates one parsed JSON value through one opt-in boundary descriptor.
pub fn Check(
	Boundary: &BoundaryDescriptor,

	Value: &serde_json::Value,

	Limit: &super::Limit::BoundaryLimit,
) -> Result<(), super::Error::BoundaryError> {
	Require_JSON(Boundary)?;

	super::Check::Fn(Value, Limit)
}

/// Validates only the JSON text size through one opt-in boundary descriptor.
pub fn Check_Text(
	Boundary: &BoundaryDescriptor,

	Text: &str,

	Limit: &super::Limit::BoundaryLimit,
) -> Result<(), super::Error::BoundaryError> {
	Require_JSON(Boundary)?;

	super::Check::Text(Text, Limit)
}

/// Validates one JSON object against one opt-in boundary descriptor, allowed
/// fields and policy.
pub fn Record<'a>(
	Boundary: &BoundaryDescriptor,

	Value: &'a serde_json::Value,

	Path: &str,

	Allowed: Option<&[&str]>,

	Limit: &super::Limit::BoundaryLimit,
) -> Result<
	&'a serde_json::Map<String, serde_json::Value>,
	super::Error::BoundaryError,
> {
	Require_JSON(Boundary)?;

	super::Record::Fn(Value, Path, Allowed, Limit)
}
