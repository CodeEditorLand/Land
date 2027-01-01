//! # Tabular::Storage::Table::Upstream: the reflected upstream fact tables
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; the key is the row's semantic identity and the value is
//!   the canonical JSON encoding of the typed `LibraryStore::Upstream` row.
//! - These tables replace every staged `Element/Rest/Generated/Fact/*.json`
//!   fact file; Rest publishes them and every reader reads typed rows.
//!
//! ## Limits
//!
//! - Definitions only; row schemas, validation and readers live in
//!   `LibraryStore::Upstream`.

pub mod Constant;

pub mod ContributionAPIProposal;

pub mod ContributionConfigurationKey;

pub mod ContributionContextKey;

pub mod ContributionExtension;

pub mod ContributionLanguage;

pub mod ContributionMeta;

pub mod ContributionView;

pub mod ContributionViewContainer;

pub mod ContributionWorkbenchModule;

pub mod EffectClaim;

pub mod EffectClaimSnapshot;

pub mod FactScan;

pub mod FactSnapshot;

pub mod FeatureArea;

pub mod LifecyclePhase;

pub mod PackageReach;

pub mod PromptLocation;

pub mod RouteShell;

pub mod TauriConfig;

pub mod VSCodeAPI;

pub mod VSCodeDTS;

pub mod VSCodeDTSSurface;

pub mod VSCodeProcessModel;

pub mod VSCodeProtocolAlias;

pub mod VSCodeProtocolChannel;

pub mod VSCodeProtocolInventory;

pub mod VSCodeProtocolMethod;

pub mod VSCodeProtocolProxy;

pub mod VSCodeProtocolProxyOrder;

pub mod VSCodeProtocolShape;

pub mod VSCodeSchemaAPI;

pub mod VSCodeSchemaInterface;

pub mod VSCodeSchemaMeta;

pub mod VSCodeSchemaMethod;

pub mod VSCodeSchemaType;

pub mod VSCodeType;
