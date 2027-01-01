//! # Carrier::Test::Law: algebra law registry, law rows, Term/Morphism and measurement refusal behavior
//!
//! ## Contract
//!
//! - `LawKind::Enum` is the one closed law family (C1-C6 Carrier, L1-L14 Graph,
//!   N1-N8 Nesting, A1-A8 Alembic): codes round-trip, are unique, carry
//!   name/statement/family, and family matches the code prefix.
//! - `LawRow` holds a law with witness or violation; `Evaluate_Law` refuses
//!   violations; `Evaluate_Law_Rows` reports every violated row; `Law_Coverage`
//!   counts distinct held laws over the closed law set and is monotone.
//! - `Term::Interpret` maps closed constructors onto the Entity sum;
//!   `Reify_Entity` inverts them for closed terms; open/compound terms have no
//!   interpretation (absence is explicit).
//! - `Algebra` reports arity/emptiness over typed operations;
//!   `IdentityMorphism` maps every sort value to itself.
//! - `Connector`/`Projection` descriptors carry closed
//!   `ConnectorKind`/`ProjectionKind` families; `Validate_Connector` refuses
//!   empty source/target/protocol and `Validate_Projection` refuses empty
//!   source/target/generator/realization/digest.
//! - Measurement row constructors refuse invalid measurement laws with closed
//!   error kinds.
//!
//! ## Limits
//!
//! - Pure algebra/law/term value contracts; no I/O, generation or gate
//!   execution.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Law/LawKind_Families_Round_Trip_And_Classify.rs"]
mod LawKind_Families_Round_Trip_And_Classify;

#[path = "Law/LawRows_Hold_Violate_Evaluate_And_Coverage.rs"]
mod LawRows_Hold_Violate_Evaluate_And_Coverage;

#[path = "Law/Term_Interpret_Reify_Round_Trips_Closed_Terms.rs"]
mod Term_Interpret_Reify_Round_Trips_Closed_Terms;

#[path = "Law/Algebra_And_IdentityMorphism_Contract.rs"]
mod Algebra_And_IdentityMorphism_Contract;

#[path = "Law/Measurement_Row_Refusals_And_Coverage_Monotonicity.rs"]
mod Measurement_Row_Refusals_And_Coverage_Monotonicity;

#[path = "Law/Connector_And_Projection_Descriptors_Round_Trip_And_Validate.rs"]
mod Connector_And_Projection_Descriptors_Round_Trip_And_Validate;
