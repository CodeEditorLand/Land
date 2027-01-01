//! # Carrier::Ontology::Migration::Modules::Generated: Generated Rust projections (Maintain Codegen / build-generated) module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by Generated
//!   Rust projections (Maintain Codegen / build-generated); each row records
//!   the file path, its inline module names and the shared namespace
//!   classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Element/Air/Configuration/Source/Vine/Generated.rs";

const P1: &str =
	"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs";

const P2: &str = "Element/Common/Configuration/Source/Generated/Contract.rs";

const P3: &str =
	"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs";

const P4: &str =
	"Element/Common/Configuration/Source/Generated/TelemetrySchema.rs";

const P5: &str =
	"Element/Common/Configuration/Source/Generated/ValueConverters.rs";

const P6: &str = "Element/Common/Configuration/Source/Generated.rs";

const P7: &str =
	"Element/Maintain/Configuration/Source/ContributionGraph/Generated.rs";

const P8: &str = "Element/Maintain/Format/Source/Context/Generated.rs";

const P9: &str = "Element/Maintain/Test/Codegen/TransportManifest/Generated.rs";

const P10: &str = "Element/Maintain/Test/Format/Generated/Cases.rs";

const P11: &str = "Element/Maintain/Test/Format/Generated/Config.rs";

const P12: &str = "Element/Maintain/Test/Format/Generated/Support.rs";

const P13: &str = "Element/Maintain/Test/Format/Generated.rs";

const P14: &str =
	"Element/Mountain/Configuration/Generated/DTO/Configuration.rs";

const P15: &str = "Element/Mountain/Configuration/Generated/DTO/Debug.rs";

const P16: &str = "Element/Mountain/Configuration/Generated/DTO/Decoration.rs";

const P17: &str = "Element/Mountain/Configuration/Generated/DTO/Document.rs";

const P18: &str = "Element/Mountain/Configuration/Generated/DTO/IPC.rs";

const P19: &str =
	"Element/Mountain/Configuration/Generated/DTO/LanguageFeature.rs";

const P20: &str = "Element/Mountain/Configuration/Generated/DTO/Testing.rs";

const P21: &str = "Element/Mountain/Configuration/Generated/DTO/Window.rs";

const P22: &str = "Element/Mountain/Configuration/Generated/DTO/Workspace.rs";

const P23: &str = "Element/Mountain/Configuration/Generated/Fact/Keys.rs";

const P24: &str =
	"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs";

const P25: &str = "Element/Mountain/Configuration/Generated/Rest/Commands.rs";

const P26: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Commands.rs";

const P27: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Environment.rs";

const P28: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Freezes.rs";

const P29: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Generated/Terminals.rs";

const P30: &str =
	"Element/Mountain/Configuration/Source/FactTable/Tables/Generated.rs";

const P31: &str = "Element/Mountain/Configuration/Source/IPC/Generated.rs";

const P32: &str = "Element/Mountain/Configuration/Source/Library/Generated.rs";

const P33: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Dispatch.rs";

const P34: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Family.rs";

const P35: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Contract/Summary.rs";

const P36: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Gate/Contract.rs";

const P37: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Gate/Reporting.rs";

const P38: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Gate/Scanning.rs";

const P39: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate/Verification/Generated_Lookup.rs";

const P40: &str =
	"Element/Mountain/Configuration/Source/RPC/Generated/Gate/Verification.rs";

const P41: &str = "Element/Mountain/Configuration/Source/RPC/Generated/Gate.rs";

const P42: &str = "Element/Mountain/Configuration/Source/RPC/Generated.rs";

const P43: &str = "Element/Mountain/Configuration/Source/TileSet/Generated.rs";

const P44: &str =
	"Element/Rest/Configuration/Source/Server/Generated/Serialize_Data.rs";

const P45: &str = "Element/Rest/Configuration/Source/Server/Generated.rs";

const P46: &str = "Element/Rest/Test/Server/Generated.rs";

