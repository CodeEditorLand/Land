//! # Carrier::Ontology::Migration::Inventory::FactFamily: closed derived-fact family label
//!
//! ## Contract
//!
//! - `Enum` is the closed family label of one derived `FactRow`: `Route`,
//!   `RoutePreset`, `IpcChannel`, `IpcEvent`, `IpcRoute`, `FunctionSignature`,
//!   `TypeSignature`, `Schema`, `GeneratedArtifact`, `FeatureGate`, `Tier`,
//!   `Feature`, `RestPreset`, `RestProjection`, `NoticeKind`, `DocAnchor`,
//!   `Owner`; default `Route`.
//! - The family selects how `Owner`/`Attribute`/`Value` are read; typed
//!   queries in `Inventory::Query` assemble typed views and never expose the
//!   raw triple to validators.
//!
//! ## Limits
//!
//! - Label only; fact extraction lives in the Maintain inventory owner.

crate::Define_Closed_Enum!(
	Enum,
	Default = Route,
	Route,
	RoutePreset,
	IpcChannel,
	IpcEvent,
	IpcRoute,
	FunctionSignature,
	TypeSignature,
	Schema,
	GeneratedArtifact,
	FeatureGate,
	Tier,
	Feature,
	RestPreset,
	RestProjection,
	NoticeKind,
	DocAnchor,
	Owner
);
