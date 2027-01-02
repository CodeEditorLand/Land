//! # LibraryStore::Derived::Schema::All: every derived kind's declared schema
//!
//! ## Contract
//!
//! - `Fn` MUST return one declaration for every `Kind::DerivedKindEnum`, in
//!   stable kind order; the declarations are the closed column sets the
//!   producers write, extracted from the producers' row builders.
//! - Each declaration MUST carry version 2 with a registered `1 -> 2`
//!   canonical-slot migration step in `Derived::Migration::All`; the legacy
//!   columns stay declared while producers migrate, and canonical slot columns
//!   are accepted for every kind through `Derived::Slot::Is_Declared`.
//! - `Slot_Set(Kind)` MUST declare the closed canonical Container slot set each
//!   derived kind binds; `Declaration::Slot_Descriptors` filters its
//!   descriptors through that set.
//!
//! ## Limits
//!
//! - Declarations only; lookup lives in `Derived::Schema::For` and row
//!   validation in `Derived::Schema::Declaration`.

static DecisionPolicy_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Key"),
	Column::Text("Kind"),
	Column::Text("Provenance"),
	Column::Text("Reason"),
	Column::Text("Value"),
];

static StateAuthority_Columns: &[Column::SchemaColumnType] = &[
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

static CrossLanguage_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Contract"),
	Column::Text("Doc"),
	Column::TextList("Fields"),
	Column::Text("Kind"),
	Column::TextList("Pins"),
	Column::Text("Schema"),
	Column::Text("SourceDigest"),
];

static MainThreadProtocol_Columns: &[Column::SchemaColumnType] = &[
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
	Column::Text("ProviderIDOwner"),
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

static ConfigurationModel_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Default"),
	Column::Text("Description"),
	Column::TextList("Enum"),
	Column::Flag("HasDefault"),
	Column::Unsigned("Line"),
	Column::Text("Module"),
	Column::Text("Owner"),
	Column::TextList("Scope"),
	Column::Text("Source"),
	Column::Text("Symbol"),
	Column::Text("Type"),
];

