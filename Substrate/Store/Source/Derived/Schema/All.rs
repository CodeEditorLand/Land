//! # LibraryStore::Derived::Schema::All: every derived kind's declared schema
//!
//! ## Contract
//!
//! - `Fn` MUST return one declaration for every `Kind::Enum`, in stable
//!   kind order; the declarations are the closed column sets the producers
//!   write, extracted from the producers' row builders.
//! - Each declaration MUST keep version 1 until a migration step in
//!   `Derived::Migration::All` bridges the old and new column sets; version 1
//!   keeps the existing `Land.Derived.<Kind>/1` metadata tags readable.
//!
//! ## Limits
//!
//! - Declarations only; lookup lives in `Derived::Schema::For` and row
//!   validation in `Derived::Schema::Declaration`.

static DecisionPolicy_Columns:&[Column::Type] = &[
	Column::Text("Key"),
	Column::Text("Kind"),
	Column::Text("Provenance"),
	Column::Text("Reason"),
	Column::Text("Value"),
];

static StateAuthority_Columns:&[Column::Type] = &[
	Column::Text("Authority"),
	Column::TextList("Channels"),
	Column::Unsigned("Deleted"),
	Column::TextList("DomMirrors"),
	Column::Unsigned("Gated"),
	Column::TextList("InstallSites"),
	Column::TextList("Mirrors"),
	Column::Unsigned("Pending"),
	Column::TextList("Projections"),
	Column::TextList("RemovedSymbols"),
	Column::Unsigned("ReportOnly"),
	Column::TextList("SourceDigests"),
	Column::TextList("UpstreamServices"),
];

static CrossLanguage_Columns:&[Column::Type] = &[
	Column::Text("Contract"),
	Column::Text("Doc"),
	Column::TextList("Fields"),
	Column::Text("Kind"),
	Column::TextList("Pins"),
	Column::Text("Schema"),
	Column::Text("SourceDigest"),
];

static MainThreadProtocol_Columns:&[Column::Type] = &[
	Column::Flag("Async"),
	Column::TextList("Channels"),
	Column::Text("Direction"),
	Column::Flag("Event"),
	Column::Text("EventForwarding"),
	Column::Text("Guard"),
	Column::Text("Method"),
	Column::Flag("MountainForward"),
	Column::Text("MountainReply"),
	Column::Text("ObjectKey"),
	Column::Text("Origin"),
	Column::Text("Owner"),
	Column::TextList("ParameterShape"),
	Column::Text("Payload"),
	Column::Text("Policy"),
	Column::Text("ProviderIdOwner"),
	Column::Flag("RawRelay"),
	Column::Text("Refresh"),
	Column::Flag("Register"),
	Column::Text("Request"),
	Column::Flag("RequiresReplyRouting"),
	Column::Text("Response"),
	Column::Flag("ReturnVoid"),
	Column::Text("Shape"),
	Column::Text("SideEffect"),
	Column::Text("StockReply"),
	Column::TextList("TypeNames"),
	Column::Text("Wire"),
];

static ConfigurationModel_Columns:&[Column::Type] = &[
	Column::Text("Default"),
	Column::Text("Description"),
	Column::TextList("Enum"),
	Column::Flag("HasDefault"),
	Column::Unsigned("Line"),
	Column::Text("Module"),
	Column::Text("Owner"),
	Column::TextList("Scope"),
	Column::Text("Source"),
	Column::Text("Type"),
];

static FeatureGraph_Columns:&[Column::Type] = &[
	Column::Text("Base"),
	Column::TextList("Capabilities"),
	Column::Text("Capability"),
	Column::TextList("CargoFeatures"),
	Column::Text("CargoProfile"),
	Column::Text("Classification"),
	Column::TextList("Conformance"),
	Column::Text("Consumer"),
	Column::Text("Default"),
	Column::TextList("Defines"),
	Column::TextList("DerivedFeatures"),
	Column::Text("Domain"),
	Column::TextList("EnabledFeatures"),
	Column::Text("ExtensionHost"),
	Column::TextList("ExtensionHosts"),
	Column::Text("Feature"),
	Column::Text("Flavor"),
	Column::TextList("Flavors"),
	Column::Text("Format"),
	Column::Text("From"),
	Column::Text("GateKind"),
	Column::TextList("Hosts"),
	Column::Text("ID"),
	Column::Text("Kind"),
	Column::Text("Name"),
	Column::Text("NonReactor"),
	Column::Text("Owner"),
	Column::Text("Path"),
	Column::Text("Policy"),
	Column::Text("Producer"),
	Column::TextList("ProfileFeatures"),
	Column::TextList("Profiles"),
	Column::Text("Provenance"),
	Column::Text_Or_Flag("Reactor"),
	Column::TextList("Requires"),
	Column::Text("Shell"),
	Column::Text("Strategy"),
	Column::Text("Summary"),
	Column::TextList("TestHooks"),
	Column::TextList("Tiers"),
	Column::Text("To"),
	Column::Text("Transport"),
	Column::TextList("Transports"),
	Column::Text("Type"),
	Column::Text("Value"),
	Column::TextList("Values"),
	Column::Text("Workbench"),
	Column::TextList("Workbenches"),
];

