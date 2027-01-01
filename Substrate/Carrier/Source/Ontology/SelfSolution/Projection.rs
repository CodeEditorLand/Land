//! # Carrier::Ontology::SelfSolution::Projection: projection descriptor constructors
//!
//! ## Contract
//!
//! - Projection is the canonical ConnectorModel row Projection =
//!   Container<ProjectionSubject> (one owner, no parallel projection row); this
//!   module adds only the self-solution constructors and digest helper over
//!   that row.
//! - New_Projection builds an idempotent projection descriptor whose Source is
//!   the descriptor or graph identity, Target is the emitted artifact identity,
//!   Generator is the owning generator, Realization is the owning realization
//!   identity and Digest is the content digest.
//! - Projections are homomorphisms of the Notice/Link graph (L10): every
//!   projection declares its generator, its realization and a non-empty digest;
//!   a stale or missing digest refuses the fixed point.
//!
//! ## Limits
//!
//! - Descriptor construction only; emission stays with Maintain codegen owners.

/// Builds one canonical idempotent projection descriptor.
pub fn New_Projection(
	Kind: crate::ProjectionKind::Enum,

	Source: &str,

	Target: &str,

	Generator: &str,

	Realization: &str,

	Digest: &str,
) -> crate::Projection {
	let ID = format!("Projection:{Target}");

	let Body = crate::ProjectionFields::Struct {
		Kind,

		Source: Source.to_string(),

		Target: Target.to_string(),

		Generator: Generator.to_string(),

		Realization: Realization.to_string(),

		Idempotent: true,

		Digest: Digest.to_string(),
	};

	crate::Projection::From_Body(ID, Body)
}

/// Computes the canonical structural digest of one projection target tuple.
pub fn Digest_Of_Projection(
	Kind: crate::ProjectionKind::Enum,

	Source: &str,

	Target: &str,

	Generator: &str,

	Realization: &str,
) -> String {
	super::Digest::Digest_Text(&format!(
		"{}|{}|{}|{}|{}|true",
		Kind.As_Str(),
		Source,
		Target,
		Generator,
		Realization
	))
}

/// Whether one projection row is idempotent, carries a fresh digest and
/// resolves its generator/realization.
pub fn Is_Projection_Stable(Row: &crate::Projection) -> bool {
	if !Row.Body.Idempotent
		|| Row.Body.Digest.trim().is_empty()
		|| Row.Body.Generator.trim().is_empty()
		|| Row.Body.Realization.trim().is_empty()
	{
		return false;
	}

	Row.Body.Digest
		== Digest_Of_Projection(
			Row.Body.Kind,
			&Row.Body.Source,
			&Row.Body.Target,
			&Row.Body.Generator,
			&Row.Body.Realization,
		)
}
