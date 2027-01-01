//! # Carrier::Ontology::Migration::Manifest::Generated: Generated Rust projections (Maintain Codegen / build-generated) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Generated Rust projections (Maintain Codegen / build-generated).
//! - Rows are typed `MigrationEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::Entry::{
	DeclarationKind,
	DeclarationOrigin,
	FieldChange,
	FieldTransitionRow,
	MigrationEntry,
};

const P0: &str =
	"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs";

const P1: &str =
	"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs";

const P2: &str =
	"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs";

const P3: &str = "Element/Common/Configuration/Source/Generated/NLS/Locales.rs";

const P4: &str =
	"Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs";

const P5: &str =
	"Element/Common/Configuration/Source/Generated/ProductIdentity.rs";

const P6: &str =
	"Element/Common/Configuration/Source/Generated/ProviderRegistration.rs";

const P7: &str = "Element/Common/Configuration/Source/Generated/ProviderRegistrationTable.rs";

const P8: &str =
	"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs";

const P9: &str =
	"Element/Common/Configuration/Source/Generated/TelemetrySchema.rs";

const P10: &str =
	"Element/Common/Configuration/Source/Generated/TransportPolicy.rs";

const P11: &str =
	"Element/Maintain/Configuration/Generated/ContributionGraph.rs";

const P12: &str = "Element/Mountain/Configuration/Generated/Asset/Tables.rs";

const P13: &str =
	"Element/Mountain/Configuration/Generated/ConfigurationModel.rs";

const P14: &str =
	"Element/Mountain/Configuration/Generated/ContributionRegistry.rs";

const P15: &str =
	"Element/Mountain/Configuration/Generated/DTO/Configuration.rs";

const P16: &str = "Element/Mountain/Configuration/Generated/DTO/Debug.rs";

const P17: &str = "Element/Mountain/Configuration/Generated/DTO/Decoration.rs";

const P18: &str = "Element/Mountain/Configuration/Generated/DTO/Document.rs";

const P19: &str = "Element/Mountain/Configuration/Generated/DTO/IPC.rs";

const P20: &str =
	"Element/Mountain/Configuration/Generated/DTO/LanguageFeature.rs";

const P21: &str = "Element/Mountain/Configuration/Generated/DTO/Testing.rs";

const P22: &str = "Element/Mountain/Configuration/Generated/DTO/Window.rs";

const P23: &str = "Element/Mountain/Configuration/Generated/DTO/Workspace.rs";

const P24: &str =
	"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs";

const P25: &str = "Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs";

const P26: &str = "Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs";

const P27: &str =
	"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs";

const P28: &str =
	"Element/Mountain/Configuration/Generated/FeatureCore/ServicePlan.rs";

const P29: &str = "Element/Mountain/Configuration/Generated/IPC/CommandWire.rs";

const P30: &str =
	"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs";

const P31: &str =
	"Element/Mountain/Configuration/Generated/Rest/EditorModel.rs";

const P32: &str = "Element/Mountain/Configuration/Generated/Surface/RPC.rs";

const P33: &str =
	"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs";

const P34: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Commands.rs";

const P35: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Environment.rs";

const P36: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Freezes.rs";

const P37: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Terminals.rs";

const P38: &str =
	"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs";

const P39: &str =
	"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs";

const P40: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Dispatch/Outcome.rs";

const P41: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Contract/Input.rs";

const P42: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Contract/Lookup.rs";

const P43: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Contract/Summary.rs";

const P44: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Verification/Generated_Lookup.rs";

const P45: &str = "Element/Mountain/Configuration/Source/TileSet/Generated.rs";

const P46: &str =
	"Element/Rest/Configuration/Generated/ContributionLiveness.rs";

const P47: &str =
	"Element/Rest/Configuration/Source/Server/Generated/Serialize_Data.rs";

const P48: &str = "Element/Vine/Configuration/Generated/RPC.rs";

