//! # Tabular::Storage::Table::Derived: the typed derived-knowledge tables
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; the key is the row's semantic identity and the value is
//!   the versioned compact binary row owned by `LibraryStore::Derived`.
//! - Values MUST NOT be JSON: the only encoder and decoder is
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definitions only; the row codec, validation, metadata and BBTreeMap views
//!   live in `LibraryStore::Derived`.

pub mod AlembicBenchmarkReport;

pub mod AlembicFlow;

pub mod ConfigurationModel;

pub mod Container;

pub mod CrossLanguage;

pub mod DecisionPolicy;

pub mod FeatureGraph;

pub mod FeatureArea;

pub mod FeatureCoverage;

pub mod ContributionGraphReport;

pub mod ContributionRegistry;

pub mod IdentifierVocabulary;

pub mod ImplementationState;

pub mod KnowledgeDCEPlan;

pub mod KnowledgeDCEState;

pub mod MainThreadProtocol;

pub mod Protocol;

pub mod Surface;

pub mod Process;

pub mod SelfSolutionCertificate;

pub mod ProvenanceLedger;

pub mod ReactorConformanceCertificate;

pub mod FunctionalityRegistry;

pub mod GenerationRegistry;

pub mod StateAuthority;

pub mod TypeDescriptor;

pub mod SourceInventory;