static FeatureGraph_Columns: &[Column::SchemaColumnType] = &[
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
	Column::Text("TierGate"),
	Column::Text("TierRationale"),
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

static KnowledgeDCEPlan_Columns: &[Column::SchemaColumnType] = &[
	Column::Flag("Flag"),
	Column::Text("Kind"),
	Column::Unsigned("Number"),
	Column::Text("Path"),
	Column::Text("Section"),
	Column::Text("Text"),
];

static KnowledgeDCEState_Columns: &[Column::SchemaColumnType] = &[
	Column::Flag("Flag"),
	Column::Text("Kind"),
	Column::Unsigned("Number"),
	Column::Text("Path"),
	Column::Text("Section"),
	Column::Text("Text"),
];

static ContributionGraphReport_Columns: &[Column::SchemaColumnType] = &[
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

static ProvenanceLedger_Columns: &[Column::SchemaColumnType] = &[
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

static IdentifierVocabulary_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Identifier"),
	Column::Text("Member"),
	Column::Unsigned("Ordinal"),
	Column::Text("Vocabulary"),
];

static ContributionRegistry_Columns: &[Column::SchemaColumnType] = &[
	Column::Unsigned("Activation_Count"),
	Column::Text("Arguments"),
	Column::Text("Capability"),
	Column::Text("Command"),
	Column::Text("Container"),
	Column::Unsigned("Count"),
	Column::Text("Derivation"),
	Column::TextList("Derivations"),
	Column::Text("Dispatch"),
	Column::TextList("Enablement"),
	Column::Unsigned("Entries"),
	Column::Text("Event"),
	Column::Text("Expression"),
	Column::Text("Extension"),
	Column::Unsigned("Extensions"),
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
	Column::Text("Reason"),
	Column::Text("Reply"),
	Column::Text("Route"),
	Column::Text("Route_Owner"),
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

static ImplementationState_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Agent"),
	Column::TextList("Affects"),
	Column::Text("Basis"),
	Column::Text("Candidate"),
	Column::TextList("Checked"),
	Column::Text("CountName"),
	Column::Unsigned("CountValue"),
	Column::Text("Declaration"),
	Column::TextList("DerivedFrom"),
	Column::Text("Directory"),
	Column::Text("Event"),
	Column::TextList("Evidence"),
	Column::Text("Family"),
	Column::TextList("Findings"),
	Column::Text("From"),
	Column::Text("Guard"),
	Column::Text("ID"),
	Column::Unsigned("Implemented"),
	Column::Flag("InFlight"),
	Column::Text("Kind"),
	Column::Text("Meaning"),
	Column::Unsigned("Missing"),
	Column::Text("Mode"),
	Column::Text("Module"),
	Column::Text("Name"),
	Column::Text("Note"),
	Column::Text("Owner"),
	Column::Text("Path"),
	Column::Text("Provider"),
	Column::Text("Revision"),
	Column::Unsigned("RowCount"),
	Column::Text("Schema"),
	Column::TextList("Scope"),
	Column::Text("Section"),
	Column::Text("SourceID"),
	Column::Text("SourceKind"),
	Column::Text("SourcePath"),
	Column::Text("SourceRole"),
	Column::Unsigned("SourceRows"),
	Column::Text("Stage"),
	Column::Text("State"),
	Column::Text("Status"),
	Column::Text("Task"),
	Column::Text("Text"),
	Column::Text("To"),
	Column::Unsigned("SurfaceRows"),
];

static ReactorConformanceCertificate_Columns: &[Column::SchemaColumnType] = &[
	Column::Unsigned("CertificateCount"),
	Column::Unsigned("Checks"),
	Column::Flag("Exact"),
	Column::Unsigned("ExactCertificateCount"),
	Column::Unsigned("ExactEndpointCount"),
	Column::TextList("ExactEndpoints"),
	Column::Text("Endpoint"),
	Column::Unsigned("Failed"),
	Column::TextList("Families"),
	Column::Text("Family"),
	Column::Unsigned("FamilyCount"),
	Column::Text("Fidelity"),
	Column::Unsigned("Gaps"),
	Column::Text("Generator"),
	Column::Text("Oracle"),
	Column::Unsigned("Passed"),
	Column::Unsigned("SchemaVersion"),
	Column::Text("Suite"),
	Column::Unsigned("Suites"),
	Column::Unsigned("Unsupported"),
];

static GenerationRegistry_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Certificate"),
	Column::Text("CertificatePolicy"),
	Column::Unsigned("Count"),
	Column::Text("Detail"),
	Column::Text("Domain"),
	Column::Text("Effect"),
	Column::Text("EmissionKind"),
	Column::Text("Gate"),
	Column::Text("ID"),
	Column::TextList("Inputs"),
	Column::Text("Kind"),
	Column::Text("Language"),
	Column::Text("Mechanism"),
	Column::Text("Mode"),
	Column::Text("Model"),
	Column::Text("Name"),
	Column::Unsigned("Order"),
	Column::TextList("Outputs"),
	Column::Text("Owner"),
	Column::Text("Path"),
	Column::Text("Pattern"),
	Column::Text("Policy"),
	Column::Text("Producer"),
	Column::TextList("Provides"),
	Column::Text("Reason"),
	Column::Text("Regen"),
	Column::Text("Renderer"),
	Column::TextList("Renderers"),
	Column::Text("Root"),
	Column::Text("Schema"),
	Column::Text("Source"),
	Column::Text("Status"),
	Column::Text("Task"),
	Column::Text("Version"),
	Column::TextList("Writers"),
];

static Protocol_Columns: &[Column::SchemaColumnType] = &[
	Column::Unsigned("DispatchCount"),
	Column::Text("DispatchDigest"),
	Column::Unsigned("GapCount"),
	Column::Text("GapDigest"),
	Column::Unsigned("HandlerCount"),
	Column::Text("HandlerDigest"),
	Column::Text("Match"),
	Column::Text("Method"),
	Column::Unsigned("MethodCount"),
	Column::Text("MethodDigest"),
	Column::Text("Provider"),
	Column::Text("Reason"),
	Column::Text("RowKind"),
	Column::Text("Shape"),
	Column::Text("Side"),
	Column::Text("State"),
	Column::Text("Surface"),
	Column::Text("Tile"),
];

static Surface_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Args"),
	Column::Text("Evidence"),
	Column::Unsigned("GeneratedCount"),
	Column::Text("GeneratedDigest"),
	Column::Text("Kind"),
	Column::Text("Match"),
	Column::Unsigned("NativeCount"),
	Column::Text("NativeDigest"),
	Column::Unsigned("OverrideCount"),
	Column::Text("OverrideDigest"),
	Column::Text("Provider"),
	Column::Text("Reason"),
	Column::Text("Result"),
	Column::Text("RowKind"),
	Column::Text("State"),
	Column::Text("Surface"),
	Column::Text("Tile"),
];

