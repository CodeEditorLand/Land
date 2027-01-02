//! # Carrier::Ontology::Migration::Manifest::Generated: Generated Rust projections (Maintain Codegen / build-generated) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Generated Rust projections (Maintain Codegen / build-generated).
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AccessibilityInformation",

		CanonicalName: "AccessibilityInformation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StatusBarItemDTO",

		CanonicalName: "StatusBarItemDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StatusBarEntryPayload",

		CanonicalName: "StatusBarEntryPayload",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMGroupFeatures",

		CanonicalName: "SCMGroupFeatures",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResource",

		CanonicalName: "SCMRawResource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResourceSplice",

		CanonicalName: "SCMRawResourceSplice",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMRawResourceSplices",

		CanonicalName: "SCMRawResourceSplices",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::SCMGroupRegistration",

		CanonicalName: "SCMGroupRegistration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StorageEntryDTO",

		CanonicalName: "StorageEntryDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::StorageChangeEventDTO",

		CanonicalName: "StorageChangeEventDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TerminalLaunchConfig",

		CanonicalName: "TerminalLaunchConfiguration",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalDimensionsDto",

		CanonicalName: "ITerminalDimensionsDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalLinkDto",

		CanonicalName: "ITerminalLinkDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalQuickFixTerminalCommandDto",

		CanonicalName: "ITerminalQuickFixTerminalCommandDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalCommandDto",

		CanonicalName: "ITerminalCommandDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITerminalCompletionContextDto",

		CanonicalName: "ITerminalCompletionContextDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskPresentationOptionsDTO",

		CanonicalName: "ITaskPresentationOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskSourceDTO",

		CanonicalName: "ITaskSourceDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskExecutionDTO",

		CanonicalName: "ITaskExecutionDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskProcessStartedDTO",

		CanonicalName: "ITaskProcessStartedDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskProcessEndedDTO",

		CanonicalName: "ITaskProcessEndedDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskFilterDTO",

		CanonicalName: "ITaskFilterDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITaskSystemInfoDTO",

		CanonicalName: "ITaskSystemInfoDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IDebugConfiguration",

		CanonicalName: "IDebugConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IStartDebuggingOptions",

		CanonicalName: "IStartDebuggingOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IDebugSessionFullDto",

		CanonicalName: "IDebugSessionFullDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookOutputItemDto",

		CanonicalName: "NotebookOutputItemDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookOutputDto",

		CanonicalName: "NotebookOutputDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookCellDataDto",

		CanonicalName: "NotebookCellDataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookDataDto",

		CanonicalName: "NotebookDataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::NotebookCellDto",

		CanonicalName: "NotebookCellDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CommentProviderFeatures",

		CanonicalName: "CommentProviderFeatures",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CommentChanges",

		CanonicalName: "CommentChanges",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewInputDto",

		CanonicalName: "WebviewInputDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewPanelShowOptions",

		CanonicalName: "WebviewPanelShowOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewExtensionDescription",

		CanonicalName: "WebviewExtensionDescription",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewPortMapping",

		CanonicalName: "IWebviewPortMapping",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewContentOptions",

		CanonicalName: "IWebviewContentOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewPanelOptions",

		CanonicalName: "IWebviewPanelOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CustomEditorProviderCapabilities",

		CanonicalName: "CustomEditorProviderCapabilities",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::CustomEditorDiffInitData",

		CanonicalName: "CustomEditorDiffInitData",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWebviewInitData",

		CanonicalName: "IWebviewInitData",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::WebviewContentOptionsDTO",

		CanonicalName: "WebviewContentOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AuthenticationForceNewSessionOptions",

		CanonicalName: "AuthenticationForceNewSessionOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::AuthenticationInteractiveOptions",

		CanonicalName: "AuthenticationInteractiveOptions",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IRegisterAuthenticationProviderDetails",

		CanonicalName: "IRegisterAuthenticationProviderDetails",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IMcpAuthenticationOptions",

		CanonicalName: "IMCPAuthenticationOptions",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IAuthMetadataSource",

		CanonicalName: "IAuthMetadataSource",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TelemetryConfigurationDTO",

		CanonicalName: "TelemetryConfigurationDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeItemLabel",

		CanonicalName: "ITreeItemLabel",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeItemCheckboxState",

		CanonicalName: "ITreeItemCheckboxState",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITreeChildrenErrorDto",

		CanonicalName: "ITreeChildrenErrorDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::TreeViewOptionsDTO",

		CanonicalName: "TreeViewOptionsDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputCreateDTO",

		CanonicalName: "OutputCreateDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputAppendDTO",

		CanonicalName: "OutputAppendDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputReplaceDTO",

		CanonicalName: "OutputReplaceDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputClearDTO",

		CanonicalName: "OutputClearDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputHideDTO",

		CanonicalName: "OutputHideDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::OutputDisposeDTO",

		CanonicalName: "OutputDisposeDTO",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITextEditorConfigurationUpdate",

		CanonicalName: "ITextEditorConfigurationUpdate",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IResolvedTextEditorConfiguration",

		CanonicalName: "IResolvedTextEditorConfiguration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceFolderLocationDto",

		CanonicalName: "IWorkspaceFolderLocationDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceFolderLocationsDto",

		CanonicalName: "IWorkspaceFolderLocationsDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IWorkspaceEditEntryMetadataDto",

		CanonicalName: "IWorkspaceEditEntryMetadataDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatDebugEventCommonDto",

		CanonicalName: "IChatDebugEventCommonDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatDebugMessageSectionDto",

		CanonicalName: "IChatDebugMessageSectionDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ILanguageModelChatSelectorDto",

		CanonicalName: "ILanguageModelChatSelectorDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IQuotaSnapshotDto",

		CanonicalName: "IQuotaSnapshotDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IRateLimitSnapshotDto",

		CanonicalName: "IRateLimitSnapshotDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatSessionDto",

		CanonicalName: "IChatSessionDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::IChatNewSessionRequestDto",

		CanonicalName: "IChatNewSessionRequestDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ChatSessionContentContextDto",

		CanonicalName: "ChatSessionContentContextDTO",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Semantic_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestRunProfile",

		CanonicalName: "ITestRunProfile",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestRunProfileReference",

		CanonicalName: "ITestRunProfileReference",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ITestControllerPatch",

		CanonicalName: "ITestControllerPatch",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::Contract::CrossLanguage::ExtensionRunTestsRequest",

		CanonicalName: "ExtensionRunTestsRequest",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ErrorTaxonomy::Code",

		CanonicalName: "Code",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::IdentifierVocabulary::Vocabulary",

		CanonicalName: "Vocabulary",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::IdentifierVocabulary::LanguageID",

		CanonicalName: "LanguageID",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::NLS::Locales::Upstream_Locale",

		CanonicalName: "Upstream_Locale",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::NLS::Locales::Locale_Label",

		CanonicalName: "Locale_Label",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::NLS::PackageBundles::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::NLS::PackageBundles::Message_Key",

		CanonicalName: "Message_Key",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ProductIdentity::IdentityField",

		CanonicalName: "IdentityField",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ProviderRegistration::Provider_Registration",

		CanonicalName: "Provider_Registration",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ProviderRegistrationTable::Family",

		CanonicalName: "Family",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ServiceRegistry::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::ServiceRegistry::ServiceIdentifier",

		CanonicalName: "ServiceIdentifier",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TelemetrySchema::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TelemetrySchema::Mapping",

		CanonicalName: "Mapping",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Framing",

		CanonicalName: "Framing",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Correlation",

		CanonicalName: "Correlation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Cancellation",

		CanonicalName: "Cancellation",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::ErrorShape",

		CanonicalName: "ErrorShape",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Backpressure",

		CanonicalName: "Backpressure",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::Coalescing",

		CanonicalName: "Coalescing",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::FieldRole",

		CanonicalName: "FieldRole",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Common::Generated::TransportPolicy::ChannelPolicy",

		CanonicalName: "ChannelPolicy",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::MIMERow",

		CanonicalName: "MIMERow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::IconRow",

		CanonicalName: "IconRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::AssetRow",

		CanonicalName: "AssetRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Asset::Tables::GalleryRow",

		CanonicalName: "GalleryRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::ConfigurationModel::Property",

		CanonicalName: "Property",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::ConfigurationModel::DefaultRow",

		CanonicalName: "DefaultRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::ContributionRegistry::ContributionCommand",

		CanonicalName: "ContributionCommand",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Configuration::RPC::Service::Configuration::ConfigurationScope::Enum",

		CanonicalName: "ConfigurationConfigurationScopeEnum",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Configuration::RPC::Service::Configuration::ConfigurationUpdate::Struct",

		CanonicalName: "ConfigurationConfigurationUpdateRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Debug::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct",

		CanonicalName: "DebugBreakpointEntryRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Decoration::ApplicationState::State::FeatureState::Editor::Decorations::DecorationData::Struct",

		CanonicalName: "DecorationsDecorationDataRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Document::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct",

		CanonicalName: "DocumentRPCModelContentChangeDTORow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Document::RPC::Service::Workspace::TextDocumentInfo::Struct",

		CanonicalName: "WorkspaceTextDocumentInfoRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::IPC::IPC::Common::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevelEnum",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::IPC::IPC::Common::MessageType::MessagePriority::Enum",

		CanonicalName: "MessageTypeMessagePriorityEnum",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::LanguageFeature::ApplicationState::DTO::Document::RPCRangeDTO::Struct",

		CanonicalName: "DocumentRPCRangeDTORow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Testing::Environment::Runtime::TestProvider::TestResult::Struct",

		CanonicalName: "TestProviderTestResultRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Testing::Environment::Runtime::TestProvider::TestRunStatus::Enum",

		CanonicalName: "TestProviderTestRunStatusEnum",

		NewPath: None,

		Classification: "Generated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Window::ApplicationState::DTO::Surface::WindowStateDTO::Struct",

		CanonicalName: "SurfaceWindowStateDTORow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct",

		CanonicalName: "WorkspaceWorkSpaceFolderStateDTORow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::Struct",

		CanonicalName: "WorkSpaceFolderCommandWorkSpaceFolderPayloadRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::CaptureGroup::Struct",

		CanonicalName: "TypesCaptureGroupRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::ColumnRange::Struct",

		CanonicalName: "TypesColumnRangeRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::FileMatch::Struct",

		CanonicalName: "TypesFileMatchRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextMatch::Struct",

		CanonicalName: "TypesTextMatchRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextSearchOptions::Struct",

		CanonicalName: "TypesTextSearchOptionsRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::Environment::Workspace::SearchProvider::Types::TextSearchQuery::Struct",

		CanonicalName: "TypesTextSearchQueryRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::DTO::Workspace::RPC::Service::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolderRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::Counts",

		CanonicalName: "Counts",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::ExtensionRow",

		CanonicalName: "ExtensionRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::FilenameRow",

		CanonicalName: "FilenameRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::PatternRow",

		CanonicalName: "PatternRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::LanguageAssociations::AliasRow",

		CanonicalName: "AliasRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::VSCodeAPI::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Fact::VSCodeDts::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::FeatureDef",

		CanonicalName: "FeatureDef",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::CapabilityDef",

		CanonicalName: "CapabilityDef",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::ProfileSnapshot",

		CanonicalName: "ProfileSnapshot",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Profile::Selection",

		CanonicalName: "Selection",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Kind::Kind",

		CanonicalName: "Kind",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::Manifest::Runtime::Build::Build",

		CanonicalName: "Build",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::FeatureCore::ServicePlan::ServicePlanRow",

		CanonicalName: "ServicePlanRow",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::IPC::CommandWire::FileCommand",

		CanonicalName: "FileCommand",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::IPC::CommandWire::DomainCommand",

		CanonicalName: "DomainCommand",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Rest::AgentDirectories::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Rest::EditorModel::Position",

		CanonicalName: "Position",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Method",

		CanonicalName: "Method",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Dispatch",

		CanonicalName: "Dispatch",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Surface::RPC::Gap",

		CanonicalName: "Gap",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Tauri::SecurityProfiles::SecuritySurface",

		CanonicalName: "SecuritySurface",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::Configuration::Generated::Tauri::SecurityProfiles::ProfileSecurity",

		CanonicalName: "ProfileSecurity",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Commands::Struct",

		CanonicalName: "GeneratedCommands",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Environment::Struct",

		CanonicalName: "GeneratedEnvironment",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Freezes::Struct",

		CanonicalName: "GeneratedFreezes",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::FactTable::Tables::Generated::Terminals::Struct",

		CanonicalName: "GeneratedTerminalsRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Generated::DiscardVocabulary::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::WireOwner",

		CanonicalName: "WireOwner",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::StockChannel",

		CanonicalName: "StockChannel",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::IPC::Generated::HandlerRegistry::NativeHostMethod",

		CanonicalName: "NativeHostMethod",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Generated::Dispatch::Outcome::Enum",

		CanonicalName: "DispatchOutcomeEnum",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Input::Struct",

		CanonicalName: "ContractInputRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Lookup::Trait",

		CanonicalName: "ContractLookup",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Contract::Summary::Struct",

		CanonicalName: "ContractSummaryRow",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::RPC::Generated::Gate::Verification::Generated_Lookup::Struct",

		CanonicalName: "VerificationGenerated_Lookup",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mountain::TileSet::Generated::Struct",

		CanonicalName: "TileSetGenerated",

		NewPath: None,

		Classification: "Generated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Configuration::Generated::ContributionLiveness::Row",

		CanonicalName: "Row",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Rest::Server::Generated::Serialize_Data::ASCII",

		CanonicalName: "ASCII",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Configuration::Generated::RPC::Handler",

		CanonicalName: "Handler",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::RPCError",

		CanonicalName: "RPCError",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::URI",

		CanonicalName: "URI",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::SetWebviewHTMLRequest",

		CanonicalName: "SetWebviewHTMLRequest",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::TerminalProcessIDNotification",

		CanonicalName: "TerminalProcessIDNotification",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::RegisterSCMProviderRequest",

		CanonicalName: "RegisterSCMProviderRequest",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Generated::UpdateSCMGroupRequest",

		CanonicalName: "UpdateSCMGroupRequest",

		NewPath: None,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
];