const P47: &str = "Element/Vine/Configuration/Generated/Module.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &["air"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P1,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P2,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P3,

		Modules: &["Message_Catalog_Test", "Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P4,

		Modules: &["Keys", "OTelAttributes", "OneDSKeys"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P5,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P6,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P7,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P8,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P9,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P10,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P11,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P12,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P13,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P14,

		Modules: &[
			"RPC",
			"RPC::Service",
			"RPC::Service::Configuration",
			"RPC::Service::Configuration::ConfigurationScope",
			"RPC::Service::Configuration::ConfigurationUpdate",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P15,

		Modules: &[
			"ApplicationState",
			"ApplicationState::State",
			"ApplicationState::State::FeatureState",
			"ApplicationState::State::FeatureState::Runtime",
			"ApplicationState::State::FeatureState::Runtime::Debug",
			"ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P16,

		Modules: &[
			"ApplicationState",
			"ApplicationState::State",
			"ApplicationState::State::FeatureState",
			"ApplicationState::State::FeatureState::Editor",
			"ApplicationState::State::FeatureState::Editor::Decorations",
			"ApplicationState::State::FeatureState::Editor::Decorations::DecorationData",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P17,

		Modules: &[
			"ApplicationState",
			"ApplicationState::DTO",
			"ApplicationState::DTO::Document",
			"ApplicationState::DTO::Document::RPCModelContentChangeDTO",
			"RPC",
			"RPC::Service",
			"RPC::Service::Workspace",
			"RPC::Service::Workspace::TextDocumentInfo",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P18,

		Modules: &[
			"IPC",
			"IPC::Common",
			"IPC::Common::HealthStatus",
			"IPC::Common::HealthStatus::SeverityLevel",
			"IPC::Common::MessageType",
			"IPC::Common::MessageType::MessagePriority",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P19,

		Modules: &[
			"ApplicationState",
			"ApplicationState::DTO",
			"ApplicationState::DTO::Document",
			"ApplicationState::DTO::Document::RPCRangeDTO",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P20,

		Modules: &[
			"Environment",
			"Environment::Runtime",
			"Environment::Runtime::TestProvider",
			"Environment::Runtime::TestProvider::TestResult",
			"Environment::Runtime::TestProvider::TestRunStatus",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P21,

		Modules: &[
			"ApplicationState",
			"ApplicationState::DTO",
			"ApplicationState::DTO::Surface",
			"ApplicationState::DTO::Surface::WindowStateDTO",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P22,

		Modules: &[
			"ApplicationState",
			"ApplicationState::DTO",
			"ApplicationState::DTO::Workspace",
			"ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO",
			"Binary",
			"Binary::IPC",
			"Binary::IPC::Workspace",
			"Binary::IPC::Workspace::WorkSpaceFolderCommand",
			"Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload",
			"Environment",
			"Environment::Workspace",
			"Environment::Workspace::SearchProvider",
			"Environment::Workspace::SearchProvider::Types",
			"Environment::Workspace::SearchProvider::Types::CaptureGroup",
			"Environment::Workspace::SearchProvider::Types::ColumnRange",
			"Environment::Workspace::SearchProvider::Types::FileMatch",
			"Environment::Workspace::SearchProvider::Types::TextMatch",
			"Environment::Workspace::SearchProvider::Types::TextSearchOptions",
			"Environment::Workspace::SearchProvider::Types::TextSearchQuery",
			"RPC",
			"RPC::Service",
			"RPC::Service::Workspace",
			"RPC::Service::Workspace::WorkspaceFolder",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P23,

		Modules: &["LanguageFeatureChannels", "SCMMethods"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P24,

		Modules: &[
			"Runtime",
			"Runtime::Build",
			"Runtime::Capability",
			"Runtime::Feature",
			"Runtime::Flavor",
			"Runtime::Kind",
			"Runtime::Profile",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P25,

		Modules: &["ID"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P26,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P27,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P28,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P29,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P30,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P31,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P32,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P33,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P34,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P35,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P36,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P37,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P38,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P39,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P40,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P41,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P42,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P43,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P44,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P45,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P46,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
	ModuleFileRow::Struct {
		Path: P47,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Generated,
	},
];