static Container_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Capability"),
	Column::Text("Certificate"),
	Column::Text("Codec"),
	Column::Text("Direction"),
	Column::Unsigned("Disabled"),
	Column::Text("EffectPolicy"),
	Column::Text("Event"),
	Column::Text("Family"),
	Column::Text("Guard"),
	Column::Text("Handle"),
	Column::Text("ID"),
	Column::Text("Implementation"),
	Column::Text("Key"),
	Column::Text("Kind"),
	Column::Text("Match"),
	Column::Text("Member"),
	Column::Unsigned("MissingOrStub"),
	Column::Text("Owner"),
	Column::Text("Pattern"),
	Column::Text("Provider"),
	Column::Text("Provenance"),
	Column::Text("ReplyPolicy"),
	Column::Text("Request"),
	Column::Text("Response"),
	Column::Text("RowKind"),
	Column::Text("RowState"),
	Column::Text("SessionScope"),
	Column::Text("Shape"),
	Column::Text("Source"),
	Column::Text("State"),
	Column::Text("Stream"),
	Column::Text("SupportScore"),
	Column::Text("Tests"),
	Column::Text("Tier"),
	Column::Text("Tile"),
	Column::Unsigned("Total"),
	Column::Text("TypeSignature"),
	Column::Text("Verification"),
	Column::Unsigned("Weight"),
];

static Process_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Capabilities"),
	Column::Text("Coverage"),
	Column::Text("ID"),
	Column::Text("Instances"),
	Column::Text("Kind"),
	Column::Text("Lifecycle"),
	Column::Text("Name"),
	Column::Text("Owner"),
	Column::Text("Platform"),
	Column::Text("Profile"),
	Column::Text("Provenance"),
	Column::Text("Status"),
	Column::Text("SupportedSchemas"),
	Column::Unsigned("SupportScore"),
	Column::Text("Verification"),
	Column::Unsigned("Weight"),
];

static SelfSolutionCertificate_Columns: &[Column::SchemaColumnType] = &[
	Column::Unsigned("Certificate_Count"),
	Column::Flag("Certificate_Holds"),
	Column::Unsigned("Conformance_Count"),
	Column::Flag("Conformance_Holds"),
	Column::Unsigned("Covered"),
	Column::Text("Descriptor_Digest"),
	Column::Text("Descriptor_ID"),
	Column::Flag("Exact"),
	Column::Unsigned("FallbackOnly"),
	Column::Flag("FixedPoint_Equivalent"),
	Column::Flag("FixedPoint_Stable"),
	Column::Unsigned("Fulfilled"),
	Column::Unsigned("Missing"),
	Column::Flag("Parity_Holds"),
	Column::Unsigned("Parity_Passed"),
	Column::Unsigned("Parity_Total"),
	Column::TextList("Problems"),
	Column::Text("Realized_Digest"),
	Column::Flag("Register_Valid"),
	Column::Flag("Report_Valid"),
	Column::Unsigned("Required"),
	Column::Unsigned("Residual_Gaps"),
	Column::Unsigned("Stub"),
	Column::Flag("VerificationPending"),
];

