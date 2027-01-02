//! # Tabular::Storage::Table::Derived::Declarations: the one authored derived-kind table declaration
//!
//! ## Contract
//!
//! - `Define_Derived_Kind_Table!` is the one authored declaration of every
//!   derived kind: variant/doc, stable `Name`, table name, owning `Producer`,
//!   schema `Version`, codec `Tag`, declared `Columns`, canonical `Slots` set
//!   and optional `Migration` spec (default `1 -> 2` `CanonicalSlots`
//!   `Canonicalize`). It expands through a caller-supplied callback so Tabular
//!   emits the per-kind table constants and Store emits its Kind, Schema,
//!   Codec and Migration registries from this single row list.
//!
//! ## Limits
//!
//! - Data declaration only; codec, schema and migration behavior live in
//!   `LibraryStore::Derived`.

#[macro_export]
macro_rules! Define_Derived_Kind_Table {
	($Callback:ident) => {
		$Callback! {
			DecisionPolicy {
				Doc: "RPC ownership and decision policy rows.",
				Name: "DecisionPolicy",
				Table: "DerivedDecisionPolicy",
				Producer: "Maintain.DecisionPolicy",
				Version: 2,
				Tag: 1,
				Columns: [ Text("Key"), Text("Kind"), Text("Provenance"), Text("Reason"), Text("Value") ],
				Slots: Core
			},
			StateAuthority {
				Doc: "State-authority matrix rows.",
				Name: "StateAuthority",
				Table: "DerivedStateAuthority",
				Producer: "Maintain.StateAuthority",
				Version: 2,
				Tag: 2,
				Columns: [ Text("Authority"), TextList("Channels"), Unsigned("Deleted"), TextList("DomMirrors"), Unsigned("Gated"), TextList("InstallSites"), TextList("Mirrors"), Unsigned("Pending"), TextList("Projections"), TextList("RemovedSymbols"), Unsigned("ReportOnly"), TextList("SourceDigests"), TextList("UpstreamServices") ],
				Slots: StateAuthority
			},
			CrossLanguage {
				Doc: "Cross-language contract rows.",
				Name: "CrossLanguage",
				Table: "DerivedCrossLanguage",
				Producer: "Maintain.Codegen.DTO",
				Version: 2,
				Tag: 3,
				Columns: [ Text("Contract"), Text("Doc"), TextList("Fields"), Text("Kind"), TextList("Pins"), Text("Schema"), Text("SourceDigest") ],
				Slots: Shape
			},
			MainThreadProtocol {
				Doc: "Main-thread protocol rows.",
				Name: "MainThreadProtocol",
				Table: "DerivedMainThreadProtocol",
				Producer: "Maintain.Codegen.MainThreadProtocol",
				Version: 2,
				Tag: 4,
				Columns: [ Flag("Async"), TextList("Channels"), Text("Direction"), Flag("Event"), Text("EventForwarding"), Text("Guard"), Text("Method"), Flag("MountainForward"), Text("MountainReply"), Text("ObjectKey"), Text("Origin"), Text("Owner"), TextList("ParameterShape"), Text("Payload"), Text("Policy"), Text("ProviderIDOwner"), Flag("RawRelay"), Text("Refresh"), Flag("Register"), Text("Request"), Flag("RequiresReplyRouting"), Text("Response"), Flag("ReturnVoid"), Text("Shape"), Text("SideEffect"), Text("StockReply"), TextList("TypeNames"), Text("Wire") ],
				Slots: Full
			},
			ConfigurationModel {
				Doc: "Configuration model rows.",
				Name: "ConfigurationModel",
				Table: "DerivedConfigurationModel",
				Producer: "Rest.Fact.Upstream.Contribution",
				Version: 2,
				Tag: 5,
				Columns: [ Text("Default"), Text("Description"), TextList("Enum"), Flag("HasDefault"), Unsigned("Line"), Text("Module"), Text("Owner"), TextList("Scope"), Text("Source"), Text("Symbol"), Text("Type") ],
				Slots: ContextShape
			},
			FeatureGraph {
				Doc: "Canonical feature graph nodes and edges (feature -> dependencies -> profiles -> capabilities -> gates -> projections).",
				Name: "FeatureGraph",
				Table: "DerivedFeatureGraph",
				Producer: "Maintain.FeatureCore",
				Version: 2,
				Tag: 6,
				Columns: [ Text("Base"), TextList("Capabilities"), Text("Capability"), TextList("CargoFeatures"), Text("CargoProfile"), Text("Classification"), TextList("Conformance"), Text("Consumer"), Text("Default"), TextList("Defines"), TextList("DerivedFeatures"), Text("Domain"), TextList("EnabledFeatures"), Text("ExtensionHost"), TextList("ExtensionHosts"), Text("Feature"), Text("Flavor"), TextList("Flavors"), Text("Format"), Text("From"), Text("GateKind"), TextList("Hosts"), Text("ID"), Text("Kind"), Text("Name"), Text("NonReactor"), Text("Owner"), Text("Path"), Text("Policy"), Text("Producer"), TextList("ProfileFeatures"), TextList("Profiles"), Text("Provenance"), Text_Or_Flag("Reactor"), TextList("Requires"), Text("Shell"), Text("Strategy"), Text("Summary"), TextList("TestHooks"), Text("TierGate"), Text("TierRationale"), TextList("Tiers"), Text("To"), Text("Transport"), TextList("Transports"), Text("Type"), Text("Value"), TextList("Values"), Text("Workbench"), TextList("Workbenches") ],
				Slots: Full
			},
			KnowledgeDCEPlan {
				Doc: "Knowledge-driven DCE plan rows (summary, profiles, variants, overlays).",
				Name: "KnowledgeDCEPlan",
				Table: "DerivedKnowledgeDCEPlan",
				Producer: "Maintain.KnowledgeDCE",
				Version: 2,
				Tag: 7,
				Columns: [ Flag("Flag"), Text("Kind"), Unsigned("Number"), Text("Path"), Text("Section"), Text("Text") ],
				Slots: ContextShape
			},
			KnowledgeDCEState {
				Doc: "Knowledge-driven DCE state rows (stage keys, digests, services cache).",
				Name: "KnowledgeDCEState",
				Table: "DerivedKnowledgeDCEState",
				Producer: "Maintain.KnowledgeDCE",
				Version: 2,
				Tag: 8,
				Columns: [ Flag("Flag"), Text("Kind"), Unsigned("Number"), Text("Path"), Text("Section"), Text("Text") ],
				Slots: ContextShape
			},
			ContributionGraphReport {
				Doc: "Contribution graph report rows (counts, liveness, orphans, gates).",
				Name: "ContributionGraphReport",
				Table: "DerivedContributionGraphReport",
				Producer: "Maintain.ContributionGraph",
				Version: 2,
				Tag: 9,
				Columns: [ Unsigned("ActivationEvents"), Unsigned("ActivationRefs"), Unsigned("APIProposals"), Text("Browser"), Text("Code"), Text("Command"), Flag("CommandKnown"), Unsigned("Commands"), Text("Confidence"), Unsigned("Configurations"), Text("Container"), Flag("ContainerKnown"), Unsigned("ContextKeys"), Flag("Declared"), Text("Digest"), Text("Directory"), Unsigned("Edges"), TextList("EnabledBy"), Text("Event"), Text("Expression"), Text("Extension"), Unsigned("ExtensionDependencies"), Text("ExtensionHost"), Unsigned("ExtensionPoints"), Unsigned("ExtensionRefs"), Unsigned("Extensions"), Unsigned("FactRefs"), TextList("Features"), TextList("FileExtensions"), Unsigned("Findings"), Text("From"), Unsigned("Gates"), Unsigned("Grammars"), Text("Group"), Text("ID"), TextList("ImportedBy"), Unsigned("Inputs"), Text("Key"), Unsigned("KeybindingRefs"), Unsigned("Keybindings"), Text("Kind"), Text("Label"), Text("Language"), Unsigned("Languages"), Unsigned("Line"), Unsigned("LiveActivationEvents"), Unsigned("LiveAPIProposals"), Unsigned("LiveCommands"), Unsigned("LiveConfigurations"), Unsigned("LiveContextKeys"), TextList("LiveEntries"), Unsigned("LiveExtensionDependencies"), Unsigned("LiveExtensionPoints"), Unsigned("LiveExtensions"), Unsigned("LiveGrammars"), Unsigned("LiveKeybindings"), Unsigned("LiveLanguages"), Unsigned("LiveMenus"), Unsigned("LiveModules"), Unsigned("Liveness"), Unsigned("LiveProfiles"), Unsigned("LiveThemes"), Unsigned("LiveViewContainers"), Unsigned("LiveViews"), Text("Location"), Text("Main"), Text("Menu"), Unsigned("MenuRefs"), Unsigned("Menus"), Text("Message"), Text("Module"), TextList("Modules"), Text("Name"), Flag("Orphan"), Unsigned("Orphans"), Text("Owner"), TextList("Owners"), Text("Path"), Text("Platform"), Text("Product"), Text("Profile"), Unsigned("Profiles"), Text("Proposal"), Unsigned("PruneCandidates"), TextList("ReachableIn"), TextList("ReachableSides"), Text("Reason"), Flag("Referenced"), Unsigned("References"), Flag("Resolved"), Text("Schema"), Text("ScopeName"), Text("Severity"), Text("SHA256"), Text("Shell"), Text("Side"), Text("Source"), Text("Subject"), Unsigned("Themes"), Text("Title"), Text("To"), Text("Type"), Text("UITheme"), Text("Variant"), Text("Version"), Unsigned("ViewContainers"), Unsigned("Views"), Text("When"), Text("Workbench"), Unsigned("WorkbenchModules") ],
				Slots: Full
			},
			ProvenanceLedger {
				Doc: "Provenance manifest entries over the generation ledger.",
				Name: "ProvenanceLedger",
				Table: "DerivedProvenanceLedger",
				Producer: "Maintain.Provenance",
				Version: 2,
				Tag: 10,
				Columns: [ Text("Certificate"), Text("Digest"), Text("Domain"), Text("Generator"), Text("ID"), Text("Input"), TextList("Inputs"), Text("Key"), Text("Kind"), Text("Ledger"), Text("Machine"), Unsigned("Order"), TextList("Outputs"), Text("Policy"), Text("Producer"), Text("Regen"), Text("Schema"), Text("Version") ],
				Slots: MeasuredShape
			},
			IdentifierVocabulary {
				Doc: "Store-backed VS Code identifier vocabulary rows (command, menu, keybinding, view, configuration, context and status-bar identifiers); the compile-time folded `LanguageID` enum is not stored.",
				Name: "IdentifierVocabulary",
				Table: "DerivedIdentifierVocabulary",
				Producer: "Maintain.Codegen.Identity",
				Version: 2,
				Tag: 11,
				Columns: [ Text("Identifier"), Text("Member"), Unsigned("Ordinal"), Text("Vocabulary") ],
				Slots: Core
			},
			ContributionRegistry {
				Doc: "Contribution registry rows (commands, menus, keybindings, when-clauses, configuration keys, views and activation events) projected from the contribution facts and the shared store; the runtime command gateway keeps only its folded routed/relay rows.",
				Name: "ContributionRegistry",
				Table: "DerivedContributionRegistry",
				Producer: "Rest.Fact.Upstream.Contribution",
				Version: 2,
				Tag: 12,
				Columns: [ Unsigned("Activation_Count"), Text("Arguments"), Text("Capability"), Text("Command"), Text("Container"), Unsigned("Count"), Text("Derivation"), TextList("Derivations"), Text("Dispatch"), TextList("Enablement"), Unsigned("Entries"), Text("Event"), Text("Expression"), Text("Extension"), Unsigned("Extensions"), Text("Group"), Text("Handler_Key"), Flag("Has_Default"), Text("ID"), Text("Key"), Unsigned("Keybinding_Count"), TextList("Keybindings"), Text("Kind"), Unsigned("Line"), TextList("Manifest_Owners"), Text("Menu"), Unsigned("Menu_Count"), TextList("Menus"), Text("Module"), TextList("Modules"), Text("Name"), Text("Owner"), Text("Platform"), Text("Reason"), Text("Reply"), Text("Route"), Text("Route_Owner"), Flag("Routed"), Text("Scope"), Text("Side"), Text("Source"), Text("Source_Owner"), Text("State"), Text("Subject"), Text("Type"), TextList("Views"), Text("When") ],
				Slots: Full
			},
			ImplementationState {
				Doc: "Implementation-state ledger rows (metadata, states, transitions, invariants, sources, module trees, counts, per-entity rows, missing ids, in-flight changes, candidates, verification and completed changes) derived by Maintain from the committed tables and facts.",
				Name: "ImplementationState",
				Table: "DerivedImplementationState",
				Producer: "Maintain.Derive.Implementation",
				Version: 2,
				Tag: 13,
				Columns: [ Text("Agent"), TextList("Affects"), Text("Basis"), Text("Candidate"), TextList("Checked"), Text("CountName"), Unsigned("CountValue"), Text("Declaration"), TextList("DerivedFrom"), Text("Directory"), Text("Event"), TextList("Evidence"), Text("Family"), TextList("Findings"), Text("From"), Text("Guard"), Text("ID"), Unsigned("Implemented"), Flag("InFlight"), Text("Kind"), Text("Meaning"), Unsigned("Missing"), Text("Mode"), Text("Module"), Text("Name"), Text("Note"), Text("Owner"), Text("Path"), Text("Provider"), Text("Revision"), Unsigned("RowCount"), Text("Schema"), TextList("Scope"), Text("Section"), Text("SourceID"), Text("SourceKind"), Text("SourcePath"), Text("SourceRole"), Unsigned("SourceRows"), Text("Stage"), Text("State"), Text("Status"), Text("Task"), Text("Text"), Text("To"), Unsigned("SurfaceRows") ],
				Slots: Full
			},
			ReactorConformanceCertificate {
				Doc: "Reactor conformance certificate rows: one summary row keyed `Report` and one row per recorded `(surface, family)` certificate keyed `Certificate/<Surface>\\u{1f}<Family>`.",
				Name: "ReactorConformanceCertificate",
				Table: "DerivedReactorConformanceCertificate",
				Producer: "Mountain.ReactorConformance",
				Version: 2,
				Tag: 15,
				Columns: [ Unsigned("CertificateCount"), Unsigned("Checks"), Flag("Exact"), Unsigned("ExactCertificateCount"), Unsigned("ExactEndpointCount"), TextList("ExactEndpoints"), Text("Endpoint"), Unsigned("Failed"), TextList("Families"), Text("Family"), Unsigned("FamilyCount"), Text("Fidelity"), Unsigned("Gaps"), Text("Generator"), Text("Oracle"), Unsigned("Passed"), Unsigned("SchemaVersion"), Text("Suite"), Unsigned("Suites"), Unsigned("Unsupported") ],
				Slots: Certificate
			},
			GenerationRegistry {
				Doc: "Generation registry rows (header, owners, generators, artifacts, findings, overlaps and splice allowlist) projected from the typed Maintain `Registry` tables for cross-Element consumers.",
				Name: "GenerationRegistry",
				Table: "DerivedGenerationRegistry",
				Producer: "Maintain.Registry",
				Version: 2,
				Tag: 16,
				Columns: [ Text("Certificate"), Text("CertificatePolicy"), Unsigned("Count"), Text("Detail"), Text("Domain"), Text("Effect"), Text("EmissionKind"), Text("Gate"), Text("ID"), TextList("Inputs"), Text("Kind"), Text("Language"), Text("Mechanism"), Text("Mode"), Text("Model"), Text("Name"), Unsigned("Order"), TextList("Outputs"), Text("Owner"), Text("Path"), Text("Pattern"), Text("Policy"), Text("Producer"), TextList("Provides"), Text("Reason"), Text("Regen"), Text("Renderer"), TextList("Renderers"), Text("Root"), Text("Schema"), Text("Source"), Text("Status"), Text("Task"), Text("Version"), TextList("Writers") ],
				Slots: Full
			},
			Protocol {
				Doc: "ExtHostRPC protocol rows (handler, method, dispatch, gap and summary rows) derived from the upstream `extHost.protocol.ts` fact and the typed protocol policy by `Maintain.Codegen.Protocol`.",
				Name: "Protocol",
				Table: "DerivedProtocol",
				Producer: "Maintain.Codegen.Protocol",
				Version: 2,
				Tag: 17,
				Columns: [ Unsigned("DispatchCount"), Text("DispatchDigest"), Unsigned("GapCount"), Text("GapDigest"), Unsigned("HandlerCount"), Text("HandlerDigest"), Text("Match"), Text("Method"), Unsigned("MethodCount"), Text("MethodDigest"), Text("Provider"), Text("Reason"), Text("RowKind"), Text("Shape"), Text("Side"), Text("State"), Text("Surface"), Text("Tile") ],
				Slots: Full
			},
			Surface {
				Doc: "Surface table rows (generated surface rows, authored override rows, Native handler rows and summary rows) derived from the upstream VS Code facts and the typed surface policy by `Maintain.Codegen.Surface`.",
				Name: "Surface",
				Table: "DerivedSurface",
				Producer: "Maintain.Codegen.Surface",
				Version: 2,
				Tag: 18,
				Columns: [ Text("Args"), Text("Evidence"), Unsigned("GeneratedCount"), Text("GeneratedDigest"), Text("Kind"), Text("Match"), Unsigned("NativeCount"), Text("NativeDigest"), Unsigned("OverrideCount"), Text("OverrideDigest"), Text("Provider"), Text("Reason"), Text("Result"), Text("RowKind"), Text("State"), Text("Surface"), Text("Tile") ],
				Slots: Full
			},
			Container {
				Doc: "Canonical Container rows (`Carrier::Container<SurfaceKind>`): one per typed VS Code surface member plus a measurement `Summary` row derived by `DeriveTransport::Transport::Project::SurfaceDescriptor` and emitted by `Maintain.Codegen.Transport`.",
				Name: "Container",
				Table: "DerivedContainer",
				Producer: "Maintain.Codegen.Transport",
				Version: 2,
				Tag: 19,
				Columns: [ Text("Capability"), Text("Certificate"), Text("Codec"), Text("Direction"), Unsigned("Disabled"), Text("EffectPolicy"), Text("Event"), Text("Family"), Text("Guard"), Text("Handle"), Text("ID"), Text("Implementation"), Text("Key"), Text("Kind"), Text("Match"), Text("Member"), Unsigned("MissingOrStub"), Text("Owner"), Text("Pattern"), Text("Provider"), Text("Provenance"), Text("ReplyPolicy"), Text("Request"), Text("Response"), Text("RowKind"), Text("RowState"), Text("SessionScope"), Text("Shape"), Text("Source"), Text("State"), Text("Stream"), Text("SupportScore"), Text("Tests"), Text("Tier"), Text("Tile"), Unsigned("Total"), Text("TypeSignature"), Text("Verification"), Unsigned("Weight") ],
				Slots: Full
			},
			Process {
				Doc: "Canonical `Common::Surface::Schema::ProcessRow` rows derived by `DeriveTransport::Transport::Project::Process` and emitted by `Maintain.Codegen.Transport`.",
				Name: "Process",
				Table: "DerivedProcess",
				Producer: "Maintain.Codegen.Transport",
				Version: 2,
				Tag: 20,
				Columns: [ Text("Capabilities"), Text("Coverage"), Text("ID"), Text("Instances"), Text("Kind"), Text("Lifecycle"), Text("Name"), Text("Owner"), Text("Platform"), Text("Profile"), Text("Provenance"), Text("Status"), Text("SupportedSchemas"), Unsigned("SupportScore"), Text("Verification"), Unsigned("Weight") ],
				Slots: Full
			},
			SelfSolutionCertificate {
				Doc: "Canonical self-solution certificate rows (descriptor/realized digests, fixed-point equivalence/stability, parity/conformance/certificate counts, coverage/fulfillment, absence counts, residual gaps, exactness and verification-pending) derived by `Derivation::SelfSolution` and published by Maintain.",
				Name: "SelfSolutionCertificate",
				Table: "DerivedSelfSolutionCertificate",
				Producer: "Maintain.SelfSolution",
				Version: 2,
				Tag: 21,
				Columns: [ Unsigned("Certificate_Count"), Flag("Certificate_Holds"), Unsigned("Conformance_Count"), Flag("Conformance_Holds"), Unsigned("Covered"), Text("Descriptor_Digest"), Text("Descriptor_ID"), Flag("Exact"), Unsigned("FallbackOnly"), Flag("FixedPoint_Equivalent"), Flag("FixedPoint_Stable"), Unsigned("Fulfilled"), Unsigned("Missing"), Flag("Parity_Holds"), Unsigned("Parity_Passed"), Unsigned("Parity_Total"), TextList("Problems"), Text("Realized_Digest"), Flag("Register_Valid"), Flag("Report_Valid"), Unsigned("Required"), Unsigned("Residual_Gaps"), Unsigned("Stub"), Flag("VerificationPending") ],
				Slots: Certificate
			},
			AlembicFlow {
				Doc: "Canonical alembic flow rows (`AlembicFlow = Container<AlembicFlowSubject>`): one row per `Carrier::AlembicModel::Seed_Register()` flow keyed by `FlowID` (touched artifacts, canonical restatement, generalized reusable type/framework, typed reuse links, preservation witness, travel and genetic-distance ratios, consolidations, deletions, owner, follow-ups and canonical lifecycle state) projected and published by the Alembic register projection (`Maintain.Codegen.Alembic`).",
				Name: "AlembicFlow",
				Table: "DerivedAlembicFlow",
				Producer: "Maintain.Codegen.Alembic",
				Version: 2,
				Tag: 22,
				Columns: [ Text("CanonicalRestatement"), TextList("Consolidations"), TextList("Deletions"), Text("FlowID"), Unsigned("GeneticDistanceDenominator"), Unsigned("GeneticDistanceNumerator"), Text("Generalized"), Text("Name"), Text("Owner"), Flag("Preserved"), TextList("ReuseLinks"), Text("Source"), Text("State"), Text("Target"), TextList("Touched"), Text("Transformation"), Unsigned("TravelDenominator"), Unsigned("TravelNumerator"), Text("Witness"), TextList("FollowUps") ],
				Slots: AlembicFlow
			},
			AlembicBenchmarkReport {
				Doc: "Canonical alembic benchmark report rows (`AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>`): the travel/genetic-distance/reuse ratios, consolidations, deletions, complete flag and `ContainerMeasure` inputs keyed by `ReportID`, projected and published by the Alembic register projection (`Maintain.Codegen.Alembic`).",
				Name: "AlembicBenchmarkReport",
				Table: "DerivedAlembicBenchmarkReport",
				Producer: "Maintain.Codegen.Alembic",
				Version: 2,
				Tag: 23,
				Columns: [ Flag("Complete"), Unsigned("Consolidations"), Unsigned("Deletions"), Text("Evidence"), Unsigned("Flows"), Unsigned("GeneticDistanceDenominator"), Unsigned("GeneticDistanceNumerator"), Unsigned("MeasureCovered"), Unsigned("MeasureDisabled"), Unsigned("MeasureFulfilled"), Unsigned("MeasureWeight"), Text("Owner"), Text("ReportID"), Unsigned("ReuseDenominator"), Unsigned("ReuseNumerator"), Text("State"), Unsigned("TravelDenominator"), Unsigned("TravelNumerator") ],
				Slots: Certificate
			},
			FunctionalityRegistry {
				Doc: "Canonical FunctionalityRegistry rows (`Functionality = Container<FunctionalityKind>`): one row per registered functionality descriptor keyed by its ID and projected by `Maintain.Functionality` from `Carrier::FunctionalityModel`.",
				Name: "FunctionalityRegistry",
				Table: "DerivedFunctionalityRegistry",
				Producer: "Maintain.Functionality",
				Version: 2,
				Tag: 24,
				Columns: [ Text("ID"), Text("Name"), Text("Family"), Text("Plane"), Text("Owner"), Text("Primitive"), Text("Source"), Text("Generation"), Text("State"), TextList("Capabilities"), Unsigned("Weight"), Text("Evidence"), Text("Surface") ],
				Slots: Full
			},
			TypeDescriptor {
				Doc: "Canonical Ontology TypeDescriptor rows (`TypeDescriptor = Container<TypeDescriptorKind>`): one row per canonical type descriptor keyed by its `TypeID` (`NoticeID`), projected by `Store::Derived::Ontology` and emitted by `Maintain.Codegen.Transport`; `TypeRegistry` and `TypeGraph` are typed read models derived from these rows, never parallel tables.",
				Name: "TypeDescriptor",
				Table: "DerivedTypeDescriptor",
				Producer: "Maintain.Codegen.Transport",
				Version: 2,
				Tag: 25,
				Columns: [ TextList("Aliases"), TextList("Capabilities"), Text("Category"), TextList("Fields"), Text("Family"), Text("MetaType"), Text("Module"), Text("Name"), TextList("Parents"), TextList("Relations"), TextList("Roles"), TextList("Slots"), Text("Source"), Text("TypeID") ],
				Slots: Full
			},
			FeatureArea {
				Doc: "Canonical feature taxonomy rows (`FeatureArea = Container<FeatureAreaKind>`): one row per upstream `FeatureArea` fact keyed by its `FeatureID` with the registry capability, owner class, disabled reason and evidence, derived and published by `Maintain.FeatureCoverage`.",
				Name: "FeatureArea",
				Table: "DerivedFeatureArea",
				Producer: "Maintain.FeatureCoverage",
				Version: 2,
				Tag: 26,
				Columns: [ Text("Capability"), Text("DisabledReason"), Text("Evidence"), Text("FeatureID"), Text("Kind"), Text("Name"), Text("OwnerClass"), Text("Provenance"), TextList("ReachableIn") ],
				Slots: Full
			},
			FeatureCoverage {
				Doc: "Canonical feature coverage cells (`FeatureCoverage = Container<FeatureCoverageKind>`): one row per `(FeatureID, profile)` keyed `Feature/<FeatureID>@<Profile>` carrying the closed class (`Stock`/`NativeGlue`/`Disabled`/`Gap`), owner, capability, reason, verification and evidence, derived and published by `Maintain.FeatureCoverage`.",
				Name: "FeatureCoverage",
				Table: "DerivedFeatureCoverage",
				Producer: "Maintain.FeatureCoverage",
				Version: 2,
				Tag: 27,
				Columns: [ Text("Capability"), Text("Class"), Text("Evidence"), Text("FeatureID"), Text("FeatureKind"), Text("Group"), Text("Owner"), Text("Reason"), Text("Variant"), Text("Verification") ],
				Slots: Full
			},
			SourceInventory {
				Doc: "Derived source-inventory rows (files, module declarations, type declarations and tests) keyed `File/<Path>`, `Module/<Path>#<Name>`, `Declaration/<TypeID>` or `Test/<Path>#<Name>`; derived and published by `Maintain.SourceInventory`.",
				Name: "SourceInventory",
				Table: "DerivedSourceInventory",
				Producer: "Maintain.SourceInventory",
				Version: 2,
				Tag: 28,
				Columns: [ Unsigned("Bytes"), Text("Crate"), Text("Declaration"), Text("Digest"), Flag("Inline"), Text("Language"), Unsigned("Line"), Text("Module"), Text("ModulePath"), Text("Name"), Text("Origin"), Text("ParentModule"), Text("Path"), Text("RowKind"), Text("Target"), Text("TestKind"), Text("TypeID") ],
				Slots: Full
			},
		}
	};
}
