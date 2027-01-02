//! # LibraryStore::Derived::Migration::All: the closed registry of migration steps
//!
//! ## Contract
//!
//! - `Fn` MUST return every registered migration step; a schema version bump
//!   MUST register its step here in the same change.
//! - Every kind registers its `1 -> 2` `CanonicalSlots` step: the transform
//!   projects the legacy row through `Derived::Slot::Decode` and re-encodes it
//!   through `Derived::Row::From_Container` as canonical slot columns while
//!   preserving every legacy Body column for existing consumers.
//!
//! ## Limits
//!
//! - No implicit or generated steps; every step is authored with its transform.

use crate::Derived::Kind;

/// Re-encode one legacy derived row as canonical Container slot columns.
fn Canonicalize(Each: &mut Row::DerivedRowType) -> Result<(), String> {
	let Container = Each.Container();

	*Each = Row::DerivedRowType::From_Container(Each.Kind, &Container);

	Ok(())
}

static STEPS: [Step::MigrationStepType; 27] = [
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::StateAuthority,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::CrossLanguage,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::MainThreadProtocol,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ConfigurationModel,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::FeatureGraph,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::KnowledgeDCEPlan,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::KnowledgeDCEState,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ContributionGraphReport,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ProvenanceLedger,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::IdentifierVocabulary,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ContributionRegistry,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ImplementationState,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::ReactorConformanceCertificate,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::GenerationRegistry,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::Protocol,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::Surface,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::Container,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::Process,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::SelfSolutionCertificate,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::AlembicFlow,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::AlembicBenchmarkReport,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::FunctionalityRegistry,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::TypeDescriptor,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::FeatureArea,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::FeatureCoverage,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
	Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		From: 1,

		To: 2,

		Change: "CanonicalSlots",

		Apply: Canonicalize,
	},
];

/// Every registered migration step.
pub fn Fn() -> &'static [Step::MigrationStepType] { &STEPS }

use super::Step;
use crate::Derived::Row;