static AlembicFlow_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("CanonicalRestatement"),
	Column::TextList("Consolidations"),
	Column::TextList("Deletions"),
	Column::Text("FlowID"),
	Column::Unsigned("GeneticDistanceDenominator"),
	Column::Unsigned("GeneticDistanceNumerator"),
	Column::Text("Generalized"),
	Column::Text("Name"),
	Column::Text("Owner"),
	Column::Flag("Preserved"),
	Column::TextList("ReuseLinks"),
	Column::Text("Source"),
	Column::Text("State"),
	Column::Text("Target"),
	Column::TextList("Touched"),
	Column::Text("Transformation"),
	Column::Unsigned("TravelDenominator"),
	Column::Unsigned("TravelNumerator"),
	Column::Text("Witness"),
	Column::TextList("FollowUps"),
];

static AlembicBenchmarkReport_Columns: &[Column::SchemaColumnType] = &[
	Column::Flag("Complete"),
	Column::Unsigned("Consolidations"),
	Column::Unsigned("Deletions"),
	Column::Text("Evidence"),
	Column::Unsigned("Flows"),
	Column::Unsigned("GeneticDistanceDenominator"),
	Column::Unsigned("GeneticDistanceNumerator"),
	Column::Unsigned("MeasureCovered"),
	Column::Unsigned("MeasureDisabled"),
	Column::Unsigned("MeasureFulfilled"),
	Column::Unsigned("MeasureWeight"),
	Column::Text("Owner"),
	Column::Text("ReportID"),
	Column::Unsigned("ReuseDenominator"),
	Column::Unsigned("ReuseNumerator"),
	Column::Text("State"),
	Column::Unsigned("TravelDenominator"),
	Column::Unsigned("TravelNumerator"),
];

static FunctionalityRegistry_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("ID"),
	Column::Text("Name"),
	Column::Text("Family"),
	Column::Text("Plane"),
	Column::Text("Owner"),
	Column::Text("Primitive"),
	Column::Text("Source"),
	Column::Text("Generation"),
	Column::Text("State"),
	Column::TextList("Capabilities"),
	Column::Unsigned("Weight"),
	Column::Text("Evidence"),
	Column::Text("Surface"),
];

static TypeDescriptor_Columns: &[Column::SchemaColumnType] = &[
	Column::TextList("Aliases"),
	Column::TextList("Capabilities"),
	Column::Text("Category"),
	Column::TextList("Fields"),
	Column::Text("Family"),
	Column::Text("MetaType"),
	Column::Text("Module"),
	Column::Text("Name"),
	Column::TextList("Parents"),
	Column::TextList("Relations"),
	Column::TextList("Roles"),
	Column::TextList("Slots"),
	Column::Text("Source"),
	Column::Text("TypeID"),
];

static FeatureArea_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Capability"),
	Column::Text("DisabledReason"),
	Column::Text("Evidence"),
	Column::Text("FeatureID"),
	Column::Text("Kind"),
	Column::Text("Name"),
	Column::Text("OwnerClass"),
	Column::Text("Provenance"),
	Column::TextList("ReachableIn"),
];

static FeatureCoverage_Columns: &[Column::SchemaColumnType] = &[
	Column::Text("Capability"),
	Column::Text("Class"),
	Column::Text("Evidence"),
	Column::Text("FeatureID"),
	Column::Text("FeatureKind"),
	Column::Text("Group"),
	Column::Text("Owner"),
	Column::Text("Reason"),
	Column::Text("Variant"),
	Column::Text("Verification"),
];

