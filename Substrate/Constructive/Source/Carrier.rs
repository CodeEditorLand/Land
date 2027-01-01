//! # Constructive::Carrier: canonical Container rows for declared build requirements
//!
//! ## Contract
//!
//! - `RequirementKind` is the canonical Container subject owned by
//!   `Requirement::Declaration::Spec` (its `Struct` is the Kind::Body);
//!   `RequirementRow = Carrier::Container<RequirementKind>`.
//! - `Requirement_From(&Spec)` projects one declared requirement body into its
//!   canonical row with `Declared` status and the `Constructive::Requirement`
//!   origin; `Gate_Link(&RequirementRow)` is the canonical `Link<Guards>` from
//!   the requirement to its gate.
//!
//! ## Limits
//!
//! - Row projection only; declaration data and the projection to Store rows
//!   stay in the existing modules.

/// Canonical requirement Kind alias.
pub type RequirementKind =
	crate::Requirement::Declaration::Spec::RequirementKind;

/// Canonical requirement Container row alias.
pub type RequirementRow = crate::Requirement::Declaration::Spec::Row;

/// Projects one declared requirement body into its canonical Container row.
pub fn Requirement_From(
	Spec: &crate::Requirement::Declaration::Spec::DeclarationSpec,
) -> RequirementRow {

	let mut Row = RequirementKind::Row_Of(Spec.ID.to_string(), Spec.clone());

	Row.Status = ::Carrier::NoticeStatus::Enum::Declared;

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Constructive::Requirement"),
		..Default::default()
	};

	Row
}

/// Canonical Guards link from a requirement row to its gate.
pub fn Gate_Link(
	Requirement: &RequirementRow,
) -> ::Carrier::Link<::Carrier::Guards> {

	::Carrier::Link::New(
		Requirement.NoticeID.clone(),

		Requirement.Body.Gate.to_string(),

		String::from("gate"),
	)
}

use ::Carrier::ContainerRow;
