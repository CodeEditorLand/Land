//! # LibraryStore::Upstream: the upstream facts Rest reflects beside the source scan
//!
//! ## Contract
//!
//! - Every family in this module holds one reflected upstream fact table that
//!   `Rest Inspect Fact` publishes into `Target/Knowledge.redb` in the same
//!   pass that derives it: effect claims, Tauri configuration, Sky route
//!   shells, VS Code lifecycle phases, prompt locations, exported constants,
//!   server package reach, the normalized VS Code contributions fact, the
//!   parsed VS Code protocol/schema/types/API/d.ts side-pass facts and the
//!   fact-pass snapshot and scan coverage metadata.
//! - A family MUST be declared through `Family!` and registered in
//!   `Foundation::Family::All::Fn`; readers call `Read(Store)` and never parse
//!   a JSON fact file.
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its schema and validation.
//! - Raw upstream sources (`tauri.conf.json`, VS Code manifests, the pinned
//!   Editor tree) remain inputs; these tables are Rest's reflected rows.

pub mod Constant;

pub mod Contribution;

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

pub mod VSCodeProtocol;

pub mod VSCodeProtocolAlias;

pub mod VSCodeProtocolChannel;

pub mod VSCodeProtocolInventory;

pub mod VSCodeProtocolMethod;

pub mod VSCodeProtocolProxy;

pub mod VSCodeProtocolProxyOrder;

pub mod VSCodeProtocolShape;

pub mod VSCodeSchema;

pub mod VSCodeSchemaAPI;

pub mod VSCodeSchemaInterface;

pub mod VSCodeSchemaMeta;

pub mod VSCodeSchemaMethod;

pub mod VSCodeSchemaType;

pub mod VSCodeType;