static SourceInventory_Columns: &[Column::SchemaColumnType] = &[
	Column::Unsigned("Bytes"),
	Column::Text("Crate"),
	Column::Text("Declaration"),
	Column::Text("Digest"),
	Column::Flag("Inline"),
	Column::Text("Language"),
	Column::Unsigned("Line"),
	Column::Text("Module"),
	Column::Text("ModulePath"),
	Column::Text("Name"),
	Column::Text("Origin"),
	Column::Text("ParentModule"),
	Column::Text("Path"),
	Column::Text("RowKind"),
	Column::Text("Target"),
	Column::Text("TestKind"),
	Column::Text("TypeID"),
];

static Declarations: [Declaration::SchemaDeclaration; 27] = [
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Producer: "Maintain.DecisionPolicy",

		Version: 2,

		Columns: DecisionPolicy_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::StateAuthority,

		Producer: "Maintain.StateAuthority",

		Version: 2,

		Columns: StateAuthority_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::CrossLanguage,

		Producer: "Maintain.Codegen.DTO",

		Version: 2,

		Columns: CrossLanguage_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::MainThreadProtocol,

		Producer: "Maintain.Codegen.MainThreadProtocol",

		Version: 2,

		Columns: MainThreadProtocol_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ConfigurationModel,

		Producer: "Rest.Fact.Upstream.Contribution",

		Version: 2,

		Columns: ConfigurationModel_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::FeatureGraph,

		Producer: "Maintain.FeatureCore",

		Version: 2,

		Columns: FeatureGraph_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::KnowledgeDCEPlan,

		Producer: "Maintain.KnowledgeDCE",

		Version: 2,

		Columns: KnowledgeDCEPlan_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::KnowledgeDCEState,

		Producer: "Maintain.KnowledgeDCE",

		Version: 2,

		Columns: KnowledgeDCEState_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ContributionGraphReport,

		Producer: "Maintain.ContributionGraph",

		Version: 2,

		Columns: ContributionGraphReport_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ProvenanceLedger,

		Producer: "Maintain.Provenance",

		Version: 2,

		Columns: ProvenanceLedger_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::IdentifierVocabulary,

		Producer: "Maintain.Codegen.Identity",

		Version: 2,

		Columns: IdentifierVocabulary_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ContributionRegistry,

		Producer: "Rest.Fact.Upstream.Contribution",

		Version: 2,

		Columns: ContributionRegistry_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ImplementationState,

		Producer: "Maintain.Derive.Implementation",

		Version: 2,

		Columns: ImplementationState_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::ReactorConformanceCertificate,

		Producer: "Mountain.ReactorConformance",

		Version: 2,

		Columns: ReactorConformanceCertificate_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::GenerationRegistry,

		Producer: "Maintain.Registry",

		Version: 2,

		Columns: GenerationRegistry_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::Protocol,

		Producer: "Maintain.Codegen.Protocol",

		Version: 2,

		Columns: Protocol_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::Surface,

		Producer: "Maintain.Codegen.Surface",

		Version: 2,

		Columns: Surface_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::Container,

		Producer: "Maintain.Codegen.Transport",

		Version: 2,

		Columns: Container_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::Process,

		Producer: "Maintain.Codegen.Transport",

		Version: 2,

		Columns: Process_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::SelfSolutionCertificate,

		Producer: "Maintain.SelfSolution",

		Version: 2,

		Columns: SelfSolutionCertificate_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::AlembicFlow,

		Producer: "Maintain.Codegen.Alembic",

		Version: 2,

		Columns: AlembicFlow_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::AlembicBenchmarkReport,

		Producer: "Maintain.Codegen.Alembic",

		Version: 2,

		Columns: AlembicBenchmarkReport_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::FunctionalityRegistry,

		Producer: "Maintain.Functionality",

		Version: 2,

		Columns: FunctionalityRegistry_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::TypeDescriptor,

		Producer: "Maintain.Codegen.Transport",

		Version: 2,

		Columns: TypeDescriptor_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::FeatureArea,

		Producer: "Maintain.FeatureCoverage",

		Version: 2,

		Columns: FeatureArea_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::FeatureCoverage,

		Producer: "Maintain.FeatureCoverage",

		Version: 2,

		Columns: FeatureCoverage_Columns,
	},
	Declaration::SchemaDeclaration {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Producer: "Maintain.SourceInventory",

		Version: 2,

		Columns: SourceInventory_Columns,
	},
];