const P49: &str = "Element/Vine/Configuration/Source/Generated.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AccessibilityInformation",

		CanonicalName: "AccessibilityInformation",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StatusBarItemDTO",

		CanonicalName: "StatusBarItemDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StatusBarEntryPayload",

		CanonicalName: "StatusBarEntryPayload",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMGroupFeatures",

		CanonicalName: "SCMGroupFeatures",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResource",

		CanonicalName: "SCMRawResource",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResourceSplice",

		CanonicalName: "SCMRawResourceSplice",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResourceSplices",

		CanonicalName: "SCMRawResourceSplices",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMGroupRegistration",

		CanonicalName: "SCMGroupRegistration",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StorageEntryDTO",

		CanonicalName: "StorageEntryDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StorageChangeEventDTO",

		CanonicalName: "StorageChangeEventDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TerminalLaunchConfig",

		CanonicalName: "TerminalLaunchConfiguration",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalDimensionsDto",

		CanonicalName: "ITerminalDimensionsDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalLinkDto",

		CanonicalName: "ITerminalLinkDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalQuickFixTerminalCommandDto",

		CanonicalName: "ITerminalQuickFixTerminalCommandDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalCommandDto",

		CanonicalName: "ITerminalCommandDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalCompletionContextDto",

		CanonicalName: "ITerminalCompletionContextDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskPresentationOptionsDTO",

		CanonicalName: "ITaskPresentationOptionsDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskSourceDTO",

		CanonicalName: "ITaskSourceDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskExecutionDTO",

		CanonicalName: "ITaskExecutionDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskProcessStartedDTO",

		CanonicalName: "ITaskProcessStartedDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskProcessEndedDTO",

		CanonicalName: "ITaskProcessEndedDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskFilterDTO",

		CanonicalName: "ITaskFilterDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskSystemInfoDTO",

		CanonicalName: "ITaskSystemInfoDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IDebugConfiguration",

		CanonicalName: "IDebugConfiguration",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IStartDebuggingOptions",

		CanonicalName: "IStartDebuggingOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IDebugSessionFullDto",

		CanonicalName: "IDebugSessionFullDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookOutputItemDto",

		CanonicalName: "NotebookOutputItemDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookOutputDto",

		CanonicalName: "NotebookOutputDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookCellDataDto",

		CanonicalName: "NotebookCellDataDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookDataDto",

		CanonicalName: "NotebookDataDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookCellDto",

		CanonicalName: "NotebookCellDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CommentProviderFeatures",

		CanonicalName: "CommentProviderFeatures",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CommentChanges",

		CanonicalName: "CommentChanges",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewInputDto",

		CanonicalName: "WebviewInputDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewPanelShowOptions",

		CanonicalName: "WebviewPanelShowOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewExtensionDescription",

		CanonicalName: "WebviewExtensionDescription",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewPortMapping",

		CanonicalName: "IWebviewPortMapping",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewContentOptions",

		CanonicalName: "IWebviewContentOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewPanelOptions",

		CanonicalName: "IWebviewPanelOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CustomEditorProviderCapabilities",

		CanonicalName: "CustomEditorProviderCapabilities",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CustomEditorDiffInitData",

		CanonicalName: "CustomEditorDiffInitData",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewInitData",

		CanonicalName: "IWebviewInitData",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewContentOptionsDTO",

		CanonicalName: "WebviewContentOptionsDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AuthenticationForceNewSessionOptions",

		CanonicalName: "AuthenticationForceNewSessionOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AuthenticationInteractiveOptions",

		CanonicalName: "AuthenticationInteractiveOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IRegisterAuthenticationProviderDetails",

		CanonicalName: "IRegisterAuthenticationProviderDetails",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IMcpAuthenticationOptions",

		CanonicalName: "IMCPAuthenticationOptions",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IAuthMetadataSource",

		CanonicalName: "IAuthMetadataSource",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TelemetryConfigurationDTO",

		CanonicalName: "TelemetryConfigurationDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeItemLabel",

		CanonicalName: "ITreeItemLabel",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeItemCheckboxState",

		CanonicalName: "ITreeItemCheckboxState",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeChildrenErrorDto",

		CanonicalName: "ITreeChildrenErrorDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TreeViewOptionsDTO",

		CanonicalName: "TreeViewOptionsDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputCreateDTO",

		CanonicalName: "OutputCreateDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputAppendDTO",

		CanonicalName: "OutputAppendDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputReplaceDTO",

		CanonicalName: "OutputReplaceDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputClearDTO",

		CanonicalName: "OutputClearDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputHideDTO",

		CanonicalName: "OutputHideDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputDisposeDTO",

		CanonicalName: "OutputDisposeDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITextEditorConfigurationUpdate",

		CanonicalName: "ITextEditorConfigurationUpdate",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IResolvedTextEditorConfiguration",

		CanonicalName: "IResolvedTextEditorConfiguration",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceFolderLocationDto",

		CanonicalName: "IWorkspaceFolderLocationDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceFolderLocationsDto",

		CanonicalName: "IWorkspaceFolderLocationsDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceEditEntryMetadataDto",

		CanonicalName: "IWorkspaceEditEntryMetadataDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatDebugEventCommonDto",

		CanonicalName: "IChatDebugEventCommonDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatDebugMessageSectionDto",

		CanonicalName: "IChatDebugMessageSectionDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ILanguageModelChatSelectorDto",

		CanonicalName: "ILanguageModelChatSelectorDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IQuotaSnapshotDto",

		CanonicalName: "IQuotaSnapshotDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IRateLimitSnapshotDto",

		CanonicalName: "IRateLimitSnapshotDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatSessionDto",

		CanonicalName: "IChatSessionDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatNewSessionRequestDto",

		CanonicalName: "IChatNewSessionRequestDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ChatSessionContentContextDto",

		CanonicalName: "ChatSessionContentContextDTO",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestRunProfile",

		CanonicalName: "ITestRunProfile",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestRunProfileReference",

		CanonicalName: "ITestRunProfileReference",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestControllerPatch",

		CanonicalName: "ITestControllerPatch",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ExtensionRunTestsRequest",

		CanonicalName: "ExtensionRunTestsRequest",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ErrorTaxonomy::Code",

		CanonicalName: "Code",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::IdentifierVocabulary::Vocabulary",

		CanonicalName: "Vocabulary",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::IdentifierVocabulary::LanguageID",

		CanonicalName: "LanguageID",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::NLS::Locales::Upstream_Locale",

		CanonicalName: "Upstream_Locale",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::NLS::Locales::Locale_Label",

		CanonicalName: "Locale_Label",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::NLS::PackageBundles::Row",

		CanonicalName: "Row",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::NLS::PackageBundles::Message_Key",

		CanonicalName: "Message_Key",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ProductIdentity::IdentityField",

		CanonicalName: "IdentityField",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Family",

		CanonicalName: "Family",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Row",

		CanonicalName: "Row",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Provider_Registration",

		CanonicalName: "Provider_Registration",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ProviderRegistrationTable::Family",

		CanonicalName: "Family",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ServiceRegistry::Entry",

		CanonicalName: "Entry",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::ServiceRegistry::ServiceIdentifier",

		CanonicalName: "ServiceIdentifier",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TelemetrySchema::Event",

		CanonicalName: "Event",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TelemetrySchema::Mapping",

		CanonicalName: "Mapping",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Framing",

		CanonicalName: "Framing",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Correlation",

		CanonicalName: "Correlation",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Cancellation",

		CanonicalName: "Cancellation",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::ErrorShape",

		CanonicalName: "ErrorShape",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Backpressure",

		CanonicalName: "Backpressure",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Coalescing",

		CanonicalName: "Coalescing",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::FieldRole",

		CanonicalName: "FieldRole",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Generated::TransportPolicy::ChannelPolicy",

		CanonicalName: "ChannelPolicy",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::Counts",

		CanonicalName: "Counts",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::Counts",

		CanonicalName: "Counts",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::MIMERow",

		CanonicalName: "MIMERow",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::IconRow",

		CanonicalName: "IconRow",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::AssetRow",

		CanonicalName: "AssetRow",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::GalleryRow",

		CanonicalName: "GalleryRow",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::ConfigurationModel::Property",

		CanonicalName: "Property",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::ConfigurationModel::DefaultRow",

		CanonicalName: "DefaultRow",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::ContributionRegistry::ContributionCommand",

		CanonicalName: "ContributionCommand",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Configuration::RPC::Service::Configuration::ConfigurationScope::Enum",

		CanonicalName: "ConfigurationConfigurationScopeEnum",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Configuration::RPC::Service::Configuration::ConfigurationUpdate::Struct",

		CanonicalName: "ConfigurationConfigurationUpdateRow",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Debug::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct",

		CanonicalName: "DebugBreakpointEntryRow",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Decoration::ApplicationState::State::FeatureState::Editor::Decorations::DecorationData::Struct",

		CanonicalName: "DecorationsDecorationDataRow",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Document::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct",

		CanonicalName: "DocumentRPCModelContentChangeDTORow",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Document::RPC::Service::Workspace::TextDocumentInfo::Struct",

		CanonicalName: "WorkspaceTextDocumentInfoRow",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::IPC::IPC::Common::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevelEnum",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::IPC::IPC::Common::MessageType::MessagePriority::Enum",

		CanonicalName: "MessageTypeMessagePriorityEnum",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::LanguageFeature::ApplicationState::DTO::Document::RPCRangeDTO::Struct",

		CanonicalName: "DocumentRPCRangeDTORow",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Testing::Environment::Runtime::TestProvider::TestResult::Struct",

		CanonicalName: "TestProviderTestResultRow",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Testing::Environment::Runtime::TestProvider::TestRunStatus::Enum",

		CanonicalName: "TestProviderTestRunStatusEnum",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Window::ApplicationState::DTO::Surface::WindowStateDTO::Struct",

		CanonicalName: "SurfaceWindowStateDTORow",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct",

		CanonicalName: "WorkspaceWorkSpaceFolderStateDTORow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::Struct",

		CanonicalName: "WorkSpaceFolderCommandWorkSpaceFolderPayloadRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::CaptureGroup::Struct",

		CanonicalName: "TypesCaptureGroupRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::ColumnRange::Struct",

		CanonicalName: "TypesColumnRangeRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::FileMatch::Struct",

		CanonicalName: "TypesFileMatchRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextMatch::Struct",

		CanonicalName: "TypesTextMatchRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextSearchOptions::Struct",

		CanonicalName: "TypesTextSearchOptionsRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextSearchQuery::Struct",

		CanonicalName: "TypesTextSearchQueryRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::RPC::Service::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolderRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::Counts",

		CanonicalName: "Counts",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::ExtensionRow",

		CanonicalName: "ExtensionRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::FilenameRow",

		CanonicalName: "FilenameRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::PatternRow",

		CanonicalName: "PatternRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::AliasRow",

		CanonicalName: "AliasRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::VSCodeAPI::Row",

		CanonicalName: "Row",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::VSCodeDts::Entry",

		CanonicalName: "Entry",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::FeatureDef",

		CanonicalName: "FeatureDef",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::CapabilityDef",

		CanonicalName: "CapabilityDef",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::ProfileSnapshot",

		CanonicalName: "ProfileSnapshot",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Profile::Selection",

		CanonicalName: "Selection",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Kind::Kind",

		CanonicalName: "Kind",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Build::Build",

		CanonicalName: "Build",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::ServicePlan::ServicePlanRow",

		CanonicalName: "ServicePlanRow",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::IPC::CommandWire::FileCommand",

		CanonicalName: "FileCommand",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::IPC::CommandWire::DomainCommand",

		CanonicalName: "DomainCommand",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Rest::AgentDirectories::Row",

		CanonicalName: "Row",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Rest::EditorModel::Position",

		CanonicalName: "Position",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Handler",

		CanonicalName: "Handler",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Method",

		CanonicalName: "Method",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Dispatch",

		CanonicalName: "Dispatch",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Gap",

		CanonicalName: "Gap",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Tauri::SecurityProfiles::SecuritySurface",

		CanonicalName: "SecuritySurface",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Generated::Tauri::SecurityProfiles::ProfileSecurity",

		CanonicalName: "ProfileSecurity",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Commands::Struct",

		CanonicalName: "GeneratedCommands",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Environment::Struct",

		CanonicalName: "GeneratedEnvironment",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Freezes::Struct",

		CanonicalName: "GeneratedFreezes",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Terminals::Struct",

		CanonicalName: "GeneratedTerminalsRow",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Generated::DiscardVocabulary::Row",

		CanonicalName: "Row",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::Handler",

		CanonicalName: "Handler",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::WireOwner",

		CanonicalName: "WireOwner",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::StockChannel",

		CanonicalName: "StockChannel",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::NativeHostMethod",

		CanonicalName: "NativeHostMethod",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Generated::Dispatch::Outcome::Enum",

		CanonicalName: "DispatchOutcomeEnum",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Input::Struct",

		CanonicalName: "ContractInputRow",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Lookup::Trait",

		CanonicalName: "ContractLookup",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Summary::Struct",

		CanonicalName: "ContractSummaryRow",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Verification::Generated_Lookup::Struct",

		CanonicalName: "VerificationGenerated_Lookup",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::Generated::Struct",

		CanonicalName: "TileSetGenerated",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Configuration::Generated::ContributionLiveness::Row",

		CanonicalName: "Row",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rest::Server::Generated::Serialize_Data::ASCII",

		CanonicalName: "ASCII",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Configuration::Generated::RPC::Handler",

		CanonicalName: "Handler",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::RPCError",

		CanonicalName: "RPCError",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::URI",

		CanonicalName: "URI",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::SetWebviewHTMLRequest",

		CanonicalName: "SetWebviewHTMLRequest",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::TerminalProcessIDNotification",

		CanonicalName: "TerminalProcessIDNotification",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::RegisterSCMProviderRequest",

		CanonicalName: "RegisterSCMProviderRequest",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Generated::UpdateSCMGroupRequest",

		CanonicalName: "UpdateSCMGroupRequest",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
];