static KnowledgeDCEPlan_Columns:&[Column::Type] = &[
	Column::Flag("Flag"),
	Column::Text("Kind"),
	Column::Unsigned("Number"),
	Column::Text("Path"),
	Column::Text("Section"),
	Column::Text("Text"),
];

static KnowledgeDCEState_Columns:&[Column::Type] = &[
	Column::Flag("Flag"),
	Column::Text("Kind"),
	Column::Unsigned("Number"),
	Column::Text("Path"),
	Column::Text("Section"),
	Column::Text("Text"),
];

static ContributionGraphReport_Columns:&[Column::Type] = &[
	Column::Unsigned("ActivationEvents"),
	Column::Unsigned("ActivationRefs"),
	Column::Unsigned("APIProposals"),
	Column::Text("Browser"),
	Column::Text("Code"),
	Column::Text("Command"),
	Column::Flag("CommandKnown"),
	Column::Unsigned("Commands"),
	Column::Text("Confidence"),
	Column::Unsigned("Configurations"),
	Column::Text("Container"),
	Column::Flag("ContainerKnown"),
	Column::Unsigned("ContextKeys"),
	Column::Flag("Declared"),
	Column::Text("Digest"),
	Column::Text("Directory"),
	Column::Unsigned("Edges"),
	Column::TextList("EnabledBy"),
	Column::Text("Event"),
	Column::Text("Expression"),
	Column::Text("Extension"),
	Column::Unsigned("ExtensionDependencies"),
	Column::Text("ExtensionHost"),
	Column::Unsigned("ExtensionPoints"),
	Column::Unsigned("ExtensionRefs"),
	Column::Unsigned("Extensions"),
	Column::Unsigned("FactRefs"),
	Column::TextList("Features"),
	Column::TextList("FileExtensions"),
	Column::Unsigned("Findings"),
	Column::Text("From"),
	Column::Unsigned("Gates"),
	Column::Unsigned("Grammars"),
	Column::Text("Group"),
	Column::Text("ID"),
	Column::TextList("ImportedBy"),
	Column::Unsigned("Inputs"),
	Column::Text("Key"),
	Column::Unsigned("KeybindingRefs"),
	Column::Unsigned("Keybindings"),
	Column::Text("Kind"),
	Column::Text("Label"),
	Column::Text("Language"),
	Column::Unsigned("Languages"),
	Column::Unsigned("Line"),
	Column::Unsigned("LiveActivationEvents"),
	Column::Unsigned("LiveAPIProposals"),
	Column::Unsigned("LiveCommands"),
	Column::Unsigned("LiveConfigurations"),
	Column::Unsigned("LiveContextKeys"),
	Column::TextList("LiveEntries"),
	Column::Unsigned("LiveExtensionDependencies"),
	Column::Unsigned("LiveExtensionPoints"),
	Column::Unsigned("LiveExtensions"),
	Column::Unsigned("LiveGrammars"),
	Column::Unsigned("LiveKeybindings"),
	Column::Unsigned("LiveLanguages"),
	Column::Unsigned("LiveMenus"),
	Column::Unsigned("LiveModules"),
	Column::Unsigned("Liveness"),
	Column::Unsigned("LiveProfiles"),
	Column::Unsigned("LiveThemes"),
	Column::Unsigned("LiveViewContainers"),
	Column::Unsigned("LiveViews"),
	Column::Text("Location"),
	Column::Text("Main"),
	Column::Text("Menu"),
	Column::Unsigned("MenuRefs"),
	Column::Unsigned("Menus"),
	Column::Text("Message"),
	Column::Text("Module"),
	Column::TextList("Modules"),
	Column::Text("Name"),
	Column::Flag("Orphan"),
	Column::Unsigned("Orphans"),
	Column::Text("Owner"),
	Column::TextList("Owners"),
	Column::Text("Path"),
	Column::Text("Platform"),
	Column::Text("Product"),
	Column::Text("Profile"),
	Column::Unsigned("Profiles"),
	Column::Text("Proposal"),
	Column::Unsigned("PruneCandidates"),
	Column::TextList("ReachableIn"),
	Column::TextList("ReachableSides"),
	Column::Text("Reason"),
	Column::Flag("Referenced"),
	Column::Unsigned("References"),
	Column::Flag("Resolved"),
	Column::Text("Schema"),
	Column::Text("ScopeName"),
	Column::Text("Severity"),
	Column::Text("SHA256"),
	Column::Text("Shell"),
	Column::Text("Side"),
	Column::Text("Source"),
	Column::Text("Subject"),
	Column::Unsigned("Themes"),
	Column::Text("Title"),
	Column::Text("To"),
	Column::Text("Type"),
	Column::Text("UITheme"),
	Column::Text("Variant"),
	Column::Text("Version"),
	Column::Unsigned("ViewContainers"),
	Column::Unsigned("Views"),
	Column::Text("When"),
	Column::Text("Workbench"),
	Column::Unsigned("WorkbenchModules"),
];