static Slots_Core: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
];

static Slots_StateAuthority: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Authority,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Channel,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Facets,
];

static Slots_Shape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Shape,
];

static Slots_ContextShape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Shape,
];

static Slots_MeasuredShape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Shape,
];

static Slots_Certificate: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Facets,
];

static Slots_AlembicFlow: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Shape,
];

static Slots_Full: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Authority,
	Carrier::Slot::Enum::Rule,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Channel,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Ability,
	Carrier::Slot::Enum::View,
	Carrier::Slot::Enum::Store,
	Carrier::Slot::Enum::Layout,
	Carrier::Slot::Enum::Wire,
	Carrier::Slot::Enum::Shape,
	Carrier::Slot::Enum::Facets,
];

/// The closed canonical Container slot set one derived kind binds.
pub fn Slot_Set(Kind: Kind::DerivedKindEnum) -> &'static [Carrier::Slot::Enum] {
	match Kind {
		Kind::DerivedKindEnum::DecisionPolicy => Slots_Core,

		Kind::DerivedKindEnum::StateAuthority => Slots_StateAuthority,

		Kind::DerivedKindEnum::CrossLanguage => Slots_Shape,

		Kind::DerivedKindEnum::MainThreadProtocol => Slots_Full,

		Kind::DerivedKindEnum::ConfigurationModel => Slots_ContextShape,

		Kind::DerivedKindEnum::FeatureGraph => Slots_Full,

		Kind::DerivedKindEnum::KnowledgeDCEPlan => Slots_ContextShape,

		Kind::DerivedKindEnum::KnowledgeDCEState => Slots_ContextShape,

		Kind::DerivedKindEnum::ContributionGraphReport => Slots_Full,

		Kind::DerivedKindEnum::ProvenanceLedger => Slots_MeasuredShape,

		Kind::DerivedKindEnum::IdentifierVocabulary => Slots_Core,

		Kind::DerivedKindEnum::ContributionRegistry => Slots_Full,

		Kind::DerivedKindEnum::ImplementationState => Slots_Full,

		Kind::DerivedKindEnum::ReactorConformanceCertificate => {
			Slots_Certificate
		},

		Kind::DerivedKindEnum::GenerationRegistry => Slots_Full,

		Kind::DerivedKindEnum::Protocol => Slots_Full,

		Kind::DerivedKindEnum::Surface => Slots_Full,

		Kind::DerivedKindEnum::Container => Slots_Full,

		Kind::DerivedKindEnum::Process => Slots_Full,

		Kind::DerivedKindEnum::SelfSolutionCertificate => Slots_Certificate,

		Kind::DerivedKindEnum::AlembicFlow => Slots_AlembicFlow,

		Kind::DerivedKindEnum::AlembicBenchmarkReport => Slots_Certificate,

		Kind::DerivedKindEnum::FunctionalityRegistry => Slots_Full,

		Kind::DerivedKindEnum::TypeDescriptor => Slots_Full,

		Kind::DerivedKindEnum::FeatureArea => Slots_Full,

		Kind::DerivedKindEnum::FeatureCoverage => Slots_Full,

		Kind::DerivedKindEnum::SourceInventory => Slots_Full,
	}
}

/// Every declared derived schema, in `Kind::All` order.
pub fn Fn() -> &'static [Declaration::SchemaDeclaration] { &Declarations }

use super::{Column, Declaration};
use crate::Derived::Kind;
