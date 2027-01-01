//! # Carrier::Ontology::SelfSolution: the system as an exact solution of itself
//!
//! ## Contract
//!
//! - One canonical owner over the Ontology layer (no parallel root): System,
//!   SystemDescriptor, Realization, Solve, Realize, VerifyFixedPoint,
//!   FixedPoint, Equivalence, Parity, Conformance, Certificate, Evidence,
//!   SolutionScope (the canonical Scope row), SelfSolutionRegister and
//!   ExactnessReport are Container rows; the existing Projection owner
//!   (ConnectorModel) is reused; Coverage and Fulfillment reuse the canonical
//!   ContainerCoverage/ContainerFulfillment measurement rows.
//! - Stratified self-description: the meta-level SystemDescriptor (n+1)
//!   describes object-level realizations (n); the Universe/System never
//!   contains itself; exactness is scope-relative.
//! - Self-generation:
//!   Canonical_Type_Descriptors/Canonical_Scope/Canonical_Realizations/
//!   Canonical_Projections/Canonical_Equivalences/Canonical_Register
//!   procedurally feed every self-solution row from the one description (no
//!   hand-maintained inventory).
//! - Self-validation: Solve_Descriptor-equivalent Solve::New,
//!   Realize::From_Projection, Verify_Fixed_Point (digest-keyed S =
//!   Realize(SystemDescriptor(S))), Derive_Obligations, Build_Conformance and
//!   Check_Exactness measure and certify fixed point, parity, conformance,
//!   coverage and fulfillment; Validation enforces every law and cross
//!   reference.
//! - Re-exported by the Carrier crate root (Carrier::*) and by
//!   Common::Notice/Common::Ontology.
//!
//! ## Limits
//!
//! - In-memory typed rows and pure functions only; persistence lives in
//!   Store::Derived and Maintain Validate/Gate wiring lives in
//!   Element/Maintain.

pub mod CertificateRow;

pub mod ConformanceRow;

mod Description;

mod Descriptor;

mod Digest;

pub mod EquivalenceRow;

pub mod EvidenceRow;

mod Operation;

pub mod ParityRow;

mod Projection;

pub mod RealizationRow;

mod Register;

mod Report;

pub mod RootConfig;

mod Root;

mod Scope;

mod Seed;

mod Stability;

mod Validation;

pub use CertificateRow::*;
pub use ConformanceRow::*;
pub use Description::*;
pub use Descriptor::*;
pub use Digest::*;
pub use EquivalenceRow::*;
pub use EvidenceRow::*;
pub use Operation::*;
pub use ParityRow::*;
pub use Projection::*;
pub use RealizationRow::*;
pub use Register::*;
pub use Report::*;
pub use Root::*;
pub use Scope::{
	RequiredContainer,
	Scope as SolutionScope,
	ScopeKind,
	ScopeRow,
};
pub use Seed::*;
pub use Stability::*;
pub use Validation::*;

#[cfg(test)]
mod Test;