static ProvenanceLedger_Columns:&[Column::Type] = &[
	Column::Text("Certificate"),
	Column::Text("Digest"),
	Column::Text("Domain"),
	Column::Text("Generator"),
	Column::Text("ID"),
	Column::Text("Input"),
	Column::TextList("Inputs"),
	Column::Text("Key"),
	Column::Text("Kind"),
	Column::Text("Ledger"),
	Column::Text("Machine"),
	Column::Unsigned("Order"),
	Column::TextList("Outputs"),
	Column::Text("Policy"),
	Column::Text("Producer"),
	Column::Text("Regen"),
	Column::Text("Schema"),
	Column::Text("Version"),
];

static IdentifierVocabulary_Columns:&[Column::Type] = &[
	Column::Text("Identifier"),
	Column::Text("Member"),
	Column::Unsigned("Ordinal"),
	Column::Text("Vocabulary"),
];

static ContributionRegistry_Columns:&[Column::Type] = &[
	Column::Unsigned("Activation_Count"),
	Column::Text("Arguments"),
	Column::Text("Capability"),
	Column::Text("Command"),
	Column::Text("Container"),
	Column::Text("Derivation"),
	Column::TextList("Enablement"),
	Column::Text("Event"),
	Column::Text("Expression"),
	Column::Text("Extension"),
	Column::Text("Group"),
	Column::Text("Handler_Key"),
	Column::Flag("Has_Default"),
	Column::Text("ID"),
	Column::Text("Key"),
	Column::Unsigned("Keybinding_Count"),
	Column::TextList("Keybindings"),
	Column::Text("Kind"),
	Column::Unsigned("Line"),
	Column::TextList("Manifest_Owners"),
	Column::Text("Menu"),
	Column::Unsigned("Menu_Count"),
	Column::TextList("Menus"),
	Column::Text("Module"),
	Column::TextList("Modules"),
	Column::Text("Name"),
	Column::Text("Owner"),
	Column::Text("Platform"),
	Column::Flag("Routed"),
	Column::Text("Scope"),
	Column::Text("Side"),
	Column::Text("Source"),
	Column::Text("Source_Owner"),
	Column::Text("State"),
	Column::Text("Subject"),
	Column::Text("Type"),
	Column::TextList("Views"),
	Column::Text("When"),
];

static Declarations:[Declaration::Type; 12] = [
	Declaration::Type {
		Kind:Kind::Enum::DecisionPolicy,
		Version:1,
		Columns:DecisionPolicy_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::StateAuthority,
		Version:1,
		Columns:StateAuthority_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::CrossLanguage,
		Version:1,
		Columns:CrossLanguage_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::MainThreadProtocol,
		Version:1,
		Columns:MainThreadProtocol_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::ConfigurationModel,
		Version:1,
		Columns:ConfigurationModel_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::FeatureGraph,
		Version:1,
		Columns:FeatureGraph_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::KnowledgeDCEPlan,
		Version:1,
		Columns:KnowledgeDCEPlan_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::KnowledgeDCEState,
		Version:1,
		Columns:KnowledgeDCEState_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::ContributionGraphReport,
		Version:1,
		Columns:ContributionGraphReport_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::ProvenanceLedger,
		Version:1,
		Columns:ProvenanceLedger_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::IdentifierVocabulary,
		Version:1,
		Columns:IdentifierVocabulary_Columns,
	},

	Declaration::Type {
		Kind:Kind::Enum::ContributionRegistry,
		Version:1,
		Columns:ContributionRegistry_Columns,
	},

];

/// Every declared derived schema, in `Kind::All` order.
pub fn Fn() -> &'static [Declaration::Type] { &Declarations }

use super::{Column, Declaration};

use crate::Derived::Kind;
