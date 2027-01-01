//! # Constructive::Requirement::Declaration::Spec: one declared build requirement
//!
//! ## Contract
//!
//! - `DeclarationSpec` is the canonical `RequirementKind::Body`: the id,
//!   subject, predicate, expected statement and gate of one build invariant,
//!   all `&'static str` so the declaration table stays compile-time const.
//! - `Row` is the canonical `Carrier::Container<RequirementKind>` row whose
//!   Body is `DeclarationSpec`; `Validate_Requirement` refuses an empty field.
//!
//! ## Limits
//!
//! - Declaration data only; projection and validation live in sibling modules.

/// One requirement of the build system, declared with its gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationSpec {
	pub ID: &'static str,

	pub Subject: &'static str,

	pub Predicate: &'static str,

	pub Expected: &'static str,

	pub Gate: &'static str,
}

/// Validates one declared requirement body: every field must be non-empty.
pub fn Validate_Requirement(Body: &DeclarationSpec) -> Result<(), String> {
	for (Field, Value) in [
		("ID", Body.ID),
		("Subject", Body.Subject),
		("Predicate", Body.Predicate),
		("Expected", Body.Expected),
		("Gate", Body.Gate),
	] {
		if Value.trim().is_empty() {
			return Err(format!(
				"requirement `{}` has an empty {Field}",
				Body.ID
			));
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	RequirementKind,
	"Requirement",
	DeclarationSpec,
	Validate_Requirement
);

/// Canonical requirement Container row alias.
pub type Row = ::Carrier::Container<RequirementKind>;
