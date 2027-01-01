//! # Carrier::Ontology::Migration::Manifest::Maintain: Element/Maintain declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Maintain.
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

const P0: &str = "Element/Maintain/AssetTables/Source/Facts.rs";

const P1: &str = "Element/Maintain/AssetTables/Source/Model.rs";

const P2: &str = "Element/Maintain/Boundary/Source/Elements/ElementSummary.rs";

const P3: &str = "Element/Maintain/Boundary/Source/Report/Summary.rs";

const P4: &str = "Element/Maintain/BuildArgument/Source/Library.rs";

const P5: &str = "Element/Maintain/BuildError/Source/Library.rs";

const P6: &str = "Element/Maintain/BuildManifest/Source/Library.rs";

const P7: &str = "Element/Maintain/BuildManifest/Source/Meta.rs";

const P8: &str = "Element/Maintain/BuildTarget/Source/Architecture.rs";

const P9: &str = "Element/Maintain/Census/Source/Report.rs";

const P10: &str = "Element/Maintain/CLIEliminate/Source/Library.rs";

const P11: &str = "Element/Maintain/CLIEliminate/Source/Stats.rs";

const P12: &str = "Element/Maintain/CodegenContract/Source/Contract/Facts.rs";

const P13: &str =
	"Element/Maintain/CodegenContract/Source/Contract/Families/Fold.rs";

const P14: &str = "Element/Maintain/CodegenContract/Source/Contract/Model.rs";

const P15: &str = "Element/Maintain/CodegenContract/Source/Contract/Render.rs";

const P16: &str = "Element/Maintain/CodegenDTO/Source/Derivation/DTO.rs";

const P17: &str =
	"Element/Maintain/CodegenDTO/Source/Generator/DTO/Alias/Node.rs";

const P18: &str = "Element/Maintain/CodegenIdentity/Source/Identity/Typed.rs";

const P19: &str =
	"Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Facts.rs";

const P20: &str =
	"Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs";

const P21: &str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Derive.rs";

const P22: &str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs";

const P23: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs";

const P24: &str =
	"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs";

const P25: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocolInference.rs";

const P26: &str = "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs";

const P27: &str = "Element/Maintain/CodegenOutput/Source/Output/Batch.rs";

const P28: &str = "Element/Maintain/CodegenProduct/Source/Product/Struct.rs";

const P29: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Policy.rs";

const P30: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs";

const P31: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Row.rs";

const P32: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Rows.rs";

const P33: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/BagKey.rs";

const P34: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Derived.rs";

const P35: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/FactRef.rs";

const P36: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs";

const P37: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Member.rs";

const P38: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Row.rs";

const P39: &str =
	"Element/Maintain/CodegenServices/Source/Services/Registry/RenderRust.rs";

const P40: &str =
	"Element/Maintain/CodegenServices/Source/Services/Registry/Row.rs";

const P41: &str =
	"Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs";

const P42: &str = "Element/Maintain/CodegenSync/Source/Sync/Artefact.rs";

const P43: &str = "Element/Maintain/CodegenSync/Source/Sync/ChannelEvent.ts";

const P45: &str = "Element/Maintain/CodegenSync/Source/Sync/Defines.ts";

const P46: &str = "Element/Maintain/CodegenSync/Source/Sync/Mirror/Request.rs";

const P47: &str =
	"Element/Maintain/CodegenSync/Source/Sync/Registry/Channel/Output.rs";

const P48: &str =
	"Element/Maintain/CodegenSync/Source/Sync/Registry/ChannelEvent/Binding.rs";

const P49: &str =
	"Element/Maintain/CodegenSync/Source/Sync/Registry/ChannelEvent/Row.rs";

const P50: &str = "Element/Maintain/CodegenSync/Source/Sync/Run/Fn.rs";

const P51: &str = "Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts";

const P52: &str = "Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Handler/ModuleSchema.rs";

const P53: &str =
	"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/WireOwner/Fn.rs";

const P54: &str =
	"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/WireOwner.rs";

const P55: &str =
	"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capability.rs";

const P56: &str = "Element/Maintain/CodegenTier/Source/Tier.ts";

const P57: &str =
	"Element/Maintain/CodegenTransport/Source/Output/Transport/Rust/Table.rs";

const P58: &str =
	"Element/Maintain/Configuration/Generated/ContributionGraph.ts";

const P59: &str =
	"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts";

const P60: &str = "Element/Maintain/Configuration/Source/AssetTables/Derive.rs";

const P61: &str =
	"Element/Maintain/Configuration/Source/Build/Contract/Decision.rs";

const P62: &str = "Element/Maintain/Configuration/Source/Build/Coordinator.rs";

const P63: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Wind.rs";

const P64: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs";

const P65: &str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Producer/Rest_Producer.rs";

const P66: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Prepare.rs";

const P67: &str = "Element/Maintain/Configuration/Source/Build/Driver/Export/Contract/Context.rs";

const P68: &str = "Element/Maintain/Configuration/Source/Build/Driver/Infer/Contract/Context.rs";

const P69: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Procedure/Handler.rs";

const P70: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Procedure/Outcome.rs";

const P71: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Procedure/Settle.rs";

const P72: &str = "Element/Maintain/Configuration/Source/Build/Driver/Substitute/Contract/Context.rs";

const P73: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Verify/Body.rs";

const P74: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Verify/IPC.rs";

const P75: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Verify/Manifest.rs";

const P76: &str =
	"Element/Maintain/Configuration/Source/Build/Driver/Verify/Resources.rs";

const P77: &str = "Element/Maintain/Configuration/Source/Build/Order.rs";

const P78: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Cache.rs";

const P79: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Checksum.rs";

const P80: &str = "Element/Maintain/Configuration/Source/Build/Package/CLI.rs";

const P81: &str = "Element/Maintain/Configuration/Source/Build/Package/Copy.rs";

const P82: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Digest.rs";

const P83: &str = "Element/Maintain/Configuration/Source/Build/Package/Emit.rs";

const P84: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Probe/Tests.rs";

const P85: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Probe.rs";

const P86: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Schema.rs";

const P87: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Stage.rs";

const P88: &str =
	"Element/Maintain/Configuration/Source/Build/Package/Tests.rs";

const P89: &str =
	"Element/Maintain/Configuration/Source/Build/Pipeline/Tests.rs";

const P90: &str = "Element/Maintain/Configuration/Source/Build/Pipeline.rs";

const P91: &str =
	"Element/Maintain/Configuration/Source/Build/Resolution/Host/Resolution.rs";

const P92: &str =
	"Element/Maintain/Configuration/Source/Build/Resolution/Plan.rs";

const P93: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor/Invariants.rs";

const P94: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor.rs";

const P95: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Overlay.rs";

const P96: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Overlay_Row.rs";

const P97: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Preset.rs";

const P98: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Profile.rs";

const P99: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Route_Row.rs";

const P100: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Route/Table/Tables.rs";

const P101: &str = "Element/Maintain/Configuration/Source/Build/Resolution/Variant/Resolution/Resolution.rs";

const P102: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Marker.rs";

const P103: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Run.rs";

const P104: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Tests.rs";

const P105: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Contract/Handoff.rs";

const P106: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Contract/Request.rs";

const P107: &str = "Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Marker.rs";

const P108: &str =
	"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Run.rs";

const P109: &str =
	"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Tests.rs";

const P110: &str =
	"Element/Maintain/Configuration/Source/Build/Transaction/Guard.rs";

const P111: &str =
	"Element/Maintain/Configuration/Source/Build/Transaction/Lock/Guard.rs";

const P112: &str = "Element/Maintain/Configuration/Source/Build/Watch.rs";

const P113: &str =
	"Element/Maintain/Configuration/Source/CLI/Build/Argument.rs";

const P114: &str = "Element/Maintain/Configuration/Source/CLI/Build/Verb.rs";

const P115: &str = "Element/Maintain/Configuration/Source/CLI/Root.rs";

const P116: &str =
	"Element/Maintain/Configuration/Source/CLI/Run/Contract/Argument.rs";

const P117: &str =
	"Element/Maintain/Configuration/Source/CLI/Run/Contract/Verb.rs";

const P118: &str = "Element/Maintain/Configuration/Source/CLI/Run/Generate/ContributionGraph.rs";

const P119: &str =
	"Element/Maintain/Configuration/Source/CLI/Run/Generate/Derivations.rs";

const P120: &str = "Element/Maintain/Configuration/Source/CLI/Verb.rs";

const P121: &str =
	"Element/Maintain/Configuration/Source/Codegen/Engine/All/Plan.rs";

const P122: &str =
	"Element/Maintain/Configuration/Source/Codegen/Engine/Verb.rs";

const P123: &str =
	"Element/Maintain/Configuration/Source/CommandWire/Derive.rs";

const P124: &str = "Element/Maintain/Configuration/Source/CommandWire/Facts.rs";

const P125: &str = "Element/Maintain/Configuration/Source/CommandWire/Model.rs";

const P126: &str =
	"Element/Maintain/Configuration/Source/CommandWire/Render.rs";

const P127: &str = "Element/Maintain/Configuration/Source/Configuration/Profile/CLI/Inspect/Resolve/JSON.rs";

const P128: &str = "Element/Maintain/Configuration/Source/Configuration/Profile/CLI/Inspect/Resolve/Model.rs";

const P129: &str =
	"Element/Maintain/Configuration/Source/Configuration/Profile.rs";

const P130: &str =
	"Element/Maintain/Configuration/Source/Configuration/Workbench/Feature.rs";

const P131: &str =
	"Element/Maintain/Configuration/Source/Configuration/Workbench.rs";

const P132: &str = "Element/Maintain/Configuration/Source/Configuration.rs";

const P133: &str =
	"Element/Maintain/Configuration/Source/ContributionGraph/Compute.rs";

const P134: &str =
	"Element/Maintain/Configuration/Source/ContributionGraph/DCE/Plan.rs";

const P135: &str =
	"Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs";

const P136: &str =
	"Element/Maintain/Configuration/Source/ContributionGraph/Liveness.rs";

const P137: &str =
	"Element/Maintain/Configuration/Source/Derivation/Catalog.rs";

const P138: &str =
	"Element/Maintain/Configuration/Source/Derivation/Conformance.rs";

const P139: &str =
	"Element/Maintain/Configuration/Source/Derivation/KnowledgeDCE.rs";

const P140: &str =
	"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs";

const P141: &str =
	"Element/Maintain/Configuration/Source/Derivation/RestFacts.rs";

const P142: &str =
	"Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs";

const P143: &str =
	"Element/Maintain/Configuration/Source/Derivation/Session.rs";

const P144: &str =
	"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs";

const P145: &str =
	"Element/Maintain/Configuration/Source/FeatureConformance/Compute.rs";

const P146: &str =
	"Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs";

const P147: &str =
	"Element/Maintain/Configuration/Source/FeatureConformance/Facts.rs";

const P148: &str =
	"Element/Maintain/Configuration/Source/FeatureConformance/Fork.rs";

const P149: &str =
	"Element/Maintain/Configuration/Source/FeatureConformance/Model.rs";

const P150: &str =
	"Element/Maintain/Configuration/Source/FeatureCore/Derive.rs";

const P151: &str =
	"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs";

const P152: &str =
	"Element/Maintain/Configuration/Source/FeatureCore/Render.rs";

const P153: &str =
	"Element/Maintain/Configuration/Source/FeatureCore/ServicePlan.rs";

const P154: &str =
	"Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs";

const P155: &str =
	"Element/Maintain/Configuration/Source/FeatureMatrix/Matrix.rs";

const P156: &str = "Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs";

const P157: &str = "Element/Maintain/Configuration/Source/Gate/Checks.rs";

const P158: &str = "Element/Maintain/Configuration/Source/Gate/Generation/Discover/Generation_Discovered.rs";

const P159: &str = "Element/Maintain/Configuration/Source/Gate/Incremental.rs";

const P160: &str = "Element/Maintain/Configuration/Source/Gate/Outcome.rs";

const P161: &str = "Element/Maintain/Configuration/Source/Gate/Stage.rs";

const P162: &str = "Element/Maintain/Configuration/Source/Inventory/Row.rs";

const P163: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Check.rs";

const P164: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Decide.rs";

const P165: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Derive.rs";

const P166: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Graph.rs";

const P167: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Ingest.rs";

const P168: &str = "Element/Maintain/Configuration/Source/KnowledgeDCE/Rows.rs";

const P169: &str = "Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs";

const P170: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Services.rs";

const P171: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Validate.rs";

const P172: &str =
	"Element/Maintain/Configuration/Source/KnowledgeDCE/Values.rs";

const P173: &str =
	"Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs";

const P174: &str = "Element/Maintain/Configuration/Source/Ownership/Domain.rs";

const P175: &str =
	"Element/Maintain/Configuration/Source/Ownership/Manifest.rs";

const P176: &str = "Element/Maintain/Configuration/Source/Ownership/Model.rs";

const P177: &str = "Element/Maintain/Configuration/Source/Ownership/Ratchet.rs";

const P178: &str =
	"Element/Maintain/Configuration/Source/Ownership/Size/Allowance.rs";

const P179: &str =
	"Element/Maintain/Configuration/Source/Ownership/Size/Model.rs";

const P180: &str =
	"Element/Maintain/Configuration/Source/Ownership/Size/Tests.rs";

const P181: &str = "Element/Maintain/Configuration/Source/Ownership/Tests.rs";

const P182: &str =
	"Element/Maintain/Configuration/Source/Performance/Metrics/Budget.rs";

const P183: &str =
	"Element/Maintain/Configuration/Source/Performance/Metrics/Certificate.rs";

const P184: &str =
	"Element/Maintain/Configuration/Source/Performance/Metrics/Package.rs";

const P185: &str =
	"Element/Maintain/Configuration/Source/Performance/Metrics/Side_Pass.rs";

const P186: &str =
	"Element/Maintain/Configuration/Source/Performance/Metrics.rs";

const P187: &str = "Element/Maintain/Configuration/Source/Performance/Trace.rs";

const P188: &str = "Element/Maintain/Configuration/Source/Policy/Cargo.rs";

const P189: &str = "Element/Maintain/Configuration/Source/Policy/Dangerous.rs";

const P190: &str = "Element/Maintain/Configuration/Source/Policy/Mode.rs";

const P191: &str = "Element/Maintain/Configuration/Source/Policy/NPM.rs";

const P192: &str = "Element/Maintain/Configuration/Source/Policy/Python.rs";

const P193: &str = "Element/Maintain/Configuration/Source/Policy/Registry.rs";

const P194: &str = "Element/Maintain/Configuration/Source/Policy/Scope/Discover/Support/Walk/Fences.rs";

const P195: &str = "Element/Maintain/Configuration/Source/Policy/Scope.rs";

const P196: &str = "Element/Maintain/Configuration/Source/Policy/Verify.rs";

const P197: &str = "Element/Maintain/Configuration/Source/Policy.rs";

const P198: &str = "Element/Maintain/Configuration/Source/Provenance/Check.rs";

const P199: &str = "Element/Maintain/Configuration/Source/Provenance/Domain.rs";

const P200: &str = "Element/Maintain/Configuration/Source/Provenance/Run.rs";

const P201: &str = "Element/Maintain/Configuration/Source/Provenance/Shard.rs";

const P202: &str =
	"Element/Maintain/Configuration/Source/Regenerate/Checkpoint.rs";

const P203: &str = "Element/Maintain/Configuration/Source/Regenerate/Stage.rs";

const P204: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Artifact.rs";

const P205: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Finding.rs";

const P206: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Owner.rs";

const P207: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Row.rs";

const P208: &str = "Element/Maintain/Configuration/Source/Registry/Ledger.rs";

const P209: &str =
	"Element/Maintain/Configuration/Source/Registry/Projection.rs";

const P210: &str = "Element/Maintain/Configuration/Source/Registry.rs";

const P211: &str =
	"Element/Maintain/Configuration/Source/Script/Contract/Action.rs";

const P212: &str =
	"Element/Maintain/Configuration/Source/Script/Contract/Verb.rs";

const P213: &str =
	"Element/Maintain/Configuration/Source/Template/Docs/Verify.rs";

const P214: &str =
	"Element/Maintain/Configuration/Source/Template/Profiles/Resolve.rs";

const P215: &str =
	"Element/Maintain/Configuration/Source/Template/Profiles/Source.rs";

const P216: &str = "Element/Maintain/Configuration/Source/Test/Cache.rs";

const P217: &str = "Element/Maintain/Configuration/Source/Test/Impact.rs";

const P218: &str = "Element/Maintain/Configuration/Source/Tools/Derive.rs";

const P219: &str =
	"Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs";

const P220: &str =
	"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs";

const P221: &str = "Element/Maintain/Configuration/Source/Tools.rs";

const P222: &str =
	"Element/Maintain/Configuration/Source/Update/Contract/Verb.rs";

const P223: &str =
	"Element/Maintain/Configuration/Source/Update/Inventory/Require/Binary.rs";

const P224: &str =
	"Element/Maintain/Configuration/Source/Update/Inventory/Require/Kind.rs";

const P225: &str =
	"Element/Maintain/Configuration/Source/Update/Inventory/Require/Package.rs";

const P226: &str =
	"Element/Maintain/Configuration/Source/Update/Inventory/Require/Status.rs";

const P227: &str =
	"Element/Maintain/Configuration/Source/Update/Inventory/Require.rs";

const P228: &str = "Element/Maintain/Configuration/Source/Update/Planning/Plan/Model/Action.rs";

const P229: &str = "Element/Maintain/Configuration/Source/Update/Planning/Plan/Model/Intent.rs";

const P230: &str =
	"Element/Maintain/Configuration/Source/Update/Planning/Plan/Model/Note.rs";

const P231: &str = "Element/Maintain/Configuration/Source/Update/Planning/Plan/Model/Refusal.rs";

const P232: &str =
	"Element/Maintain/Configuration/Source/Update/Planning/Plan/Run/Outcome.rs";

const P233: &str =
	"Element/Maintain/Configuration/Source/Update/Planning/Plan.rs";

const P234: &str =
	"Element/Maintain/Configuration/Source/Validate/Certificate.rs";

const P235: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs";

const P236: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/BBTree_Adoption.rs";

const P237: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs";

const P238: &str = "Element/Maintain/Configuration/Source/Validate/Check/Container_Ownership.rs";

const P239: &str = "Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs";

const P240: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Container_Scan.rs";

const P241: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Defines.rs";

const P242: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Guard.rs";

const P243: &str = "Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs";

const P244: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs";

const P245: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs";

const P246: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Hand_Defined.rs";

const P247: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs";

const P248: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs";

const P249: &str = "Element/Maintain/Configuration/Source/Validate/Check/Ontology_Classification.rs";

const P250: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs";

const P251: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs";

const P252: &str = "Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs";

const P253: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs";

const P254: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs";

const P255: &str = "Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs";

const P256: &str =
	"Element/Maintain/Configuration/Source/Validate/Derivation.rs";

const P257: &str =
	"Element/Maintain/Configuration/Source/Validate/Impact/Cross.rs";

const P258: &str =
	"Element/Maintain/Configuration/Source/Validate/Impact/Graph.rs";

const P259: &str =
	"Element/Maintain/Configuration/Source/Validate/Impact/Persist.rs";

const P260: &str = "Element/Maintain/Configuration/Source/Validate/Impact.rs";

const P261: &str =
	"Element/Maintain/Configuration/Source/Validate/Incremental.rs";

const P262: &str = "Element/Maintain/Configuration/Source/Validate/Proactor.rs";

const P263: &str = "Element/Maintain/Configuration/Source/Validate/Registry.rs";

const P264: &str = "Element/Maintain/Configuration/Source/Validate/Select.rs";

const P265: &str = "Element/Maintain/Configuration/Source/Validate.rs";

const P266: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Notarize.rs";

const P267: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Linux.rs";

const P268: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/MacOS.rs";

const P269: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs";

const P270: &str = "Element/Maintain/ConfigurationCore/Source/Binary/Sign.rs";

const P271: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Updater.rs";

const P272: &str = "Element/Maintain/ConfigurationCore/Source/Binary.rs";

const P273: &str = "Element/Maintain/ConfigurationCore/Source/CLI.rs";

const P274: &str =
	"Element/Maintain/ConfigurationCore/Source/Environment/Info.rs";

const P275: &str =
	"Element/Maintain/ConfigurationCore/Source/Environment/Inventory.rs";

const P276: &str = "Element/Maintain/ConfigurationCore/Source/Feature.rs";

const P277: &str = "Element/Maintain/ConfigurationCore/Source/Output/Format.rs";

const P278: &str = "Element/Maintain/ConfigurationCore/Source/Template.rs";

const P279: &str = "Element/Maintain/ContributionGraph/Source/Facts.rs";

const P280: &str = "Element/Maintain/ContributionGraph/Source/Model.rs";

const P281: &str = "Element/Maintain/DecisionPolicy/Source/Derive.rs";

const P282: &str = "Element/Maintain/DecisionPolicy/Source/Model.rs";

const P283: &str =
	"Element/Maintain/Derive/Source/Command/Extract/Extractor.rs";

const P284: &str =
	"Element/Maintain/Derive/Source/Command/Project/Contribution.rs";

const P285: &str =
	"Element/Maintain/Derive/Source/Command/Project/Extraction.rs";

const P286: &str =
	"Element/Maintain/Derive/Source/Command/Project/Registration.rs";

const P287: &str = "Element/Maintain/Derive/Source/Define/Project/Row.rs";

const P288: &str =
	"Element/Maintain/Derive/Source/Diff/Extract/Contract/Found.rs";

const P289: &str =
	"Element/Maintain/Derive/Source/Diff/Extract/Read/Extractor.rs";

const P290: &str = "Element/Maintain/Derive/Source/Diff/Project/Realization.rs";

const P291: &str = "Element/Maintain/Derive/Source/Diff/Project/Receipt.rs";

const P292: &str = "Element/Maintain/Derive/Source/IPC/Extract/Extractor.rs";

const P293: &str = "Element/Maintain/Derive/Source/IPC/Extract/Request.rs";

const P294: &str = "Element/Maintain/Derive/Source/IPC/Project/Cancellation.rs";

const P295: &str = "Element/Maintain/Derive/Source/IPC/Project/Operation.rs";

const P296: &str = "Element/Maintain/Derive/Source/IPC/Project/Outcome.rs";

const P297: &str = "Element/Maintain/Derive/Source/IPC/Project/Parameter.rs";

const P298: &str =
	"Element/Maintain/Derive/Source/Registration/Extract/Extractor.rs";

const P299: &str =
	"Element/Maintain/Derive/Source/Registration/Extract/Found.rs";

const P300: &str =
	"Element/Maintain/Derive/Source/Registration/Project/Receipt.rs";

const P301: &str =
	"Element/Maintain/Derive/Source/Registration/Project/Service.rs";

const P302: &str = "Element/Maintain/Derive/Source/Relay/Check/Report.rs";

const P303: &str = "Element/Maintain/Derive/Source/Relay/Check/Vocabulary.rs";

const P304: &str = "Element/Maintain/Derive/Source/Relay/Record/Claim.rs";

const P305: &str = "Element/Maintain/Derive/Source/Relay/Record/Entry.rs";

const P306: &str =
	"Element/Maintain/Derive/Source/Relay/Record/Table/Extractor.rs";

const P307: &str = "Element/Maintain/Derive/Source/Relay/Record/Table.rs";

const P308: &str = "Element/Maintain/Derive/Source/Relay/Source/MainContext.rs";

const P309: &str =
	"Element/Maintain/Derive/Source/Relay/Source/Routes/Literals.rs";

const P310: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Extract/Aliases.rs";

const P311: &str = "Element/Maintain/DeriveChannel/Source/Channel/Extract/Relay/RelayExtractor.rs";

const P312: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Extract/Table.rs";

const P313: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Alias.rs";

const P314: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Call.rs";

const P315: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Event.rs";

const P316: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Predicate.rs";

const P317: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Relay.rs";

const P318: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Route.rs";

const P319: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Swallow.rs";

const P320: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Tier.rs";

const P321: &str = "Element/Maintain/DeriveChannel/Source/Channel/Route.rs";

const P323: &str =
	"Element/Maintain/DeriveDiscard/Source/Discard/Extract/Collector.rs";

const P324: &str =
	"Element/Maintain/DeriveDiscard/Source/Discard/Project/Record.rs";

const P325: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Allow.rs";

const P326: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Classification.rs";

const P327: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs";

const P328: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family_Manifest.rs";

const P329: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Mapped.rs";

const P330: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Outputs.rs";

const P331: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Pending.rs";

const P332: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Family_Model.rs";

const P333: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Field_Model.rs";

const P334: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Item_Kind.rs";

const P335: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Item_Model.rs";

const P336: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Mountain_Item.rs";

const P337: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Project.rs";

const P338: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Ts_Shape.rs";

const P339: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Variant_Model.rs";

const P340: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Parse/Macro_Wire_Variants.rs";

const P341: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Family.rs";

const P342: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Field.rs";

const P343: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Item.rs";

const P344: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Type.rs";

const P345: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Variant.rs";

const P346: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Serde_Info.rs";

const P347: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Wire_Pair.rs";

const P348: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Contract/Found.rs";

const P349: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Contract/Request.rs";

const P350: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Contract/Site.rs";

const P351: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Binding.rs";

const P352: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Bindings.rs";

const P353: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Export.rs";

const P354: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Exports.rs";

const P355: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Import.rs";

const P356: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Imports.rs";

const P357: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Kind.rs";

const P358: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Probe.rs";

const P359: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Reexport.rs";

const P360: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Usage.rs";

const P361: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Projection/Attempt.rs";

const P362: &str = "Element/Maintain/DeriveEditor/Source/Editor/Extract/Projection/Extractor.rs";

const P363: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Projection/Pending.rs";

const P364: &str = "Element/Maintain/DeriveEditor/Source/Editor/Extract/Projection/PendingParameter.rs";

const P365: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Lower/Contract/Refusal.rs";

const P366: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Lower/Contract/Scope.rs";

const P367: &str = "Element/Maintain/DeriveEditor/Source/Editor/Parse/Visit.rs";

const P368: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Diagnostic.rs";

const P369: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Fingerprint.rs";

const P370: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/GeneratorIdentity.rs";

const P371: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Module.rs";

const P372: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Projection.rs";

const P373: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/SourceIdentity.rs";

const P374: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Span.rs";

const P375: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Arithmetic.rs";

const P376: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Comparison.rs";

const P377: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Expression.rs";

const P378: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Instruction.rs";

const P379: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Intrinsic.rs";

const P380: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Expression/Logic.rs";

const P381: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Field.rs";

const P382: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Operation.rs";

const P383: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Model/OperationKind.rs";

const P384: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Parameter.rs";

const P385: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/RecordField.rs";

const P386: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Service.rs";

const P387: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Type.rs";

const P388: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Variant.rs";

const P389: &str = "Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs";

const P390: &str = "Element/Maintain/DeriveFactKeys/Source/FactKeys/Domain.rs";

const P391: &str = "Element/Maintain/DeriveFactKeys/Source/FactKeys/LanguageFeatureChannels.rs";

const P392: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Extract/Record/Collector.rs";

const P393: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Extract/Record/Wires.rs";

const P394: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Project/Call.rs";

const P395: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Project/Handler.rs";

const P396: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/BindingGroup.rs";

const P397: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/BindingRow.rs";

const P398: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KeyGroup.rs";

const P399: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KindGroup.rs";

const P400: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KindRow.rs";

const P401: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/LegacyGroup.rs";

const P402: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Derived/Struct.rs";

const P403: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Binding.rs";

const P404: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Kind.rs";

const P405: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Struct.rs";

const P406: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Proxy.rs";

const P407: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Shape.rs";

const P408: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Struct.rs";

const P409: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Route/Fact.rs";

const P410: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Route/Struct.rs";

const P411: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Protocol/Struct.rs";

const P412: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Call.rs";

const P413: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Found.rs";

const P414: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Patterns.rs";

const P415: &str =
	"Element/Maintain/DeriveRuntime/Source/Runtime/Project/Entry.rs";

const P416: &str =
	"Element/Maintain/DeriveRuntime/Source/Runtime/Project/Resolution.rs";

const P417: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Emit/Collect/Collect_Consts.rs";

const P418: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Emit/Collect/Collect_Tuples.rs";

const P419: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Emit/Rust/RustCollector.rs";

const P420: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Emit/Suffix/Collect_Suffixes.rs";

const P421: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Helper/Helper.rs";

const P422: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Helper/Helpers.rs";

const P423: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Listen/TypeScriptCollector.rs";

const P424: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Listen/TypeScriptExtractor.rs";

const P425: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Channel.rs";

const P426: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Emit.rs";

const P427: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Listen.rs";

const P428: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/RequestCollector/Struct.rs";

const P429: &str =
	"Element/Maintain/DeriveTrack/Source/Track/Project/Domain.rs";

const P430: &str =
	"Element/Maintain/DeriveTrack/Source/Track/Project/Predicate.rs";

const P431: &str =
	"Element/Maintain/DeriveTrack/Source/Track/Project/Selection.rs";

const P432: &str = "Element/Maintain/DeriveTransport/Source/Transport/Extract/Record/Handler.rs";

const P433: &str = "Element/Maintain/DeriveTransport/Source/Transport/Extract/Record/Protocol.rs";

const P434: &str = "Element/Maintain/DeriveTransport/Source/Transport/Extract/Record/RouteRow.rs";

const P435: &str = "Element/Maintain/DeriveTransport/Source/Transport/Extract/Record/RPCRow.rs";

const P436: &str =
	"Element/Maintain/DeriveTransport/Source/Transport/Project/Classified.rs";

const P437: &str =
	"Element/Maintain/DeriveTransport/Source/Transport/Project/Model.rs";

const P438: &str =
	"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs";

const P439: &str = "Element/Maintain/Facts/Source/Check.rs";

const P440: &str = "Element/Maintain/Facts/Source/Ensure.rs";

const P441: &str = "Element/Maintain/Facts/Source/Prelude.rs";

const P442: &str = "Element/Maintain/Facts/Source/Proactor.rs";

const P443: &str = "Element/Maintain/Facts/Source/Read_Only.rs";

const P444: &str = "Element/Maintain/FeatureCore/Source/Model.rs";

const P445: &str = "Element/Maintain/FeatureCore/Source/Registry.rs";

const P446: &str = "Element/Maintain/FeatureMatrix/Source/Cargo.rs";

const P447: &str = "Element/Maintain/FeatureMatrix/Source/Facts.rs";

const P448: &str =
	"Element/Maintain/Fixture/Source/Environment/Cosmetic/Command_Collector.rs";

const P449: &str =
	"Element/Maintain/Fixture/Source/Environment/Poison/Table/Poison.rs";

const P450: &str = "Element/Maintain/Format/Source/Kind.rs";

const P451: &str = "Element/Maintain/Format/Source/Model/Report.rs";

const P452: &str = "Element/Maintain/Format/Source/Outcome.rs";

const P453: &str =
	"Element/Maintain/Format/Source/Rule/Blank/Rust/Support/Scan/Mid.rs";

const P454: &str = "Element/Maintain/Format/Source/Rule/Keys/Collector.rs";

const P455: &str =
	"Element/Maintain/Generator/Source/Codegen/Engine/Emit/Skip.rs";

const P456: &str =
	"Element/Maintain/Generator/Source/Codegen/Engine/Emit/Struct.rs";

const P457: &str = "Element/Maintain/Generator/Source/Codegen/Output/Eliminated/Stage/Contract.rs";

const P458: &str = "Element/Maintain/Generator/Source/Facts/Check.rs";

const P459: &str = "Element/Maintain/Generator/Source/Facts/Ensure.rs";

const P460: &str = "Element/Maintain/Generator/Source/Facts/Read_Only.rs";

const P461: &str = "Element/Maintain/Generator/Source/Facts.rs";

const P462: &str = "Element/Maintain/Generator/Source/Provenance/Digest.rs";

const P463: &str = "Element/Maintain/Generator/Source/Provenance/Merkle.rs";

const P464: &str =
	"Element/Maintain/Generator/Source/Provenance/Model/Digest_Row.rs";

const P465: &str =
	"Element/Maintain/Generator/Source/Provenance/Model/Entry.rs";

const P466: &str =
	"Element/Maintain/Generator/Source/Provenance/Model/Manifest.rs";

const P467: &str = "Element/Maintain/Generator/Source/Runtime/Error.rs";

const P468: &str = "Element/Maintain/Generator/Source/TypeCheck.rs";

const P469: &str = "Element/Maintain/Generator/Source/Validate.rs";

const P470: &str = "Element/Maintain/GeneratorRegistry/Source/Library.rs";

const P471: &str = "Element/Maintain/Grammar/Source/Closed/ClosedDecl.rs";

const P472: &str = "Element/Maintain/Grammar/Source/Closed/Expand.rs";

const P473: &str = "Element/Maintain/Grammar/Source/Closed/FormClass.rs";

const P474: &str = "Element/Maintain/Grammar/Source/Template/TemplateDecl.rs";

const P475: &str =
	"Element/Maintain/Grammar/Source/Tree/Contract/ModuleTreeDecl.rs";

const P476: &str =
	"Element/Maintain/Grammar/Source/Tree/Contract/TreeDirectory.rs";

const P477: &str = "Element/Maintain/Icon/Source/Set.rs";

const P478: &str = "Element/Maintain/Icon/Source/SVG.rs";

const P479: &str = "Element/Maintain/Icon/Source/Variant.rs";

const P480: &str = "Element/Maintain/Icon/Source/Workbench.rs";

const P481: &str =
	"Element/Maintain/Implementation/Source/Implementation/Declared.rs";

const P482: &str =
	"Element/Maintain/Implementation/Source/Implementation/Read/JSON.rs";

const P483: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/Ledger.rs";

const P484: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/ModuleTree.rs";

const P485: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/Source.rs";

const P486: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Candidate.rs";

const P487: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Completed.rs";

const P488: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Counts.rs";

const P489: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Flight.rs";

const P490: &str =
	"Element/Maintain/Implementation/Source/Implementation/Record/State/Row.rs";

const P491: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/StateRow.rs";

const P492: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Transition.rs";

const P493: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Verification.rs";

const P494: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Table/RestProxyRow.rs";

const P495: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Table/RestSurfaceRow.rs";

const P496: &str = "Element/Maintain/Intake/Configuration/Source/CLI/Root.rs";

const P497: &str = "Element/Maintain/Intake/Configuration/Source/CLI/Verb.rs";

const P498: &str =
	"Element/Maintain/Intake/Configuration/Source/Contract/Result.rs";

const P499: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Client.rs";

const P500: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/ConsumerProjection.rs";

const P501: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Context.rs";

const P502: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Observation.rs";

const P503: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Offer.rs";

const P504: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Reply.rs";

const P505: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Request.rs";

const P506: &str = "Element/Maintain/Knowledge/Source/Database.rs";

const P507: &str = "Element/Maintain/Knowledge/Source/Reader.rs";

const P508: &str = "Element/Maintain/Knowledge/Source/ReadOnly.rs";

const P509: &str = "Element/Maintain/Knowledge/Source/Record/Artefact.rs";

const P510: &str = "Element/Maintain/Knowledge/Source/Record/Clock.rs";

const P511: &str = "Element/Maintain/Knowledge/Source/Record/Metadata.rs";

const P512: &str = "Element/Maintain/Knowledge/Source/Record/Receipt.rs";

const P513: &str = "Element/Maintain/Knowledge/Source/Record/Reconciliation.rs";

const P514: &str = "Element/Maintain/Knowledge/Source/Scope.rs";

const P515: &str = "Element/Maintain/KnowledgeCore/Source/Dispatch/Outcome.rs";

const P516: &str = "Element/Maintain/KnowledgeCore/Source/Duplicate/Group.rs";

const P517: &str = "Element/Maintain/KnowledgeCore/Source/Reconcile/Verdict.rs";

const P518: &str = "Element/Maintain/KnowledgeCore/Source/Round/Outcome.rs";

const P519: &str = "Element/Maintain/LanguageAssociations/Source/Facts.rs";

const P520: &str = "Element/Maintain/LanguageAssociations/Source/Model.rs";

const P521: &str = "Element/Maintain/MaintainDeclaration/Source/Uses.rs";

const P522: &str = "Element/Maintain/Manifest/Source/Cargo/Entry.rs";

const P523: &str = "Element/Maintain/Manifest/Source/Cargo/File.rs";

const P524: &str = "Element/Maintain/Manifest/Source/Kind.rs";

const P525: &str = "Element/Maintain/Manifest/Source/Library.rs";

const P526: &str = "Element/Maintain/Manifest/Source/NPM/Entry.rs";

const P527: &str = "Element/Maintain/Manifest/Source/NPM/File.rs";

const P528: &str = "Element/Maintain/Manual/Source/Model.rs";

const P529: &str = "Element/Maintain/Manual/Source/Pages.rs";

const P530: &str = "Element/Maintain/Oracle/Source/Module/Node.rs";

const P531: &str = "Element/Maintain/Oracle/Source/Module/Sheet.rs";

const P532: &str = "Element/Maintain/Oracle/Source/Origin/Git.rs";

const P533: &str = "Element/Maintain/Oracle/Source/Origin/Source.rs";

const P534: &str = "Element/Maintain/Oracle/Source/Origin/Working.rs";

const P535: &str = "Element/Maintain/Oracle/Source/Record/Coverage.rs";

const P536: &str = "Element/Maintain/Oracle/Source/Record/Declaration.rs";

const P537: &str = "Element/Maintain/Oracle/Source/Record/Evidence.rs";

const P538: &str = "Element/Maintain/Oracle/Source/Record/Kind.rs";

const P539: &str = "Element/Maintain/Oracle/Source/Record/Member.rs";

const P540: &str = "Element/Maintain/Oracle/Source/Record/MemberKind.rs";

const P541: &str = "Element/Maintain/Oracle/Source/Record/Parameter.rs";

const P542: &str = "Element/Maintain/Oracle/Source/Record/Report.rs";

const P543: &str = "Element/Maintain/Oracle/Source/Scan/Corpus.rs";

const P544: &str = "Element/Maintain/Oracle/Source/Scan/Import.rs";

const P545: &str = "Element/Maintain/Oracle/Source/Scan/Proxy.rs";

const P546: &str = "Element/Maintain/Oracle/Source/Scan/Skip.rs";

const P547: &str = "Element/Maintain/PerformanceCore/Source/Model.rs";

const P548: &str =
	"Element/Maintain/PerformanceDocumentation/Source/Library.rs";

const P549: &str = "Element/Maintain/Plan/Source/Fault.rs";

const P550: &str = "Element/Maintain/Plan/Source/Input.rs";

const P551: &str = "Element/Maintain/Plan/Source/Selection.rs";

const P552: &str = "Element/Maintain/Plan/Source/Type.rs";

const P553: &str = "Element/Maintain/Query/Source/Demand/Contract/Demand.rs";

const P554: &str = "Element/Maintain/Query/Source/Demand/Contract/Reply.rs";

const P555: &str = "Element/Maintain/Query/Source/Demand/Contract/Request.rs";

const P556: &str = "Element/Maintain/Query/Source/Demand/Contract/Result.rs";

const P557: &str = "Element/Maintain/Query/Source/Demand/Evaluation/Lowered.rs";

const P558: &str =
	"Element/Maintain/Query/Source/Demand/Evaluation/SourceInput.rs";

const P559: &str = "Element/Maintain/Query/Source/Demand/Session.rs";

const P560: &str =
	"Element/Maintain/Query/Source/Exchange/Artifact/ConsumerRequire.rs";

const P561: &str =
	"Element/Maintain/Query/Source/Exchange/Record/Reconciled.rs";

const P562: &str = "Element/Maintain/Query/Source/Input.rs";

const P563: &str = "Element/Maintain/Receipt/Source/Fault.rs";

const P564: &str = "Element/Maintain/Receipt/Source/Observed.rs";

const P565: &str = "Element/Maintain/Receipt/Source/Type.rs";

const P566: &str = "Element/Maintain/Reconcile/Source/Delta.rs";

const P567: &str = "Element/Maintain/Reconcile/Source/Fault.rs";

const P568: &str = "Element/Maintain/Release/Source/Library.rs";

const P569: &str = "Element/Maintain/Release/Source/Member.rs";

const P570: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Document.rs";

const P571: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Outcome.rs";

const P572: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Section.rs";

const P573: &str =
	"Element/Maintain/Repository/Source/Gitlink/Declare/Submodule.rs";

const P574: &str =
	"Element/Maintain/Repository/Source/Gitlink/Sync/Init/Counts.rs";

const P575: &str = "Element/Maintain/Repository/Source/Library.rs";

const P576: &str = "Element/Maintain/Repository/Source/Read/Command/Verb.rs";

const P577: &str = "Element/Maintain/Repository/Source/Read/State/Change.rs";

const P578: &str = "Element/Maintain/Repository/Source/Read/State/Report.rs";

const P579: &str =
	"Element/Maintain/Repository/Source/Upkeep/Mirror/Rebase/Model/Distance.rs";

const P580: &str =
	"Element/Maintain/Repository/Source/Upkeep/Settings/Setting/Model/Call.rs";

const P581: &str = "Element/Maintain/Resolve/Source/Candidate.rs";

const P582: &str = "Element/Maintain/Resolve/Source/Fact.rs";

const P583: &str = "Element/Maintain/Resolve/Source/Fault.rs";

const P584: &str = "Element/Maintain/Resolve/Source/Resolution.rs";

const P585: &str = "Element/Maintain/Resolve/Source/Service.rs";

const P586: &str = "Element/Maintain/RunArgument/Source/Library.rs";

const P587: &str = "Element/Maintain/RunConfig/Source/Library.rs";

const P588: &str = "Element/Maintain/RunError/Source/Library.rs";

const P589: &str = "Element/Maintain/RunProfileModel/Source/Config.rs";

const P590: &str = "Element/Maintain/RunProfileModel/Source/Entry.rs";

const P591: &str = "Element/Maintain/Runtime/Source/Runtime/Command/Output.rs";

const P592: &str =
	"Element/Maintain/Runtime/Source/Runtime/Command/Supervise/Decision.rs";

const P593: &str =
	"Element/Maintain/Runtime/Source/Runtime/Command/Supervise/Policy.rs";

const P594: &str =
	"Element/Maintain/Runtime/Source/Runtime/Command/Supervise.rs";

const P595: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Entry.rs";

const P596: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Found.rs";

const P597: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Shared.rs";

const P598: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Working.rs";

const P599: &str = "Element/Maintain/RunWatcher/Source/Handle.rs";

const P600: &str = "Element/Maintain/RunWatcher/Source/Library.rs";

const P601: &str = "Element/Maintain/RunWatcher/Source/Snapshot.rs";

const P602: &str = "Element/Maintain/RunWatcher/Source/Stamp.rs";

const P603: &str = "Element/Maintain/Scenario/Source/Adapter/CDP.rs";

const P604: &str = "Element/Maintain/Scenario/Source/Adapter/HTTP.rs";

const P605: &str = "Element/Maintain/Scenario/Source/Adapter/Packaged.rs";

const P606: &str = "Element/Maintain/Scenario/Source/Adapter/Process.rs";

const P607: &str = "Element/Maintain/Scenario/Source/Adapter/REPL.rs";

const P608: &str = "Element/Maintain/Scenario/Source/Assertion.rs";

const P609: &str = "Element/Maintain/Scenario/Source/Cache.rs";

const P610: &str = "Element/Maintain/Scenario/Source/Conformance.rs";

const P611: &str = "Element/Maintain/Scenario/Source/Fixture/Extension.rs";

const P612: &str = "Element/Maintain/Scenario/Source/Fixture/Git.rs";

const P613: &str = "Element/Maintain/Scenario/Source/Fixture.rs";

const P614: &str = "Element/Maintain/Scenario/Source/Log/Analyze.rs";

const P615: &str = "Element/Maintain/Scenario/Source/Log/Header.rs";

const P616: &str = "Element/Maintain/Scenario/Source/Log/Locate.rs";

const P617: &str = "Element/Maintain/Scenario/Source/Log/Segment.rs";

const P618: &str = "Element/Maintain/Scenario/Source/Log/Slice.rs";

const P619: &str = "Element/Maintain/Scenario/Source/Log.rs";

const P620: &str = "Element/Maintain/Scenario/Source/Model.rs";

const P621: &str =
	"Element/Maintain/Scenario/Source/ProductionParity/Binding.rs";

const P622: &str =
	"Element/Maintain/Scenario/Source/ProductionParity/Environment.rs";

const P623: &str = "Element/Maintain/Scenario/Source/ProductionParity.rs";

const P624: &str = "Element/Maintain/Scenario/Source/Report/Markdown.rs";

const P625: &str = "Element/Maintain/Scenario/Source/Report.rs";

const P626: &str = "Element/Maintain/Scenario/Source/Runner.rs";

const P627: &str = "Element/Maintain/Serve/Source/MapPath.rs";

const P628: &str = "Element/Maintain/Serve/Source/ParseArgument.rs";

const P629: &str = "Element/Maintain/Serve/Source/Request.rs";

const P630: &str = "Element/Maintain/ServiceGraph/Source/Analysis.rs";

const P631: &str = "Element/Maintain/ServiceGraph/Source/Bag.rs";

const P632: &str =
	"Element/Maintain/ServiceGraph/Source/BuildTauriStateGraph.rs";

const P633: &str = "Element/Maintain/ServiceGraph/Source/Derive.rs";

const P634: &str =
	"Element/Maintain/ServiceGraph/Source/DisabledImpactEntry.rs";

const P635: &str = "Element/Maintain/ServiceGraph/Source/Graph.rs";

const P636: &str = "Element/Maintain/ServiceGraph/Source/Model.rs";

const P637: &str = "Element/Maintain/ServiceGraph/Source/Options.rs";

const P638: &str =
	"Element/Maintain/ServiceGraph/Source/ParseAccessorBagKeys.rs";

const P639: &str =
	"Element/Maintain/ServiceGraph/Source/ParseAccessorResolves.rs";

const P640: &str = "Element/Maintain/ServiceGraph/Source/ParseFile.rs";

const P641: &str = "Element/Maintain/ServiceGraph/Source/ParseManageCalls.rs";

const P642: &str = "Element/Maintain/ServiceGraph/Source/ParseRustAliases.rs";

const P643: &str = "Element/Maintain/ServiceGraph/Source/ParseRustTypeNames.rs";

const P644: &str =
	"Element/Maintain/ServiceGraph/Source/ParseStateConsumers.rs";

const P645: &str = "Element/Maintain/ServiceGraph/Source/Profile.rs";

const P646: &str = "Element/Maintain/ServiceGraph/Source/ProfileResult.rs";

const P647: &str = "Element/Maintain/ServiceGraph/Source/ReadBagReaders.rs";

const P648: &str = "Element/Maintain/ServiceGraph/Source/Resolver.rs";

const P649: &str = "Element/Maintain/ServiceGraph/Source/Result.rs";

const P650: &str = "Element/Maintain/ServiceGraph/Source/RustSource.rs";

const P651: &str = "Element/Maintain/ServiceGraph/Source/Summary.rs";

const P652: &str = "Element/Maintain/ServiceGraph/Source/Tauri.rs";

const P653: &str = "Element/Maintain/StateAuthority/Source/Library.rs";

const P654: &str = "Element/Maintain/TelemetryStack/Source/Verb.rs";

const P655: &str = "Element/Maintain/TemplateCore/Source/Model.rs";

const P656: &str =
	"Element/Maintain/TemplateCore/Source/TsconfigCheck/Model.rs";

const P657: &str = "Element/Maintain/Test/CertificateSchema.rs";

const P658: &str = "Element/Maintain/Test/DispatchRoutes/Support/Collector.rs";

const P659: &str = "Element/Maintain/Test/DispatchRoutes/Support/Extracted.rs";

const P660: &str = "Element/Maintain/Test/Export/Support/Environment.rs";

const P661: &str = "Element/Maintain/Test/GenerationEffect/Support/Echo.rs";

const P662: &str = "Element/Maintain/Test/GenerationEffect/Support/Scratch.rs";

const P663: &str = "Element/Maintain/Test/Identity/Contract/Support/Case.rs";

const P664: &str =
	"Element/Maintain/Test/Identity/Contract/Support/Contract.rs";

const P665: &str = "Element/Maintain/Test/Identity/Contract/Support/Key.rs";

const P666: &str =
	"Element/Maintain/Test/Identity/Contract/Support/Recorded.rs";

const P667: &str = "Element/Maintain/Test/Identity/Contract/Support/Text.rs";

const P668: &str = "Element/Maintain/Test/Identity/Contract/Support/Vector.rs";

const P669: &str = "Element/Maintain/Test/Identity/Derivation/Support/Case.rs";

const P670: &str =
	"Element/Maintain/Test/Identity/Derivation/Support/Vector.rs";

const P671: &str = "Element/Maintain/Test/Static/Support/Fixture.rs";

const P672: &str = "Element/Maintain/Test/TypeScript/Support/Echo.rs";

const P673: &str =
	"Element/Maintain/Test/TypeScriptValidation/Support/Checked.rs";

const P674: &str = "Element/Maintain/Test/Validate.rs";

const P675: &str =
	"Element/Maintain/ToolsCore/Source/CoverageMatrix/GapRegister.rs";

const P676: &str = "Element/Maintain/ToolsCore/Source/CoverageMatrix.rs";

const P677: &str = "Element/Maintain/ToolsCore/Source/NLS/Projection.rs";

const P678: &str = "Element/Maintain/ToolsCore/Source/PruneIncremental.rs";

const P679: &str = "Element/Maintain/ToolsCore/Source/TauriConfig.rs";

const P680: &str = "Element/Maintain/Transfer/Source/File.rs";

const P681: &str = "Element/Maintain/Transfer/Source/Library.rs";

const P682: &str = "Element/Maintain/ValidateModel/Source/Options.rs";

const P683: &str = "Element/Maintain/ValidateModel/Source/Parse.rs";

const P684: &str = "Element/Maintain/ValidateModel/Source/Report.rs";

const P685: &str = "Element/Maintain/ValidateModel/Source/Repository.rs";

const P686: &str = "Element/Maintain/VerificationMatrix/Source/Model.rs";

const P687: &str = "Element/Maintain/Verify/Source/Fault.rs";

const P688: &str = "Element/Maintain/Verify/Source/Replay/Divergence.rs";

const P689: &str = "Element/Maintain/Verify/Source/Replay/Report.rs";

const P690: &str = "Element/Maintain/WorkspaceTopology/Source/Domain.rs";

const P691: &str = "Element/Maintain/WorkspaceTopology/Source/Model.rs";

const P692: &str = "Element/Maintain/WorkspaceTopology/Source/Owner.rs";

const P693: &str = "Element/Maintain/Dependency/Source/Crate_Pin.rs";

const P694: &str = "Element/Maintain/Dependency/Source/Drift.rs";

const P695: &str = "Element/Maintain/Dependency/Source/Extension.rs";

const P696: &str = "Element/Maintain/Dependency/Source/Gitlink.rs";

const P697: &str = "Element/Maintain/Dependency/Source/Manifest.rs";

const P698: &str = "Element/Maintain/Dependency/Source/Package_Manager.rs";

const P699: &str = "Element/Maintain/Dependency/Source/Project.rs";

const P700: &str = "Element/Maintain/Dependency/Source/Provenance.rs";

const P701: &str = "Element/Maintain/Dependency/Source/Toolchain.rs";

const P702: &str = "Element/Maintain/Dependency/Source/Upstream.rs";

const P703: &str = "Element/Maintain/DocumentationCore/Source/Scope.rs";

const P704: &str = "Element/Maintain/DocumentationCore/Source/Verb.rs";

const P705: &str = "Element/Maintain/BuildTarget/Source/Supported.rs";

const P706: &str = "Element/Maintain/AssetTables/Source/Model.rs";

const P707: &str =
	"Element/Maintain/Boundary/Source/Elements/ElementSummary.rs";

const P708: &str = "Element/Maintain/Boundary/Source/Report/Summary.rs";

const P709: &str =
	"Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Target.rs";

const P710: &str = "Element/Maintain/CodegenTransport/Source/Output/Transport/Rust/RenderRust.rs";

const P711: &str =
	"Element/Maintain/Configuration/Source/Derivation/SelfSolution.rs";

const P712: &str =
	"Element/Maintain/Configuration/Source/Functionality/Claims.rs";

const P713: &str = "Element/Maintain/Configuration/Source/Gate/Outcome.rs";

const P714: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Artifact.rs";

const P715: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Finding.rs";

const P716: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Owner.rs";

const P717: &str =
	"Element/Maintain/Configuration/Source/Registry/Ledger/Row.rs";

const P718: &str = "Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor/Model.rs";

const P719: &str = "Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs";

const P720: &str = "Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs";

const P721: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs";

const P722: &str = "Element/Maintain/ContributionGraph/Source/Model.rs";

const P723: &str = "Element/Maintain/DecisionPolicy/Source/Model.rs";

const P724: &str = "Element/Maintain/Derive/Source/Relay/Source/MainContext.rs";

const P725: &str =
	"Element/Maintain/Derive/Source/Relay/Source/Routes/Literals.rs";

const P726: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Emit/Target.rs";

const P727: &str =
	"Element/Maintain/DeriveTransport/Source/Transport/Project/Classified.rs";

const P728: &str = "Element/Maintain/FeatureMatrix/Source/Cargo.rs";

const P729: &str = "Element/Maintain/FeatureMatrix/Source/Facts.rs";

const P730: &str = "Element/Maintain/Format/Source/Exclusion/Model.rs";

const P731: &str = "Element/Maintain/Format/Source/Target.rs";

const P732: &str = "Element/Maintain/Generator/Source/Projection.rs";

const P733: &str = "Element/Maintain/GeneratorRegistry/Source/Library.rs";

const P734: &str = "Element/Maintain/LanguageAssociations/Source/Model.rs";

const P735: &str = "Element/Maintain/Plan/Source/Selection.rs";

const P736: &str = "Element/Maintain/Plan/Source/Type.rs";

const P737: &str =
	"Element/Maintain/Query/Source/Demand/Evaluation/Dependency.rs";

const P738: &str = "Element/Maintain/Receipt/Source/Observed.rs";

const P739: &str = "Element/Maintain/Receipt/Source/Type.rs";

const P740: &str = "Element/Maintain/Reconcile/Source/Delta.rs";

const P741: &str = "Element/Maintain/Resolve/Source/Candidate.rs";

const P742: &str = "Element/Maintain/Resolve/Source/Fact.rs";

const P743: &str = "Element/Maintain/Resolve/Source/Resolution.rs";

const P744: &str = "Element/Maintain/StateAuthority/Source/Library.rs";

const P745: &str = "Element/Maintain/ToolsCore/Source/PruneIncremental.rs";

const P746: &str = "Element/Maintain/ToolsCore/Source/TauriConfig.rs";

const P747: &str = "Element/Maintain/ValidateModel/Source/Report.rs";

const P748: &str = "Element/Maintain/VerificationMatrix/Source/Model.rs";

const P749: &str = "Element/Maintain/Verify/Source/Replay/Report.rs";

const P750: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Rename_Migration.rs";

const P751: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Allow.rs";

const P752: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Classification.rs";

const P753: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs";

const P754: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family_Manifest.rs";

const P755: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Mapped.rs";

const P756: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Outputs.rs";

const P757: &str = "Element/Maintain/DeriveDTO/Source/DTO/Manifest/Pending.rs";

const P758: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Family_Model.rs";

const P759: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Field_Model.rs";

const P760: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Item_Model.rs";

const P761: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Mountain_Item.rs";

const P762: &str = "Element/Maintain/DeriveDTO/Source/DTO/Model/Project.rs";

const P763: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Model/Variant_Model.rs";

const P764: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Family.rs";

const P765: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Field.rs";

const P766: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Item.rs";

const P767: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Raw_Variant.rs";

const P768: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Serde_Info.rs";

const P769: &str = "Element/Maintain/DeriveDTO/Source/DTO/Raw/Wire_Pair.rs";

const P770: &str = "Element/Maintain/CodegenDTO/Source/Derivation/DTO.rs";

const P771: &str =
	"Element/Maintain/CodegenDTO/Source/Generator/DTO/Alias/Node.rs";

const P772: &str = "Element/Maintain/Configuration/Source/Rename.rs";

const P773: &str = "Element/Maintain/Configuration/Source/Validate/Check/Generated_Projection_Freshness.rs";

const P774: &str =
	"Element/Maintain/Derive/Source/Command/Project/Contribution.rs";

const P775: &str =
	"Element/Maintain/Derive/Source/Command/Project/Extraction.rs";

const P776: &str =
	"Element/Maintain/Derive/Source/Command/Project/Registration.rs";

const P777: &str = "Element/Maintain/Derive/Source/Define/Project/Row.rs";

const P778: &str =
	"Element/Maintain/Derive/Source/Diff/Extract/Contract/Found.rs";

const P779: &str = "Element/Maintain/Derive/Source/Diff/Project/Realization.rs";

const P780: &str = "Element/Maintain/Derive/Source/Diff/Project/Receipt.rs";

const P781: &str = "Element/Maintain/Derive/Source/IPC/Project/Cancellation.rs";

const P782: &str = "Element/Maintain/Derive/Source/IPC/Project/Operation.rs";

const P783: &str = "Element/Maintain/Derive/Source/IPC/Project/Outcome.rs";

const P784: &str = "Element/Maintain/Derive/Source/IPC/Project/Parameter.rs";

const P785: &str =
	"Element/Maintain/Derive/Source/Registration/Extract/Found.rs";

const P786: &str =
	"Element/Maintain/Derive/Source/Registration/Project/Receipt.rs";

const P787: &str =
	"Element/Maintain/Derive/Source/Registration/Project/Service.rs";

const P788: &str = "Element/Maintain/Derive/Source/Relay/Check/Report.rs";

const P789: &str = "Element/Maintain/Derive/Source/Relay/Check/Vocabulary.rs";

const P790: &str = "Element/Maintain/Derive/Source/Relay/Record/Claim.rs";

const P791: &str = "Element/Maintain/Derive/Source/Relay/Record/Entry.rs";

const P792: &str = "Element/Maintain/Derive/Source/Relay/Record/Table.rs";

const P793: &str = "Element/Maintain/Derive/Source/Relay/Source/MainContext.rs";

const P794: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Extract/Table.rs";

const P795: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Alias.rs";

const P796: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Call.rs";

const P797: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Event.rs";

const P798: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Predicate.rs";

const P799: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Relay.rs";

const P800: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Route.rs";

const P801: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Swallow.rs";

const P802: &str =
	"Element/Maintain/DeriveChannel/Source/Channel/Project/Tier.rs";

const P803: &str = "Element/Maintain/DeriveChannel/Source/Channel/Route.rs";

const P804: &str =
	"Element/Maintain/DeriveDiscard/Source/Discard/Extract/Collector.rs";

const P805: &str =
	"Element/Maintain/DeriveDiscard/Source/Discard/Project/Record.rs";

const P806: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Contract/Found.rs";

const P807: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Binding.rs";

const P808: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Export.rs";

const P809: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Import.rs";

const P810: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Extract/Import/Reexport.rs";

const P811: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Lower/Contract/Refusal.rs";

const P812: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Lower/Contract/Scope.rs";

const P813: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Diagnostic.rs";

const P814: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Fingerprint.rs";

const P815: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/GeneratorIdentity.rs";

const P816: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Module.rs";

const P817: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Projection.rs";

const P818: &str = "Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/SourceIdentity.rs";

const P819: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Contract/Span.rs";

const P820: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Field.rs";

const P821: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Operation.rs";

const P822: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Parameter.rs";

const P823: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/RecordField.rs";

const P824: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Service.rs";

const P825: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Type.rs";

const P826: &str =
	"Element/Maintain/DeriveEditor/Source/Editor/Project/Model/Variant.rs";

const P827: &str = "Element/Maintain/DeriveFactKeys/Source/FactKeys/Compute.rs";

const P828: &str = "Element/Maintain/DeriveFactKeys/Source/FactKeys/Domain.rs";

const P829: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Extract/Record/Wires.rs";

const P830: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Project/Call.rs";

const P831: &str =
	"Element/Maintain/DeriveHandler/Source/Handler/Project/Handler.rs";

const P832: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/BindingGroup.rs";

const P833: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/BindingRow.rs";

const P834: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KeyGroup.rs";

const P835: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KindGroup.rs";

const P836: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/KindRow.rs";

const P837: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Extract/Row/LegacyGroup.rs";

const P838: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Derived/Struct.rs";

const P839: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Binding.rs";

const P840: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Kind.rs";

const P841: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Policy/Struct.rs";

const P842: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Proxy.rs";

const P843: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Shape.rs";

const P844: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Protocol/Struct.rs";

const P845: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Route/Fact.rs";

const P846: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Project/Route/Struct.rs";

const P847: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Protocol/Struct.rs";

const P848: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Call.rs";

const P849: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Found.rs";

const P850: &str =
	"Element/Maintain/DeriveReverse/Source/Reverse/Sender/Patterns.rs";

const P851: &str =
	"Element/Maintain/DeriveRuntime/Source/Runtime/Project/Entry.rs";

const P852: &str =
	"Element/Maintain/DeriveRuntime/Source/Runtime/Project/Resolution.rs";

const P853: &str = "Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Extract/Helper/Helper.rs";

const P854: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Channel.rs";

const P855: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Emit.rs";

const P856: &str =
	"Element/Maintain/DeriveSkyChannel/Source/SkyChannel/Project/Listen.rs";

const P857: &str =
	"Element/Maintain/DeriveTrack/Source/Track/Project/Domain.rs";

const P858: &str =
	"Element/Maintain/DeriveTrack/Source/Track/Project/Selection.rs";

const P859: &str =
	"Element/Maintain/CodegenContract/Source/Contract/Families/Fold.rs";

const P860: &str = "Element/Maintain/CodegenContract/Source/Contract/Model.rs";

const P861: &str = "Element/Maintain/CodegenIdentity/Source/Identity/Typed.rs";

const P862: &str =
	"Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Facts.rs";

const P863: &str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Derive.rs";

const P864: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocolInference.rs";

const P865: &str = "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs";

const P866: &str = "Element/Maintain/CodegenProduct/Source/Product/Struct.rs";

const P867: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Row.rs";

const P868: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Rows.rs";

const P869: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/BagKey.rs";

const P870: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Derived.rs";

const P871: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/FactRef.rs";

const P872: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs";

const P873: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Member.rs";

const P874: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Row.rs";

const P875: &str =
	"Element/Maintain/CodegenServices/Source/Services/Registry/Row.rs";

const P876: &str = "Element/Maintain/Configuration/Source/Gate/Checks.rs";

const P877: &str =
	"Element/Maintain/Configuration/Source/Template/Docs/Verify.rs";

const P878: &str =
	"Element/Maintain/Configuration/Source/Template/Profiles/Source.rs";

const P879: &str = "Element/Maintain/Configuration/Source/Test/Impact.rs";

const P880: &str = "Element/Maintain/Configuration/Source/Tools/Derive.rs";

const P881: &str =
	"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs";

const P882: &str = "Element/Maintain/ToolsCore/Source/NLS/Projection.rs";

const P883: &str = "Element/Maintain/CodegenContract/Source/Contract/Render.rs";

const P884: &str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs";

const P885: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs";

const P886: &str = "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocolInference.rs";

const P887: &str = "Element/Maintain/CodegenProtocol/Source/Protocol/Policy.rs";

const P888: &str =
	"Element/Maintain/CodegenServices/Source/Services/Registry/RenderRust.rs";

const P889: &str =
	"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capability.rs";

const P890: &str = "Element/Maintain/Configuration/Source/Registry/Ledger.rs";

const P891: &str = "Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor/Model.rs";

const P892: &str =
	"Element/Maintain/Configuration/Source/Template/Profiles/Resolve.rs";

const P893: &str =
	"Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs";

const P894: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Notarize.rs";

const P895: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Linux.rs";

const P896: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/MacOS.rs";

const P897: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs";

const P898: &str = "Element/Maintain/ConfigurationCore/Source/Binary/Sign.rs";

const P899: &str =
	"Element/Maintain/ConfigurationCore/Source/Binary/Updater.rs";

const P900: &str = "Element/Maintain/ConfigurationCore/Source/Binary.rs";

const P901: &str = "Element/Maintain/ConfigurationCore/Source/CLI.rs";

const P902: &str =
	"Element/Maintain/ConfigurationCore/Source/Environment/Info.rs";

const P903: &str =
	"Element/Maintain/ConfigurationCore/Source/Environment/Inventory.rs";

const P904: &str = "Element/Maintain/ConfigurationCore/Source/Feature.rs";

const P905: &str = "Element/Maintain/ConfigurationCore/Source/Template.rs";

const P906: &str = "Element/Maintain/DocumentationCore/Source/Scope.rs";

const P907: &str = "Element/Maintain/Facts/Source/Proactor.rs";

const P908: &str = "Element/Maintain/FeatureCore/Source/Model.rs";

const P909: &str = "Element/Maintain/FeatureCore/Source/Registry.rs";

const P910: &str = "Element/Maintain/Format/Source/Exclusion/Model.rs";

const P911: &str = "Element/Maintain/Format/Source/Model/Report.rs";

const P912: &str = "Element/Maintain/Format/Source/Outcome.rs";

const P913: &str =
	"Element/Maintain/Format/Source/Rule/Blank/Rust/Support/Scan/Mid.rs";

const P914: &str = "Element/Maintain/Format/Source/Target.rs";

const P915: &str = "Element/Maintain/Icon/Source/Set.rs";

const P916: &str = "Element/Maintain/Icon/Source/SVG.rs";

const P917: &str =
	"Element/Maintain/Implementation/Source/Implementation/Declared.rs";

const P918: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/Ledger.rs";

const P919: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/ModuleTree.rs";

const P920: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Document/Source.rs";

const P921: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Candidate.rs";

const P922: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Completed.rs";

const P923: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Counts.rs";

const P924: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Flight.rs";

const P925: &str =
	"Element/Maintain/Implementation/Source/Implementation/Record/State/Row.rs";

const P926: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/StateRow.rs";

const P927: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Transition.rs";

const P928: &str = "Element/Maintain/Implementation/Source/Implementation/Record/State/Verification.rs";

const P929: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Table/RestProxyRow.rs";

const P930: &str = "Element/Maintain/Implementation/Source/Implementation/Record/Table/RestSurfaceRow.rs";

const P931: &str = "Element/Maintain/Intake/Configuration/Source/CLI/Root.rs";

const P932: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Client.rs";

const P933: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/ConsumerProjection.rs";

const P934: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Context.rs";

const P935: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Observation.rs";

const P936: &str =
	"Element/Maintain/Intake/Configuration/Source/Record/Offer.rs";

const P937: &str = "Element/Maintain/Knowledge/Source/Database.rs";

const P938: &str = "Element/Maintain/Knowledge/Source/Reader.rs";

const P939: &str = "Element/Maintain/Knowledge/Source/ReadOnly.rs";

const P940: &str = "Element/Maintain/Knowledge/Source/Record/Artefact.rs";

const P941: &str = "Element/Maintain/Knowledge/Source/Record/Clock.rs";

const P942: &str = "Element/Maintain/Knowledge/Source/Record/Metadata.rs";

const P943: &str = "Element/Maintain/Knowledge/Source/Record/Receipt.rs";

const P944: &str = "Element/Maintain/Knowledge/Source/Record/Reconciliation.rs";

const P945: &str = "Element/Maintain/KnowledgeCore/Source/Dispatch/Outcome.rs";

const P946: &str = "Element/Maintain/KnowledgeCore/Source/Duplicate/Group.rs";

const P947: &str = "Element/Maintain/KnowledgeCore/Source/Round/Outcome.rs";

const P948: &str = "Element/Maintain/Manifest/Source/Cargo/Entry.rs";

const P949: &str = "Element/Maintain/Manifest/Source/Cargo/File.rs";

const P950: &str = "Element/Maintain/Manifest/Source/Library.rs";

const P951: &str = "Element/Maintain/Manifest/Source/NPM/Entry.rs";

const P952: &str = "Element/Maintain/Manifest/Source/NPM/File.rs";

const P953: &str = "Element/Maintain/Manual/Source/Model.rs";

const P954: &str = "Element/Maintain/Manual/Source/Pages.rs";

const P955: &str = "Element/Maintain/Oracle/Source/Origin/Git.rs";

const P956: &str = "Element/Maintain/Oracle/Source/Origin/Working.rs";

const P957: &str = "Element/Maintain/Oracle/Source/Record/Declaration.rs";

const P958: &str = "Element/Maintain/Oracle/Source/Record/Evidence.rs";

const P959: &str = "Element/Maintain/Oracle/Source/Record/Member.rs";

const P960: &str = "Element/Maintain/Oracle/Source/Record/Parameter.rs";

const P961: &str = "Element/Maintain/Oracle/Source/Record/Report.rs";

const P962: &str = "Element/Maintain/Oracle/Source/Scan/Corpus.rs";

const P963: &str = "Element/Maintain/Oracle/Source/Scan/Import.rs";

const P964: &str = "Element/Maintain/Oracle/Source/Scan/Proxy.rs";

const P965: &str = "Element/Maintain/Oracle/Source/Scan/Skip.rs";

const P966: &str = "Element/Maintain/PerformanceCore/Source/Model.rs";

const P967: &str =
	"Element/Maintain/PerformanceDocumentation/Source/Library.rs";

const P968: &str = "Element/Maintain/Query/Source/Demand/Contract/Demand.rs";

const P969: &str = "Element/Maintain/Query/Source/Demand/Contract/Reply.rs";

const P970: &str = "Element/Maintain/Query/Source/Demand/Contract/Request.rs";

const P971: &str = "Element/Maintain/Query/Source/Demand/Session.rs";

const P972: &str = "Element/Maintain/Query/Source/Input.rs";

const P973: &str = "Element/Maintain/Release/Source/Library.rs";

const P974: &str = "Element/Maintain/Release/Source/Member.rs";

const P975: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Document.rs";

const P976: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Outcome.rs";

const P977: &str = "Element/Maintain/Repository/Source/Gitlink/Declare/Module/Model/Section.rs";

const P978: &str =
	"Element/Maintain/Repository/Source/Gitlink/Declare/Submodule.rs";

const P979: &str =
	"Element/Maintain/Repository/Source/Gitlink/Sync/Init/Counts.rs";

const P980: &str = "Element/Maintain/Repository/Source/Library.rs";

const P981: &str = "Element/Maintain/Repository/Source/Read/State/Change.rs";

const P982: &str = "Element/Maintain/Repository/Source/Read/State/Report.rs";

const P983: &str =
	"Element/Maintain/Repository/Source/Upkeep/Mirror/Rebase/Model/Distance.rs";

const P984: &str =
	"Element/Maintain/Repository/Source/Upkeep/Settings/Setting/Model/Call.rs";

const P985: &str = "Element/Maintain/Runtime/Source/Runtime/Command/Output.rs";

const P986: &str =
	"Element/Maintain/Runtime/Source/Runtime/Command/Supervise/Decision.rs";

const P987: &str =
	"Element/Maintain/Runtime/Source/Runtime/Command/Supervise/Policy.rs";

const P988: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Entry.rs";

const P989: &str = "Element/Maintain/Runtime/Source/Runtime/Walk/Found.rs";

const P990: &str = "Element/Maintain/Scenario/Source/Adapter/CDP.rs";

const P991: &str = "Element/Maintain/Scenario/Source/Adapter/HTTP.rs";

const P992: &str = "Element/Maintain/Scenario/Source/Adapter/Packaged.rs";

const P993: &str = "Element/Maintain/Scenario/Source/Adapter/Process.rs";

const P994: &str = "Element/Maintain/Scenario/Source/Adapter/REPL.rs";

const P995: &str = "Element/Maintain/Scenario/Source/Assertion.rs";

const P996: &str = "Element/Maintain/Scenario/Source/Cache.rs";

const P997: &str = "Element/Maintain/Scenario/Source/Fixture/Extension.rs";

const P998: &str = "Element/Maintain/Scenario/Source/Fixture/Git.rs";

const P999: &str = "Element/Maintain/Scenario/Source/Fixture.rs";

const P1000: &str = "Element/Maintain/Scenario/Source/Log/Analyze.rs";

const P1001: &str = "Element/Maintain/Scenario/Source/Log/Header.rs";

const P1002: &str = "Element/Maintain/Scenario/Source/Log/Locate.rs";

const P1003: &str = "Element/Maintain/Scenario/Source/Log/Segment.rs";

const P1004: &str = "Element/Maintain/Scenario/Source/Log/Slice.rs";

const P1005: &str = "Element/Maintain/Scenario/Source/Log.rs";

const P1006: &str = "Element/Maintain/Scenario/Source/Model.rs";

const P1007: &str =
	"Element/Maintain/Scenario/Source/ProductionParity/Binding.rs";

const P1008: &str =
	"Element/Maintain/Scenario/Source/ProductionParity/Environment.rs";

const P1009: &str = "Element/Maintain/Scenario/Source/ProductionParity.rs";

const P1010: &str = "Element/Maintain/Scenario/Source/Report/Markdown.rs";

const P1011: &str = "Element/Maintain/Scenario/Source/Report.rs";

const P1012: &str = "Element/Maintain/Scenario/Source/Runner.rs";

const P1013: &str = "Element/Maintain/Serve/Source/MapPath.rs";

const P1014: &str = "Element/Maintain/Serve/Source/ParseArgument.rs";

const P1015: &str = "Element/Maintain/Serve/Source/Request.rs";

const P1016: &str = "Element/Maintain/ServiceGraph/Source/Analysis.rs";

const P1017: &str = "Element/Maintain/ServiceGraph/Source/Bag.rs";

const P1018: &str = "Element/Maintain/ServiceGraph/Source/Derive.rs";

const P1019: &str =
	"Element/Maintain/ServiceGraph/Source/DisabledImpactEntry.rs";

const P1020: &str = "Element/Maintain/ServiceGraph/Source/Graph.rs";

const P1021: &str = "Element/Maintain/ServiceGraph/Source/Model.rs";

const P1022: &str = "Element/Maintain/ServiceGraph/Source/Options.rs";

const P1023: &str = "Element/Maintain/ServiceGraph/Source/ParseFile.rs";

const P1024: &str = "Element/Maintain/ServiceGraph/Source/Profile.rs";

const P1025: &str = "Element/Maintain/ServiceGraph/Source/ProfileResult.rs";

const P1026: &str = "Element/Maintain/ServiceGraph/Source/Result.rs";

const P1027: &str = "Element/Maintain/ServiceGraph/Source/Summary.rs";

const P1028: &str = "Element/Maintain/ServiceGraph/Source/Tauri.rs";

const P1029: &str = "Element/Maintain/TemplateCore/Source/Model.rs";

const P1030: &str =
	"Element/Maintain/TemplateCore/Source/TsconfigCheck/Model.rs";

const P1031: &str = "Element/Maintain/Transfer/Source/File.rs";

const P1032: &str = "Element/Maintain/Transfer/Source/Library.rs";

const P1033: &str = "Element/Maintain/VerificationMatrix/Source/Model.rs";

const P1034: &str =
	"Element/Maintain/Configuration/Source/Validate/Rust_Source.rs";

const P1035: &str = "Element/Maintain/Configuration/Source/Validate/Check/Connective_Match_Arms.rs";

const P1036: &str = "Element/Maintain/Configuration/Source/Validate/Check/Store_Domain_Names.rs";

const P1037: &str = "Element/Maintain/Configuration/Source/Validate/Check/Store_Seal_Scratch.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "AssetTables::Facts::ThemeContribution",

		CanonicalName: "ThemeContribution",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Facts::InputFacts",

		CanonicalName: "InputFacts",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::InputDigest",

		CanonicalName: "InputDigest",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::MIMERow",

		CanonicalName: "MIMERow",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::ThemeRow",

		CanonicalName: "ThemeRow",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::IconRow",

		CanonicalName: "IconRow",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::AssetRow",

		CanonicalName: "AssetRow",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::GalleryRow",

		CanonicalName: "GalleryRow",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::Counts",

		CanonicalName: "Counts",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::Output",

		CanonicalName: "Output",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Boundary::Elements::ElementSummary::Struct",

		CanonicalName: "ElementsElementSummary",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Boundary::Report::Summary::Struct",

		CanonicalName: "ReportSummaryRow",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildArgument::Struct",

		CanonicalName: "BuildArgument",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildError::Enum",

		CanonicalName: "BuildError",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildManifest::Struct",

		CanonicalName: "BuildManifest",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildManifest::Meta::Struct",

		CanonicalName: "BuildManifestMeta",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildTarget::Architecture::Struct",

		CanonicalName: "BuildTargetArchitecture",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Census::Report::Struct",

		CanonicalName: "CensusReportRow",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CLIEliminate::Struct",

		CanonicalName: "CLIEliminateCLIEliminate",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CLIEliminate::Stats::Struct",

		CanonicalName: "CLIEliminateStatsRow",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Facts::Upstream_Field",

		CanonicalName: "Upstream_Field",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Families::Fold::Report",

		CanonicalName: "Report",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_Expr",

		CanonicalName: "Type_Expr",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Field",

		CanonicalName: "Field",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Pin",

		CanonicalName: "Pin",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_Def",

		CanonicalName: "Type_Def",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Outputs",

		CanonicalName: "Outputs",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Output",

		CanonicalName: "Output",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Render::Codec",

		CanonicalName: "Codec",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Render::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Input",

		CanonicalName: "Input",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Rendered",

		CanonicalName: "Rendered",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Output",

		CanonicalName: "Output",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::Domain",

		CanonicalName: "Domain",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Generator::DTO::Alias::Node::Struct",

		CanonicalName: "AliasNode",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Typed::Struct",

		CanonicalName: "IdentityTyped",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::KeyRow",

		CanonicalName: "KeyRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::IDRow",

		CanonicalName: "IDRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::ExtensionRow",

		CanonicalName: "ExtensionRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::SupplementalFact",

		CanonicalName: "SupplementalFact",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Categories",

		CanonicalName: "Categories",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Render::Category",

		CanonicalName: "Category",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::Pair",

		CanonicalName: "Pair",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::Struct",

		CanonicalName: "LanguageFeatureSurfaceDerive",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy::Type",

		CanonicalName: "LanguageFeatureSurfacePolicy",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireOverride",

		CanonicalName: "WireOverride",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::LegacyWireRow",

		CanonicalName: "LegacyWireRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardValue",

		CanonicalName: "GuardValue",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardSetting",

		CanonicalName: "GuardSetting",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerValue",

		CanonicalName: "ProviderIDOwnerValue",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerSetting",

		CanonicalName: "ProviderIDOwnerSetting",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipException",

		CanonicalName: "OwnershipException",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RefreshRoute",

		CanonicalName: "RefreshRoute",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RawMethodContract",

		CanonicalName: "RawMethodContract",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadKind",

		CanonicalName: "PayloadKind",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadShape",

		CanonicalName: "PayloadShape",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireDerivation",

		CanonicalName: "WireDerivation",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::Ownership",

		CanonicalName: "Ownership",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::Type",

		CanonicalName: "MainThreadProtocolPolicy",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Derived",

		CanonicalName: "Derived",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::StockCustomer",

		CanonicalName: "StockCustomer",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Pool",

		CanonicalName: "Pool",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Method_Fact",

		CanonicalName: "Method_Fact",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::WireOrigin",

		CanonicalName: "WireOrigin",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::PayloadOrigin",

		CanonicalName: "PayloadOrigin",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Exception",

		CanonicalName: "Exception",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Arm",

		CanonicalName: "Arm",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Comment",

		CanonicalName: "Comment",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndex",

		CanonicalName: "MountainIndex",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::Inference",

		CanonicalName: "Inference",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenObjectOwnership::ObjectOwnership::Families::Derived",

		CanonicalName: "Derived",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenOutput::Output::Batch::Job",

		CanonicalName: "Job",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenOutput::Output::Batch::Verbatim_Job",

		CanonicalName: "Verbatim_Job",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProduct::Product::Struct::Struct",

		CanonicalName: "CodegenProductProduct",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::ProviderOverride",

		CanonicalName: "ProviderOverride",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::Type",

		CanonicalName: "ProtocolPolicy",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Pool",

		CanonicalName: "Pool",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Handler",

		CanonicalName: "Handler",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Method",

		CanonicalName: "Method",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Dispatch",

		CanonicalName: "Dispatch",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Render::Gap",

		CanonicalName: "Gap",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::HandlerRow",

		CanonicalName: "HandlerRow",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::MethodRow",

		CanonicalName: "MethodRow",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::DispatchRow",

		CanonicalName: "DispatchRow",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::GapRow",

		CanonicalName: "GapRow",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::Struct",

		CanonicalName: "ProtocolRows",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::Digests",

		CanonicalName: "Digests",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::BagKey::Struct",

		CanonicalName: "RecordBagKey",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Derived::Struct",

		CanonicalName: "RecordDerived",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::FactRef::Struct",

		CanonicalName: "RecordFactRef",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Manifest::Struct",

		CanonicalName: "RecordManifest",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Member::Struct",

		CanonicalName: "RecordMember",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Row::Struct",

		CanonicalName: "RecordRowRow",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::Entry",

		CanonicalName: "Entry",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::ServiceIdentifier",

		CanonicalName: "ServiceIdentifier",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Registry::Row::Struct",

		CanonicalName: "RegistryRowRow",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Parameter_Row",

		CanonicalName: "Parameter_Row",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Method_Row",

		CanonicalName: "Method_Row",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::Protocol_Row",

		CanonicalName: "Protocol_Row",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSkyBridgeAdapters::SkyBridgeAdapters::SkyLanguageFeatureProviderRowValues",

		CanonicalName: "SkyLanguageFeatureProviderRowValues",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Artefact::Struct",

		CanonicalName: "SyncArtefact",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::ChannelEvent::ChannelEventBridgeRow",

		CanonicalName: "ChannelEventBridgeRow",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Defines::DefineKind",

		CanonicalName: "DefineKind",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Mirror::Request::Struct",

		CanonicalName: "MirrorRequestRow",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Registry::Channel::Output::Struct",

		CanonicalName: "ChannelOutputRow",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Registry::ChannelEvent::Binding::Struct",

		CanonicalName: "ChannelEventBinding",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Registry::ChannelEvent::Row::Struct",

		CanonicalName: "ChannelEventRowRow",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Render_Task",

		CanonicalName: "Render_Task",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Rendered",

		CanonicalName: "Rendered",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Run::Fn::Prepared",

		CanonicalName: "Prepared",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::SkyChannels::SkyChannelName",

		CanonicalName: "SkyChannelName",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::SkyChannels::SkyChannelRow",

		CanonicalName: "SkyChannelRow",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::Handler::ModuleSchema::Row",

		CanonicalName: "Row",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Notification_Visitor",

		CanonicalName: "Notification_Visitor",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Effect_Visitor",

		CanonicalName: "Effect_Visitor",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Arm",

		CanonicalName: "Arm",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Fn::Flat",

		CanonicalName: "Flat",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::WireRow",

		CanonicalName: "WireRow",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::StockRow",

		CanonicalName: "StockRow",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::NativeHostRow",

		CanonicalName: "NativeHostRow",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::NotificationRow",

		CanonicalName: "NotificationRow",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenSync::Sync::Vocabulary::WireOwner::Rows",

		CanonicalName: "Rows",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTier::Output::Tier::Table::Capability::Struct",

		CanonicalName: "TableCapability",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTier::Tier::LandTierGlobals",

		CanonicalName: "LandTierGlobals",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTier::Tier::ImportMeta",

		CanonicalName: "ImportMeta",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::Table::Struct",

		CanonicalName: "RustTable",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::CommandRow",

		CanonicalName: "CommandRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::MenuRow",

		CanonicalName: "MenuRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::KeybindingRow",

		CanonicalName: "KeybindingRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionPointRow",

		CanonicalName: "ExtensionPointRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ConfigurationRow",

		CanonicalName: "ConfigurationRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ViewRow",

		CanonicalName: "ViewRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ViewContainerRow",

		CanonicalName: "ViewContainerRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ContextKeyRow",

		CanonicalName: "ContextKeyRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::APIProposalRow",

		CanonicalName: "APIProposalRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ActivationEventRow",

		CanonicalName: "ActivationEventRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionDependencyRow",

		CanonicalName: "ExtensionDependencyRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::LanguageRow",

		CanonicalName: "LanguageRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::GrammarRow",

		CanonicalName: "GrammarRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ThemeRow",

		CanonicalName: "ThemeRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ExtensionRow",

		CanonicalName: "ExtensionRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ModuleRow",

		CanonicalName: "ModuleRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::OrphanRow",

		CanonicalName: "OrphanRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::PruneCandidateRow",

		CanonicalName: "PruneCandidateRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraph::GateRow",

		CanonicalName: "GateRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::GateRow",

		CanonicalName: "GateRow",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Generated::ContributionGraphLiveness::ProfileRowValues",

		CanonicalName: "ProfileRowValues",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::AssetTables::Derive::Input",

		CanonicalName: "Input",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::AssetTables::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Contract::Decision::Struct",

		CanonicalName: "ContractDecisionRow",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_Kind",

		CanonicalName: "Stage_Kind",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_Spec",

		CanonicalName: "Stage_Spec",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Plan",

		CanonicalName: "Plan",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Mode",

		CanonicalName: "Run_Mode",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Cancel_Token",

		CanonicalName: "Cancel_Token",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Invocation",

		CanonicalName: "Invocation",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Runner",

		CanonicalName: "Runner",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Options",

		CanonicalName: "Options",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Counters",

		CanonicalName: "Counters",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record_Scope",

		CanonicalName: "Record_Scope",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Record",

		CanonicalName: "Record",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Event",

		CanonicalName: "Event",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Reject_Reason",

		CanonicalName: "Reject_Reason",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_State",

		CanonicalName: "Stage_State",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Outcome",

		CanonicalName: "Run_Outcome",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Error_Kind",

		CanonicalName: "Error_Kind",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_Error",

		CanonicalName: "Run_Error",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Stage_View",

		CanonicalName: "Stage_View",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_View",

		CanonicalName: "Run_View",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Report",

		CanonicalName: "Report",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Command",

		CanonicalName: "Command",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Run_State",

		CanonicalName: "Run_State",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Actor_Slot",

		CanonicalName: "Actor_Slot",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Forward",

		CanonicalName: "Forward",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Owner",

		CanonicalName: "Owner",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Handle",

		CanonicalName: "Handle",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Coordinator::Tests::Gate",

		CanonicalName: "Gate",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Compile::Compile_Wind::Fingerprint",

		CanonicalName: "Fingerprint",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Environment::Test_Build::Contract",

		CanonicalName: "Contract",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Environment::Test_Build::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Producer::Rest_Producer::Struct",

		CanonicalName: "ProducerRest_Producer",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Stage::Prepare::Reuse",

		CanonicalName: "Reuse",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::CLI::Stage::Prepare::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Export::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Infer::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Handler::Type",

		CanonicalName: "ProcedureHandlerType",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Outcome::Struct",

		CanonicalName: "ProcedureOutcomeRow",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Procedure::Settle::Struct",

		CanonicalName: "ProcedureSettle",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Substitute::Contract::Context::Struct",

		CanonicalName: "ContractContextRowType",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Body::Struct",

		CanonicalName: "VerifyBodyRow",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::IPC::Struct",

		CanonicalName: "VerifyIPC",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Manifest::Struct",

		CanonicalName: "VerifyManifestRow",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Driver::Verify::Resources::Struct",

		CanonicalName: "VerifyResources",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Pipeline",

		CanonicalName: "Pipeline",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Finding",

		CanonicalName: "Finding",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Dependency",

		CanonicalName: "Dependency",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Producer_Node",

		CanonicalName: "Producer_Node",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Stage",

		CanonicalName: "Stage",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Graph",

		CanonicalName: "Graph",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Order::Stage_Declaration",

		CanonicalName: "Stage_Declaration",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Cache::Prune_Report",

		CanonicalName: "Prune_Report",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Cache::Shape",

		CanonicalName: "Shape",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Checksum_Row",

		CanonicalName: "Checksum_Row",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Checksum_Entry",

		CanonicalName: "Checksum_Entry",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Checksum::Parse_Result",

		CanonicalName: "Parse_Result",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnumType",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Copy::Stats",

		CanonicalName: "Stats",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Digest::Copy_File",

		CanonicalName: "Copy_File",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Digest::Copy_Plan",

		CanonicalName: "Copy_Plan",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Emit::Outcome",

		CanonicalName: "Outcome",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Probe::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Probe::Probe_Outcome",

		CanonicalName: "Probe_Outcome",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Plan_Metadata",

		CanonicalName: "Plan_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Counts",

		CanonicalName: "Counts",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Executable_Metadata",

		CanonicalName: "Executable_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Executable_Facts",

		CanonicalName: "Executable_Facts",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Node_Metadata",

		CanonicalName: "Node_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Node_Facts",

		CanonicalName: "Node_Facts",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Runtime_Metadata",

		CanonicalName: "Test_Runtime_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Certificate_Metadata",

		CanonicalName: "Test_Certificate_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Test_Metadata",

		CanonicalName: "Test_Metadata",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Package_Manifest",

		CanonicalName: "Package_Manifest",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Package_Source",

		CanonicalName: "Package_Source",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::File_Stamp",

		CanonicalName: "File_Stamp",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Identity",

		CanonicalName: "Verify_Identity",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Counts",

		CanonicalName: "Verify_Counts",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Hash_Check",

		CanonicalName: "Verify_Hash_Check",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Sums",

		CanonicalName: "Verify_Sums",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Verify_Report",

		CanonicalName: "Verify_Report",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Identity",

		CanonicalName: "Ledger_Identity",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Sums",

		CanonicalName: "Ledger_Sums",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger_Row",

		CanonicalName: "Ledger_Row",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Schema::Ledger",

		CanonicalName: "Ledger",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Request",

		CanonicalName: "Request",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Outcome",

		CanonicalName: "Outcome",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Copy_Decision",

		CanonicalName: "Copy_Decision",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Stage_Decision",

		CanonicalName: "Stage_Decision",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Stage::Materialized",

		CanonicalName: "Materialized",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Package::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Tests::Environment_Guard",

		CanonicalName: "Environment_Guard",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage",

		CanonicalName: "Stage",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Selection",

		CanonicalName: "Selection",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Status",

		CanonicalName: "Status",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage_Result",

		CanonicalName: "Stage_Result",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Stage_Outcome",

		CanonicalName: "Stage_Outcome",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::Report",

		CanonicalName: "Report",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Host::Resolution::Struct",

		CanonicalName: "HostResolution",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Plan::Struct",

		CanonicalName: "ResolutionPlanRow",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Plan::Context",

		CanonicalName: "Context",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Profile_Descriptor::Invariants::Host_Facts",

		CanonicalName: "Host_Facts",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Profile_Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Overlay::Struct",

		CanonicalName: "TableOverlayRow",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Overlay_Row::Struct",

		CanonicalName: "TableOverlay_Row",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Preset::Struct",

		CanonicalName: "TablePreset",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Profile::Struct",

		CanonicalName: "TableProfile",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Route_Row::Struct",

		CanonicalName: "TableRoute_Row",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Route::Table::Tables::Struct",

		CanonicalName: "TableTables",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Resolution::Variant::Resolution::Resolution::Struct",

		CanonicalName: "ResolutionResolutionRow",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Marker::File_Row",

		CanonicalName: "File_Row",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Marker::Marker",

		CanonicalName: "Marker",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Run::Context",

		CanonicalName: "Context",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Run::Decision",

		CanonicalName: "Decision",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Cache::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Contract::Handoff::Struct",

		CanonicalName: "ContractHandoff",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Bundle::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Marker::Marker",

		CanonicalName: "Marker",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Run::Context",

		CanonicalName: "Context",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Run::Decision",

		CanonicalName: "Decision",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Frontend::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Guard::Struct",

		CanonicalName: "TransactionGuard",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Transaction::Lock::Guard::Struct",

		CanonicalName: "LockGuardRow",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Batch",

		CanonicalName: "Batch",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Stage_Work",

		CanonicalName: "Stage_Work",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Plan",

		CanonicalName: "Plan",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Report",

		CanonicalName: "Report",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Pump_Outcome",

		CanonicalName: "Pump_Outcome",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Watch::Loop",

		CanonicalName: "Loop",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Build::Argument::Struct",

		CanonicalName: "BuildArgumentRow",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Build::Verb::Enum",

		CanonicalName: "BuildVerbEnum",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Run::Contract::Argument::Struct",

		CanonicalName: "ContractArgumentRow",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Run::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Run::Generate::ContributionGraph::Verb::Enum",

		CanonicalName: "ContributionGraphVerbEnum",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Run::Generate::Derivations::Verb::Enum",

		CanonicalName: "DerivationsVerbEnum",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnumType",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Codegen::Engine::All::Plan::Declaration",

		CanonicalName: "Declaration",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Codegen::Engine::Verb::Enum",

		CanonicalName: "EngineVerbEnum",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Derive::Input",

		CanonicalName: "Input",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Facts::Variant",

		CanonicalName: "Variant",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Model::WireRow",

		CanonicalName: "WireRow",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Model::Table",

		CanonicalName: "Table",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Model::Output",

		CanonicalName: "Output",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::CommandWire::Render::Table_Spec",

		CanonicalName: "Table_Spec",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Profile::CLI::Inspect::Resolve::JSON::Document",

		CanonicalName: "Document",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Profile::CLI::Inspect::Resolve::Model::Struct",

		CanonicalName: "ResolveModelRow",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Profile::Struct",

		CanonicalName: "ConfigurationProfileRow",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Workbench::Feature::Struct",

		CanonicalName: "WorkbenchFeatureRow",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Workbench::Struct",

		CanonicalName: "ConfigurationWorkbench",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Configuration::Struct",

		CanonicalName: "MaintainConfigurationRow",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::ComputedFinding",

		CanonicalName: "ComputedFinding",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::Computed",

		CanonicalName: "Computed",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::CommandAccum",

		CanonicalName: "CommandAccum",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::SourceModule",

		CanonicalName: "SourceModule",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Compute::ConfigAccum",

		CanonicalName: "ConfigurationAccum",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::DCE::Plan::Row",

		CanonicalName: "Row",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::DCE::Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Derive::Input",

		CanonicalName: "Input",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::ContributionGraph::Liveness::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Entry",

		CanonicalName: "Entry",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Behavior",

		CanonicalName: "Behavior",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::Capture_Guard",

		CanonicalName: "Capture_Guard",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroDomain",

		CanonicalName: "ZeroDomain",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroInput",

		CanonicalName: "ZeroInput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ZeroOutput",

		CanonicalName: "ZeroOutput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftDomain",

		CanonicalName: "DriftDomain",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftInput",

		CanonicalName: "DriftInput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::DriftOutput",

		CanonicalName: "DriftOutput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::OpaqueDomain",

		CanonicalName: "OpaqueDomain",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ConditionalDomain",

		CanonicalName: "ConditionalDomain",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::ConditionalInput",

		CanonicalName: "ConditionalInput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::Temp",

		CanonicalName: "Temp",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactDomain",

		CanonicalName: "FileArtifactDomain",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactInput",

		CanonicalName: "FileArtifactInput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Catalog::Test::FileArtifactOutput",

		CanonicalName: "FileArtifactOutput",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Input",

		CanonicalName: "Input",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Output",

		CanonicalName: "Output",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Manifest",

		CanonicalName: "Manifest",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Report_Summary",

		CanonicalName: "Report_Summary",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Counts",

		CanonicalName: "Counts",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Certificate_Row",

		CanonicalName: "Certificate_Row",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Evidence",

		CanonicalName: "Evidence",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Conformance::Domain",

		CanonicalName: "Domain",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Input",

		CanonicalName: "Input",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Invariant",

		CanonicalName: "Invariant",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Stage",

		CanonicalName: "Stage",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Texts",

		CanonicalName: "Texts",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Services",

		CanonicalName: "Services",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Output",

		CanonicalName: "Output",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::KnowledgeDCE::Domain",

		CanonicalName: "Domain",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Input",

		CanonicalName: "Input",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Argument",

		CanonicalName: "Argument",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Row",

		CanonicalName: "Row",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table",

		CanonicalName: "Table",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Output",

		CanonicalName: "Output",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Domain",

		CanonicalName: "Domain",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table_Kind",

		CanonicalName: "Table_Kind",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Channel_Entry",

		CanonicalName: "Channel_Entry",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Source_Arg",

		CanonicalName: "Source_Argument",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Source_Row",

		CanonicalName: "Source_Row",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ReactorDescriptors::Table_Facts",

		CanonicalName: "Table_Facts",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Input",

		CanonicalName: "Input",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Output",

		CanonicalName: "Output",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::RestFacts::Domain",

		CanonicalName: "Domain",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::ServiceGraph::Domain",

		CanonicalName: "Domain",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Kind",

		CanonicalName: "Kind",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Reply",

		CanonicalName: "Reply",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Options",

		CanonicalName: "Options",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Counters",

		CanonicalName: "Counters",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Record",

		CanonicalName: "Record",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Event",

		CanonicalName: "Event",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Flight_Key",

		CanonicalName: "Flight_Key",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Engine",

		CanonicalName: "Engine",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Handle",

		CanonicalName: "Handle",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::Session::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Input",

		CanonicalName: "Input",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Output",

		CanonicalName: "Output",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::TestBuild::Domain",

		CanonicalName: "Domain",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Compute::FeatureState",

		CanonicalName: "FeatureState",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Derive::Input",

		CanonicalName: "Input",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Feature",

		CanonicalName: "Feature",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Capability",

		CanonicalName: "Capability",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Hook",

		CanonicalName: "Hook",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Facts::Struct",

		CanonicalName: "FeatureConformanceFactsRow",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Fork::Finding",

		CanonicalName: "Finding",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Plan",

		CanonicalName: "Plan",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Flavor",

		CanonicalName: "Flavor",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::AssignmentRow",

		CanonicalName: "AssignmentRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ProfileAssignment",

		CanonicalName: "ProfileAssignment",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CellRow",

		CanonicalName: "CellRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::FeatureRow",

		CanonicalName: "FeatureRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CapabilityRow",

		CanonicalName: "CapabilityRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::OmissionRow",

		CanonicalName: "OmissionRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::ParityRow",

		CanonicalName: "ParityRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::RegressionRow",

		CanonicalName: "RegressionRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::InvariantRow",

		CanonicalName: "InvariantRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::FindingRow",

		CanonicalName: "FindingRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::CountsRow",

		CanonicalName: "CountsRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Matrix",

		CanonicalName: "Matrix",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::BaselineCell",

		CanonicalName: "BaselineCell",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureConformance::Model::Baseline",

		CanonicalName: "Baseline",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::Derive::Input",

		CanonicalName: "Input",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::CapabilityResolution",

		CanonicalName: "CapabilityResolution",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::VariantRow",

		CanonicalName: "VariantRow",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::ProfileSurfaces::Matrix",

		CanonicalName: "Matrix",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::Render::String_Pool",

		CanonicalName: "String_Pool",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureCore::ServicePlan::Row",

		CanonicalName: "Row",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Derive::Input",

		CanonicalName: "Input",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::FeatureGateRow",

		CanonicalName: "FeatureGateRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::KnowledgeRow",

		CanonicalName: "KnowledgeRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::InvariantRow",

		CanonicalName: "InvariantRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::GapRow",

		CanonicalName: "GapRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::CountsRow",

		CanonicalName: "CountsRow",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::FeatureMatrix::Matrix::Matrix",

		CanonicalName: "Matrix",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Check::Surface::Build_Environment_Read_Check::Row",

		CanonicalName: "Row",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Check::Surface::Build_Environment_Read_Check::Raw_Read_Report",

		CanonicalName: "Raw_Read_Report",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Checks::Check",

		CanonicalName: "Check",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Generation::Discover::Generation_Discovered::Struct",

		CanonicalName: "DiscoverGeneration_Discovered",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Incremental::Run_Result",

		CanonicalName: "Run_Result",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Incremental::Selected",

		CanonicalName: "Selected",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Outcome::Struct",

		CanonicalName: "GateOutcomeRow",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Stage::Decision",

		CanonicalName: "Decision",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Inventory::Row::Struct",

		CanonicalName: "InventoryRowRow",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Check::Freshness",

		CanonicalName: "Freshness",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::DeadBranch",

		CanonicalName: "DeadBranch",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::InvalidTier",

		CanonicalName: "InvalidTier",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::Decision",

		CanonicalName: "Decision",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::VariantDecision",

		CanonicalName: "VariantDecision",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Decide::Decisions",

		CanonicalName: "Decisions",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Derive::Derived",

		CanonicalName: "Derived",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::Capability",

		CanonicalName: "Capability",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::GraphOverlay",

		CanonicalName: "GraphOverlay",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::GraphFacts",

		CanonicalName: "GraphFacts",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Graph::Graph",

		CanonicalName: "Graph",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Ingest::Ingested",

		CanonicalName: "Ingested",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Rows::Node",

		CanonicalName: "Node",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Options",

		CanonicalName: "Options",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Stage",

		CanonicalName: "Stage",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Texts",

		CanonicalName: "Texts",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Paths",

		CanonicalName: "Paths",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::Written",

		CanonicalName: "Written",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Run::RunOutcome",

		CanonicalName: "RunOutcome",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Services::ServicesOutcome",

		CanonicalName: "ServicesOutcome",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Validate::Invariant",

		CanonicalName: "Invariant",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::TierRow",

		CanonicalName: "TierRow",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::DefineRow",

		CanonicalName: "DefineRow",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Overlay",

		CanonicalName: "Overlay",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Facts",

		CanonicalName: "Facts",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::KnowledgeDCE::Values::Values",

		CanonicalName: "Values",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::LanguageAssociations::Derive::Input",

		CanonicalName: "Input",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::LanguageAssociations::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Domain::Domain",

		CanonicalName: "Domain",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Domain::Input",

		CanonicalName: "Input",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Entry",

		CanonicalName: "Entry",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Manifest",

		CanonicalName: "Manifest",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Manifest::Test::Fixture",

		CanonicalName: "Fixture",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Model::Producer",

		CanonicalName: "Producer",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Model::Artifact",

		CanonicalName: "Artifact",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Model::Map",

		CanonicalName: "Map",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Ratchet::Entry",

		CanonicalName: "Entry",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Allowance::Allowance",

		CanonicalName: "Allowance",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Category",

		CanonicalName: "Category",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Entry",

		CanonicalName: "Entry",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Baseline_Entry",

		CanonicalName: "Baseline_Entry",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Baseline",

		CanonicalName: "Baseline",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Model::Report",

		CanonicalName: "Report",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Size::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Ownership::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Budget::Row",

		CanonicalName: "Row",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Budget::Result_Row",

		CanonicalName: "Result_Row",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Certificate_Row",

		CanonicalName: "Certificate_Row",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Row",

		CanonicalName: "Row",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Event",

		CanonicalName: "Event",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate::Collector",

		CanonicalName: "Collector",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Package::Row",

		CanonicalName: "Row",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Package::Collector",

		CanonicalName: "Collector",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Side_Pass::Row",

		CanonicalName: "Row",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Row",

		CanonicalName: "Stage_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Cache_Counts",

		CanonicalName: "Stage_Cache_Counts",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Outcome_Row",

		CanonicalName: "Stage_Outcome_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Savings",

		CanonicalName: "Pipeline_Savings",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Stage_Row",

		CanonicalName: "Pipeline_Stage_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Pipeline_Row",

		CanonicalName: "Pipeline_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Row",

		CanonicalName: "Cache_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Layout_Row",

		CanonicalName: "Cache_Layout_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Cache_Shard_Row",

		CanonicalName: "Cache_Shard_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Scan_Row",

		CanonicalName: "Scan_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Fact_Row",

		CanonicalName: "Fact_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Impact_Selection",

		CanonicalName: "Impact_Selection",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Selection",

		CanonicalName: "Selection",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Selection_Row",

		CanonicalName: "Selection_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Test_Selection",

		CanonicalName: "Test_Selection",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Outcome_Stage_Row",

		CanonicalName: "Outcome_Stage_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Shard_Root_Row",

		CanonicalName: "Shard_Root_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Shard_Provenance_Row",

		CanonicalName: "Shard_Provenance_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Certificate_Outcome_Row",

		CanonicalName: "Certificate_Outcome_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Verification_Row",

		CanonicalName: "Verification_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Lane_Row",

		CanonicalName: "Lane_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Execution_Row",

		CanonicalName: "Execution_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Fanout_Row",

		CanonicalName: "Fanout_Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Report",

		CanonicalName: "Report",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Sample",

		CanonicalName: "Sample",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Metrics::Stage_Accumulator",

		CanonicalName: "Stage_Accumulator",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Performance::Trace::OTLP_Span",

		CanonicalName: "OTLP_Span",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Cargo::Struct",

		CanonicalName: "PolicyCargo",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Dangerous::Struct",

		CanonicalName: "PolicyDangerous",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Mode::Enum",

		CanonicalName: "PolicyModeEnum",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::NPM::Struct",

		CanonicalName: "PolicyNPM",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Python::Struct",

		CanonicalName: "PolicyPython",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Registry::Struct",

		CanonicalName: "PolicyRegistry",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Scope::Discover::Support::Walk::Fences::Struct",

		CanonicalName: "WalkFences",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Scope::Struct",

		CanonicalName: "PolicyScopeRow",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Verify::Struct",

		CanonicalName: "PolicyVerify",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Policy::Struct",

		CanonicalName: "MaintainPolicy",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Kind",

		CanonicalName: "Kind",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Finding",

		CanonicalName: "Finding",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Spec",

		CanonicalName: "Spec",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Schema_Probe",

		CanonicalName: "Schema_Probe",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Coverage",

		CanonicalName: "Coverage",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Check::Test::Temp",

		CanonicalName: "Temp",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Domain::Domain",

		CanonicalName: "Domain",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Domain::Input",

		CanonicalName: "Input",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Run::Outcome",

		CanonicalName: "Outcome",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Run::Run_Result",

		CanonicalName: "Run_Result",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Provenance::Shard::Shard_Result",

		CanonicalName: "Shard_Result",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Regenerate::Checkpoint::Digests",

		CanonicalName: "Digests",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Regenerate::Stage::Enum",

		CanonicalName: "RegenerateStageEnum",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Artifact::Struct",

		CanonicalName: "LedgerArtifactRow",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Finding::Struct",

		CanonicalName: "LedgerFindingRow",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Owner::Struct",

		CanonicalName: "LedgerOwnerRow",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Row::Struct",

		CanonicalName: "LedgerRowRow",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Struct",

		CanonicalName: "RegistryLedgerRow",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Projection::Test::Temp",

		CanonicalName: "Temp",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Codegen_Verb",

		CanonicalName: "Codegen_Verb",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Gate",

		CanonicalName: "Gate",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Validator",

		CanonicalName: "Validator",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Script::Contract::Action::Enum",

		CanonicalName: "ContractActionEnum",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Script::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Docs::Verify::Outcome",

		CanonicalName: "Outcome",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Profiles::Resolve::Resolved",

		CanonicalName: "Resolved",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Profiles::Source::Pairing",

		CanonicalName: "Pairing",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Cache::Defer_Maintenance_Scope",

		CanonicalName: "Defer_Maintenance_Scope",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Request",

		CanonicalName: "Request",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Mode",

		CanonicalName: "Mode",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Kind",

		CanonicalName: "Kind",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Suite",

		CanonicalName: "Suite",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Plan",

		CanonicalName: "Plan",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::Summary",

		CanonicalName: "Summary",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceInput",

		CanonicalName: "TauriSurfaceInput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::RenderedFile",

		CanonicalName: "RenderedFile",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceOutput",

		CanonicalName: "TauriSurfaceOutput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceDomain",

		CanonicalName: "TauriSurfaceDomain",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigInput",

		CanonicalName: "BuildConfigurationInput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigOutput",

		CanonicalName: "BuildConfigurationOutput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigDomain",

		CanonicalName: "BuildConfigurationDomain",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Domain_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSInput",

		CanonicalName: "NLSInput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSOutput",

		CanonicalName: "NLSOutput",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSDomain",

		CanonicalName: "NLSDomain",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriPatchBoundary::Fork",

		CanonicalName: "Fork",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_BoundaryContainer",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Verb::Enum",

		CanonicalName: "TauriSurfaceVerbEnum",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityPolicy",

		CanonicalName: "CapabilityPolicy",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RemotePolicy",

		CanonicalName: "RemotePolicy",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Capability",

		CanonicalName: "Capability",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::HandlerEntry",

		CanonicalName: "HandlerEntry",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RegisteredCommand",

		CanonicalName: "RegisteredCommand",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CommandDefinition",

		CanonicalName: "CommandDefinition",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ParsedPermissions",

		CanonicalName: "ParsedPermissions",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionReference",

		CanonicalName: "PermissionReference",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionCatalog",

		CanonicalName: "PermissionCatalog",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ClassifiedPermission",

		CanonicalName: "ClassifiedPermission",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RedundantGrant",

		CanonicalName: "RedundantGrant",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionValidation",

		CanonicalName: "PermissionValidation",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::MIMERow",

		CanonicalName: "MIMERow",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Artifacts",

		CanonicalName: "Artifacts",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileProjection",

		CanonicalName: "ProfileProjection",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileSurface",

		CanonicalName: "ProfileSurface",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileManifestRow",

		CanonicalName: "ProfileManifestRow",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Validation",

		CanonicalName: "Validation",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::Collector",

		CanonicalName: "Collector",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ManifestArtifact",

		CanonicalName: "ManifestArtifact",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::SurfaceManifest",

		CanonicalName: "SurfaceManifest",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Verb",

		CanonicalName: "Verb",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Contract::Verb::Enum",

		CanonicalName: "ContractVerbEnumType",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Binary::Struct",

		CanonicalName: "RequireBinary",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Kind::Enum",

		CanonicalName: "RequireKindEnum",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Package::Struct",

		CanonicalName: "RequirePackage",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Status::Struct",

		CanonicalName: "RequireStatusRow",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Inventory::Require::Struct",

		CanonicalName: "InventoryRequire",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Action::Enum",

		CanonicalName: "ModelActionEnum",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Intent::Enum",

		CanonicalName: "ModelIntent",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Note::Struct",

		CanonicalName: "ModelNote",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Model::Refusal::Struct",

		CanonicalName: "ModelRefusal",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Run::Outcome::Struct",

		CanonicalName: "RunOutcomeRowType",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Update::Planning::Plan::Struct",

		CanonicalName: "PlanningPlanRow",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Certificate::Outcome_Cache",

		CanonicalName: "Outcome_Cache",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Certificate::Test::Temp",

		CanonicalName: "Temp",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Acronym_Naming::Counts",

		CanonicalName: "Counts",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Acronym_Naming::Baseline_Sets",

		CanonicalName: "Baseline_Sets",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::BBTree_Adoption::Exception",

		CanonicalName: "Exception",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::BBTree_Adoption::Hit",

		CanonicalName: "Hit",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Catalog::CatalogRow",

		CanonicalName: "CatalogRow",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Ownership::OwnershipRow",

		CanonicalName: "OwnershipRow",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Placeholder::PlaceholderRow",

		CanonicalName: "PlaceholderRow",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Scan::SourceFile",

		CanonicalName: "SourceFile",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Defines::Client_Tree",

		CanonicalName: "Client_Tree",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Duplicate_Guard::Brace_Scan",

		CanonicalName: "Brace_Scan",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Environment_Registry::Hand_List_Rule",

		CanonicalName: "Hand_List_Rule",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Execution_Spawn::Scanned",

		CanonicalName: "Scanned",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Execution_Spawn::Visitor",

		CanonicalName: "Visitor",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Generator_Scripts::Script_Class",

		CanonicalName: "Script_Class",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Hand_Defined::Allowed",

		CanonicalName: "Allowed",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Inventory_Drift::Canonical_Shape",

		CanonicalName: "Canonical_Shape",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::JSON_Boundary::Class",

		CanonicalName: "Class",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::JSON_Boundary::Rule",

		CanonicalName: "Rule",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Ontology_Classification::ClassificationRow",

		CanonicalName: "ClassificationRow",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Oxc_Facade::Counts",

		CanonicalName: "Counts",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Provenance::Generated_Finding",

		CanonicalName: "Generated_Finding",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Provenance::Generated_Scan",

		CanonicalName: "Generated_Scan",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Readiness_Literals::Legacy_File",

		CanonicalName: "Legacy_File",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Language",

		CanonicalName: "Ratchet_Language",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Rule",

		CanonicalName: "Ratchet_Rule",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Collect",

		CanonicalName: "Collect",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Shared_Framework::Ratchet_Local",

		CanonicalName: "Ratchet_Local",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Rule",

		CanonicalName: "Rule",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Finding",

		CanonicalName: "Finding",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scan_Result",

		CanonicalName: "Scan_Result",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Comment_Info",

		CanonicalName: "Comment_Info",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Catch_Class",

		CanonicalName: "Catch_Class",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scanned_File",

		CanonicalName: "Scanned_File",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Scanned_Rust_File",

		CanonicalName: "Scanned_Rust_File",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Baseline_Site",

		CanonicalName: "Baseline_Site",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Baseline_Data",

		CanonicalName: "Baseline_Data",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Silent_Failure::Silent_TypeScript_Visitor",

		CanonicalName: "Silent_TypeScript_Visitor",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Test_Applicability::Summary",

		CanonicalName: "Summary",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Derivation::Fact_Inventory",

		CanonicalName: "Fact_Inventory",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Derivation::Certificate_Report",

		CanonicalName: "Certificate_Report",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Derivation::Matrix_Report",

		CanonicalName: "Matrix_Report",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Derivation::Provider",

		CanonicalName: "Provider",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Derivation::Shared_Provider",

		CanonicalName: "Shared_Provider",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Cross::Edge",

		CanonicalName: "Edge",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Node_Kind",

		CanonicalName: "Node_Kind",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Relation",

		CanonicalName: "Relation",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Row",

		CanonicalName: "Row",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Graph",

		CanonicalName: "Graph",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Entry_Kind",

		CanonicalName: "Entry_Kind",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Entry",

		CanonicalName: "Entry",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Graph::Declared",

		CanonicalName: "Declared",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Persist::Outcome",

		CanonicalName: "Outcome",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Persist::Cursor",

		CanonicalName: "Cursor",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Query",

		CanonicalName: "Query",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Impact::Closure",

		CanonicalName: "Closure",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Bypass_Guard",

		CanonicalName: "Bypass_Guard",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Bypass_Scope",

		CanonicalName: "Bypass_Scope",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Session",

		CanonicalName: "Session",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Verdict",

		CanonicalName: "Verdict",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Outcome_Row",

		CanonicalName: "Outcome_Row",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Prune_Namespace_Row",

		CanonicalName: "Prune_Namespace_Row",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Incremental::Prune_Report",

		CanonicalName: "Prune_Report",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Report",

		CanonicalName: "Report",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Lane",

		CanonicalName: "Lane",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Runner",

		CanonicalName: "Runner",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Options",

		CanonicalName: "Options",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Counters",

		CanonicalName: "Counters",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Record",

		CanonicalName: "Record",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Event",

		CanonicalName: "Event",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Lane_Counts",

		CanonicalName: "Lane_Counts",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::In_Flight_View",

		CanonicalName: "In_Flight_View",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Command",

		CanonicalName: "Command",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Flight",

		CanonicalName: "Flight",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Flight_Key",

		CanonicalName: "Flight_Key",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Actor_Slot",

		CanonicalName: "Actor_Slot",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Forward",

		CanonicalName: "Forward",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Owner",

		CanonicalName: "Owner",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Handle",

		CanonicalName: "Handle",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Proactor::Tests::Gate",

		CanonicalName: "Gate",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Registry::Checker",

		CanonicalName: "Checker",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Request",

		CanonicalName: "Request",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Mode",

		CanonicalName: "Mode",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Selected",

		CanonicalName: "Selected",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Owner_Hit",

		CanonicalName: "Owner_Hit",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Plan",

		CanonicalName: "Plan",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Entry_Kind",

		CanonicalName: "Entry_Kind",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Entry",

		CanonicalName: "Entry",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Declared_Input",

		CanonicalName: "Declared_Input",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Select::Accum",

		CanonicalName: "Accum",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Settled",

		CanonicalName: "Settled",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::MacOS::Struct",

		CanonicalName: "NotarizeMacOS",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::Struct",

		CanonicalName: "BinaryNotarize",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Linux::Struct",

		CanonicalName: "SignLinux",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::MacOS::Struct",

		CanonicalName: "SignMacOSRow",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Windows::Struct",

		CanonicalName: "SignWindows",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Struct",

		CanonicalName: "BinarySign",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Updater::Struct",

		CanonicalName: "BinaryUpdater",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Struct",

		CanonicalName: "ConfigurationCoreBinary",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::CLI::Struct",

		CanonicalName: "ConfigurationCoreCLI",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Environment::Info::Struct",

		CanonicalName: "EnvironmentInfo",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Environment::Inventory::Struct",

		CanonicalName: "EnvironmentInventory",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Feature::Struct",

		CanonicalName: "ConfigurationCoreFeature",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Output::Format::Enum",

		CanonicalName: "OutputFormat",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Template::Struct",

		CanonicalName: "ConfigurationCoreTemplate",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestMenu",

		CanonicalName: "ManifestMenu",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestKeybinding",

		CanonicalName: "ManifestKeybinding",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestConfiguration",

		CanonicalName: "ManifestConfiguration",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestView",

		CanonicalName: "ManifestView",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestViewContainer",

		CanonicalName: "ManifestViewContainer",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestLanguage",

		CanonicalName: "ManifestLanguage",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestGrammar",

		CanonicalName: "ManifestGrammar",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestTheme",

		CanonicalName: "ManifestTheme",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestSection",

		CanonicalName: "ManifestSection",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceConfigurationKey",

		CanonicalName: "SourceConfigurationKey",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceView",

		CanonicalName: "SourceView",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceViewContainer",

		CanonicalName: "SourceViewContainer",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceContextKey",

		CanonicalName: "SourceContextKey",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceAPIProposal",

		CanonicalName: "SourceAPIProposal",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::SourceWorkbenchModule",

		CanonicalName: "SourceWorkbenchModule",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Facts::InputFacts",

		CanonicalName: "InputFacts",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ProfileLiveness",

		CanonicalName: "ProfileLiveness",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GraphFinding",

		CanonicalName: "GraphFinding",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GateDefinition",

		CanonicalName: "GateDefinition",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::InputDigest",

		CanonicalName: "InputDigest",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::Orphan",

		CanonicalName: "Orphan",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::PruneCandidate",

		CanonicalName: "PruneCandidate",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::Edge",

		CanonicalName: "Edge",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::CommandNode",

		CanonicalName: "CommandNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::MenuNode",

		CanonicalName: "MenuNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::KeybindingNode",

		CanonicalName: "KeybindingNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionPointNode",

		CanonicalName: "ExtensionPointNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ConfigurationNode",

		CanonicalName: "ConfigurationNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ViewNode",

		CanonicalName: "ViewNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ViewContainerNode",

		CanonicalName: "ViewContainerNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ContextKeyNode",

		CanonicalName: "ContextKeyNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::APIProposalNode",

		CanonicalName: "APIProposalNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ActivationEventNode",

		CanonicalName: "ActivationEventNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionDependencyNode",

		CanonicalName: "ExtensionDependencyNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::LanguageNode",

		CanonicalName: "LanguageNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GrammarNode",

		CanonicalName: "GrammarNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ThemeNode",

		CanonicalName: "ThemeNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionNode",

		CanonicalName: "ExtensionNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ModuleNode",

		CanonicalName: "ModuleNode",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::Counts",

		CanonicalName: "Counts",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::Graph",

		CanonicalName: "Graph",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Derive::Input",

		CanonicalName: "Input",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Derive::Domain",

		CanonicalName: "Domain",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::Decision",

		CanonicalName: "Decision",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::Summary",

		CanonicalName: "Summary",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::Output",

		CanonicalName: "Output",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Contribution::Struct",

		CanonicalName: "ProjectContribution",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Extraction::Struct",

		CanonicalName: "ProjectExtraction",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Registration::Struct",

		CanonicalName: "ProjectRegistration",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Define::Project::Row::Struct",

		CanonicalName: "ProjectRowRow",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Extract::Contract::Found::Struct",

		CanonicalName: "ContractFound",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Extract::Read::Extractor::Struct",

		CanonicalName: "ReadExtractorRow",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Project::Realization::Struct",

		CanonicalName: "ProjectRealization",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Project::Receipt::Struct",

		CanonicalName: "ProjectReceiptRow",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Extract::Request::Struct",

		CanonicalName: "ExtractRequestRow",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Cancellation::Struct",

		CanonicalName: "ProjectCancellation",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Operation::Struct",

		CanonicalName: "ProjectOperationRow",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Outcome::Struct",

		CanonicalName: "ProjectOutcomeRow",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Parameter::Struct",

		CanonicalName: "ProjectParameter",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Extract::Extractor::Struct",

		CanonicalName: "ExtractExtractorRowType",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Extract::Found::Struct",

		CanonicalName: "ExtractFoundRow",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Project::Receipt::Struct",

		CanonicalName: "ProjectReceiptRowType",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Project::Service::Struct",

		CanonicalName: "ProjectService",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Check::Report::Struct",

		CanonicalName: "CheckReportRow",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Check::Vocabulary::Struct",

		CanonicalName: "CheckVocabulary",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Claim::Struct",

		CanonicalName: "RecordClaim",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Statement_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Entry::Struct",

		CanonicalName: "RecordEntryRow",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Table::Extractor::Struct",

		CanonicalName: "TableExtractorRow",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Table::Struct",

		CanonicalName: "RecordTable",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Source::MainContext::Struct",

		CanonicalName: "SourceMainContext",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Source::Routes::Literals::Struct",

		CanonicalName: "RoutesLiterals",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Aliases::Collector",

		CanonicalName: "Collector",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Relay::RelayExtractor::Struct",

		CanonicalName: "RelayRelayExtractor",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Table::Struct",

		CanonicalName: "ExtractTable",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Alias::Struct",

		CanonicalName: "ProjectAlias",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Call::Struct",

		CanonicalName: "ProjectCall",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Event::Struct",

		CanonicalName: "ProjectEventRow",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Predicate::Struct",

		CanonicalName: "ProjectPredicateRow",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Relay::Struct",

		CanonicalName: "ProjectRelay",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Route::Struct",

		CanonicalName: "ProjectRoute",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Swallow::Struct",

		CanonicalName: "ProjectSwallow",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Tier::Struct",

		CanonicalName: "ProjectTier",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Route::Artefact",

		CanonicalName: "Artefact",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDiscard::Discard::Extract::Collector::Struct",

		CanonicalName: "ExtractCollector",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDiscard::Discard::Project::Record::Struct",

		CanonicalName: "ProjectRecordRow",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Allow::Struct",

		CanonicalName: "ManifestAllow",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Classification::Struct",

		CanonicalName: "ManifestClassification",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family::Struct",

		CanonicalName: "ManifestFamilyRow",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family_Manifest::Struct",

		CanonicalName: "ManifestFamily_Manifest",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Mapped::Struct",

		CanonicalName: "ManifestMapped",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Outputs::Struct",

		CanonicalName: "ManifestOutputs",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Pending::Struct",

		CanonicalName: "ManifestPending",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Family_Model::Struct",

		CanonicalName: "ModelFamily_Model",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Field_Model::Struct",

		CanonicalName: "ModelField_Model",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Kind::Enum",

		CanonicalName: "ModelItem_Kind",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Model::Struct",

		CanonicalName: "ModelItem_Model",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Mountain_Item::Struct",

		CanonicalName: "ModelMountain_Item",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Project::Struct",

		CanonicalName: "ModelProject",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Ts_Shape::Enum",

		CanonicalName: "ModelTs_Shape",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Variant_Model::Struct",

		CanonicalName: "ModelVariant_Model",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Parse::Macro_Wire_Variants::List",

		CanonicalName: "List",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Family::Struct",

		CanonicalName: "RawRaw_Family",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Field::Struct",

		CanonicalName: "RawRaw_Field",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Item::Struct",

		CanonicalName: "RawRaw_Item",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Type::Enum",

		CanonicalName: "RawRaw_Type",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Variant::Struct",

		CanonicalName: "RawRaw_Variant",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Serde_Info::Struct",

		CanonicalName: "RawSerde_Info",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Wire_Pair::Struct",

		CanonicalName: "RawWire_Pair",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Found::Struct",

		CanonicalName: "ContractFound",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Site::Enum",

		CanonicalName: "ContractSite",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Binding::Struct",

		CanonicalName: "ImportBinding",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Bindings::Struct",

		CanonicalName: "ImportBindings",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Export::Struct",

		CanonicalName: "ImportExport",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Exports::Struct",

		CanonicalName: "ImportExports",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Import::Struct",

		CanonicalName: "ImportImport",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Imports::Struct",

		CanonicalName: "ImportImports",

		OldPath: P356,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Kind::Enum",

		CanonicalName: "ImportKindEnum",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Probe::Struct",

		CanonicalName: "ImportProbe",

		OldPath: P358,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Reexport::Struct",

		CanonicalName: "ImportReexport",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Usage::Struct",

		CanonicalName: "ImportUsage",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Usage::Collector",

		CanonicalName: "Collector",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Attempt::and",

		CanonicalName: "and",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Extractor::Struct",

		CanonicalName: "ProjectionExtractor",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Pending::Struct",

		CanonicalName: "ProjectionPending",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::PendingParameter::Struct",

		CanonicalName: "ProjectionPendingParameter",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Refusal::Struct",

		CanonicalName: "ContractRefusal",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Scope::Struct",

		CanonicalName: "ContractScopeRow",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Parse::Visit::Trait",

		CanonicalName: "ParseVisit",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Diagnostic::Struct",

		CanonicalName: "ContractDiagnostic",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Fingerprint::Struct",

		CanonicalName: "ContractFingerprint",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::GeneratorIdentity::Struct",

		CanonicalName: "ContractGeneratorIdentity",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Module::Struct",

		CanonicalName: "ContractModule",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Projection::Struct",

		CanonicalName: "ContractProjection",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::SourceIdentity::Struct",

		CanonicalName: "ContractSourceIdentity",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Span::Struct",

		CanonicalName: "ContractSpan",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Arithmetic::Enum",

		CanonicalName: "ExpressionArithmetic",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Comparison::Enum",

		CanonicalName: "ExpressionComparison",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Expression::Enum",

		CanonicalName: "ExpressionExpression",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Instruction::Enum",

		CanonicalName: "ExpressionInstruction",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Intrinsic::Enum",

		CanonicalName: "ExpressionIntrinsic",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Expression::Logic::Enum",

		CanonicalName: "ExpressionLogic",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Field::Struct",

		CanonicalName: "ModelField",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Operation::Struct",

		CanonicalName: "ModelOperationRow",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::OperationKind::Enum",

		CanonicalName: "ModelOperationKind",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Parameter::Struct",

		CanonicalName: "ModelParameter",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::RecordField::Struct",

		CanonicalName: "ModelRecordField",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Service::Struct",

		CanonicalName: "ModelService",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Type::Struct",

		CanonicalName: "ProjectModelRow",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Variant::Struct",

		CanonicalName: "ModelVariant",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Compute::Artifacts",

		CanonicalName: "Artifacts",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Input",

		CanonicalName: "Input",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Output",

		CanonicalName: "Output",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::Domain",

		CanonicalName: "Domain",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::LanguageFeatureChannels::Collector",

		CanonicalName: "Collector",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Collector::Struct",

		CanonicalName: "RecordCollector",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Wires::Struct",

		CanonicalName: "RecordWires",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Call::Struct",

		CanonicalName: "ProjectCall",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Handler::Struct",

		CanonicalName: "ProjectHandlerRow",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingGroup::Struct",

		CanonicalName: "RowBindingGroup",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingRow::Struct",

		CanonicalName: "RowBindingRow",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KeyGroup::Struct",

		CanonicalName: "RowKeyGroup",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindGroup::Struct",

		CanonicalName: "RowKindGroup",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindRow::Struct",

		CanonicalName: "RowKindRow",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::LegacyGroup::Struct",

		CanonicalName: "RowLegacyGroup",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Derived::Struct::Struct",

		CanonicalName: "ProjectDerived",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Binding::Struct",

		CanonicalName: "PolicyBinding",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Kind::Struct",

		CanonicalName: "PolicyKindRow",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Struct::Struct",

		CanonicalName: "ProjectPolicy",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Proxy::Struct",

		CanonicalName: "ProtocolProxy",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Shape::Struct",

		CanonicalName: "ProtocolShapeRow",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Struct::Struct",

		CanonicalName: "ProjectProtocol",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Fact::Struct",

		CanonicalName: "RouteFact",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Struct::Struct",

		CanonicalName: "ProjectRoute",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Protocol::Struct::Struct",

		CanonicalName: "ReverseProtocolRow",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Call::Struct",

		CanonicalName: "SenderCall",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Found::Struct",

		CanonicalName: "SenderFound",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Patterns::Struct",

		CanonicalName: "SenderPatterns",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Entry::Struct",

		CanonicalName: "ProjectEntryRow",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Resolution::Struct",

		CanonicalName: "ProjectResolution",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Collect::Collect_Consts::RawCollector",

		CanonicalName: "RawCollector",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Collect::Collect_Tuples::RawCollector",

		CanonicalName: "RawCollector",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector::Struct",

		CanonicalName: "RustRustCollector",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix::Collect_Suffixes::LiteralCollector",

		CanonicalName: "LiteralCollector",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helper::Struct",

		CanonicalName: "HelperHelper",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helpers::HelperCollector",

		CanonicalName: "HelperCollector",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptCollector::Struct",

		CanonicalName: "ListenTypeScriptCollector",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor::Struct",

		CanonicalName: "ListenTypeScriptExtractor",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Channel::Struct",

		CanonicalName: "ProjectChannelRow",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Emit::Struct",

		CanonicalName: "ProjectEmit",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Listen::Struct",

		CanonicalName: "ProjectListen",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::RequestCollector::Struct::Struct",

		CanonicalName: "SkyChannelRequestCollector",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTrack::Track::Project::Domain::Struct",

		CanonicalName: "ProjectDomain",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Domain_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTrack::Track::Project::Predicate::Enum",

		CanonicalName: "ProjectPredicateEnum",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTrack::Track::Project::Selection::Struct",

		CanonicalName: "ProjectSelection",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::Handler::Struct",

		CanonicalName: "RecordHandlerRow",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::Protocol::Struct",

		CanonicalName: "RecordProtocol",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::RouteRow::Struct",

		CanonicalName: "RecordRouteRow",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Extract::Record::RPCRow::Struct",

		CanonicalName: "RecordRPCRow",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Struct",

		CanonicalName: "ProjectClassified",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::ClassifiedKind",

		CanonicalName: "ClassifiedKind",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Row",

		CanonicalName: "Row",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Model::Struct",

		CanonicalName: "ProjectModelRow",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeFields",

		CanonicalName: "EdgeFields",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeKind",

		CanonicalName: "EdgeKind",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::SurfaceGraph::EdgeRow",

		CanonicalName: "EdgeRow",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Check::Report",

		CanonicalName: "Report",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Ensure::Outcome",

		CanonicalName: "Outcome",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Ensure::Maintain_Runner",

		CanonicalName: "Maintain_Runner",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Prelude::Prelude",

		CanonicalName: "Prelude",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Report",

		CanonicalName: "Report",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Policy",

		CanonicalName: "Policy",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Options",

		CanonicalName: "Options",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Counters",

		CanonicalName: "Counters",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Record",

		CanonicalName: "Record",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Event",

		CanonicalName: "Event",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Command",

		CanonicalName: "Command",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Flight",

		CanonicalName: "Flight",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Flight_Key",

		CanonicalName: "Flight_Key",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Actor_Slot",

		CanonicalName: "Actor_Slot",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Cancel_Guard",

		CanonicalName: "Cancel_Guard",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Forward",

		CanonicalName: "Forward",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Session",

		CanonicalName: "Session",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Handle",

		CanonicalName: "Handle",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Read_Only::Guard",

		CanonicalName: "Guard",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::Strategy",

		CanonicalName: "Strategy",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::TierGate",

		CanonicalName: "TierGate",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::Policy",

		CanonicalName: "Policy",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureRow",

		CanonicalName: "FeatureRow",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CapabilityRow",

		CanonicalName: "CapabilityRow",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureDef",

		CanonicalName: "FeatureDef",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CapabilityDef",

		CanonicalName: "CapabilityDef",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::SnapshotFeature",

		CanonicalName: "SnapshotFeature",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::ConformanceHook",

		CanonicalName: "ConformanceHook",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureSnapshot",

		CanonicalName: "FeatureSnapshot",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::InvariantRow",

		CanonicalName: "InvariantRow",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::GapRow",

		CanonicalName: "GapRow",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CountsRow",

		CanonicalName: "CountsRow",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::Core",

		CanonicalName: "Core",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Registry::TierFeatureRow",

		CanonicalName: "TierFeatureRow",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureMatrix::Cargo::Manifest",

		CanonicalName: "Manifest",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureMatrix::Facts::Knowledge",

		CanonicalName: "Knowledge",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Cognitive",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Fixture::Environment::Cosmetic::Command_Collector::Struct",

		CanonicalName: "CosmeticCommand_Collector",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Fixture::Environment::Poison::Table::Poison::Struct",

		CanonicalName: "TablePoison",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Kind::Enum",

		CanonicalName: "FormatKindEnum",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Model::Report::Struct",

		CanonicalName: "ModelReportRow",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Outcome::Struct",

		CanonicalName: "FormatOutcomeRow",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Rule::Blank::Rust::Support::Scan::Mid::Struct",

		CanonicalName: "ScanMid",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Rule::Keys::Collector::Struct",

		CanonicalName: "KeysCollector",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Skip::Decision",

		CanonicalName: "Decision",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Skip::Ticket",

		CanonicalName: "Ticket",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Codegen::Engine::Emit::Struct::Struct",

		CanonicalName: "EngineEmit",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Codegen::Output::Eliminated::Stage::Contract::Struct",

		CanonicalName: "StageContract",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Check::Report",

		CanonicalName: "Report",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Ensure::Outcome",

		CanonicalName: "Outcome",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Ensure::Ensure_Guard",

		CanonicalName: "Ensure_Guard",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Read_Only::Guard",

		CanonicalName: "Guard",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Runner",

		CanonicalName: "Runner",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Facts::Direct",

		CanonicalName: "Direct",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Digest::Session",

		CanonicalName: "Session",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Merkle::Digest_Row",

		CanonicalName: "Digest_Row",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Merkle::Node_Memo",

		CanonicalName: "Node_Memo",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Model::Digest_Row::Struct",

		CanonicalName: "ModelDigest_RowRow",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Model::Entry::Struct",

		CanonicalName: "ModelEntryRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Provenance::Model::Manifest::Struct",

		CanonicalName: "ModelManifest",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Runtime::Error::Enum",

		CanonicalName: "RuntimeErrorEnum",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Runtime::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::TypeCheck::Report",

		CanonicalName: "Report",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::TypeCheck::Diagnostic",

		CanonicalName: "Diagnostic",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Validate::CheckRow",

		CanonicalName: "CheckRow",

		OldPath: P469,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Owner",

		CanonicalName: "Owner",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Ledger_Finding",

		CanonicalName: "Ledger_Finding",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Section",

		CanonicalName: "Section",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Ledger_Row",

		CanonicalName: "Ledger_Row",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Generator",

		CanonicalName: "Generator",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Derivation",

		CanonicalName: "Derivation",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Extra_Artifact",

		CanonicalName: "Extra_Artifact",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Input_Kind",

		CanonicalName: "Input_Kind",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::Input_Declaration",

		CanonicalName: "Input_Declaration",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::CLI_Kind",

		CanonicalName: "CLI_Kind",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::CLI_Verb",

		CanonicalName: "CLI_Verb",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Closed::ClosedDecl::Struct",

		CanonicalName: "ClosedClosedDecl",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Closed::Expand::Action",

		CanonicalName: "Action",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Closed::Expand::Form",

		CanonicalName: "Form",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Closed::FormClass::Struct",

		CanonicalName: "ClosedFormClass",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Template::TemplateDecl::Struct",

		CanonicalName: "TemplateTemplateDecl",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Tree::Contract::ModuleTreeDecl::Struct",

		CanonicalName: "ContractModuleTreeDecl",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grammar::Tree::Contract::TreeDirectory::Struct",

		CanonicalName: "ContractTreeDirectory",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Set::Mode",

		CanonicalName: "Mode",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Set::Struct",

		CanonicalName: "IconSet",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Set::Report",

		CanonicalName: "Report",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::SVG::Recipe",

		CanonicalName: "Recipe",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Variant::Enum",

		CanonicalName: "IconVariant",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Workbench::Theme",

		CanonicalName: "Theme",

		OldPath: P480,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Declared::Kind",

		CanonicalName: "Kind",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Declared::Input",

		CanonicalName: "Input",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Read::JSON::Rows_Reader",

		CanonicalName: "Rows_Reader",

		OldPath: P482,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Ledger::Struct",

		CanonicalName: "DocumentLedger",

		OldPath: P483,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::ModuleTree::Struct",

		CanonicalName: "DocumentModuleTree",

		OldPath: P484,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Source::Struct",

		CanonicalName: "DocumentSourceRow",

		OldPath: P485,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Candidate::Struct",

		CanonicalName: "StateCandidate",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Completed::Struct",

		CanonicalName: "StateCompleted",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Counts::Struct",

		CanonicalName: "StateCountsRow",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Flight::Struct",

		CanonicalName: "StateFlight",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Row::Struct",

		CanonicalName: "StateRowRow",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::StateRow::Struct",

		CanonicalName: "StateStateRowRow",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Transition::Struct",

		CanonicalName: "StateTransition",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Verification::Struct",

		CanonicalName: "StateVerification",

		OldPath: P493,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestProxyRow::Struct",

		CanonicalName: "TableRestProxyRow",

		OldPath: P494,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestSurfaceRow::Struct",

		CanonicalName: "TableRestSurfaceRow",

		OldPath: P495,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P496,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		OldPath: P498,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Client::Struct",

		CanonicalName: "RecordClient",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::ConsumerProjection::Struct",

		CanonicalName: "RecordConsumerProjection",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Context::Struct",

		CanonicalName: "RecordContextRow",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Observation::Struct",

		CanonicalName: "RecordObservation",

		OldPath: P502,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Offer::Struct",

		CanonicalName: "RecordOffer",

		OldPath: P503,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Reply::Enum",

		CanonicalName: "RecordReply",

		OldPath: P504,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Request::Enum",

		CanonicalName: "RecordRequestEnum",

		OldPath: P505,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Database::Type",

		CanonicalName: "KnowledgeDatabase",

		OldPath: P506,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Reader::Type",

		CanonicalName: "KnowledgeReader",

		OldPath: P507,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::ReadOnly::Type",

		CanonicalName: "KnowledgeReadOnly",

		OldPath: P508,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Artefact::Type",

		CanonicalName: "RecordArtefact",

		OldPath: P509,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Clock::Type",

		CanonicalName: "RecordClock",

		OldPath: P510,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Metadata::Type",

		CanonicalName: "RecordMetadata",

		OldPath: P511,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Receipt::Type",

		CanonicalName: "RecordReceipt",

		OldPath: P512,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Reconciliation::Type",

		CanonicalName: "RecordReconciliation",

		OldPath: P513,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Scope::Enum",

		CanonicalName: "KnowledgeScopeEnum",

		OldPath: P514,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Dispatch::Outcome::Struct",

		CanonicalName: "DispatchOutcomeRow",

		OldPath: P515,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Duplicate::Group::Struct",

		CanonicalName: "DuplicateGroup",

		OldPath: P516,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Reconcile::Verdict::Enum",

		CanonicalName: "ReconcileVerdictEnum",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Round::Outcome::Struct",

		CanonicalName: "RoundOutcomeRow",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::ManifestLanguage",

		CanonicalName: "ManifestLanguage",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::ManifestExtension",

		CanonicalName: "ManifestExtension",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::ContributionFact",

		CanonicalName: "ContributionFact",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::SupplementalLanguage",

		CanonicalName: "SupplementalLanguage",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::SupplementalAlias",

		CanonicalName: "SupplementalAlias",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::Supplemental",

		CanonicalName: "Supplemental",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Facts::InputFacts",

		CanonicalName: "InputFacts",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::InputDigest",

		CanonicalName: "InputDigest",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::ExtensionRow",

		CanonicalName: "ExtensionRow",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::FilenameRow",

		CanonicalName: "FilenameRow",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::PatternRow",

		CanonicalName: "PatternRow",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::AliasRow",

		CanonicalName: "AliasRow",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::Counts",

		CanonicalName: "Counts",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::Output",

		CanonicalName: "Output",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "MaintainDeclaration::Uses::Use_ast_grep::sealed::Brand",

		CanonicalName: "Brand",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "MaintainDeclaration::Uses::Use_ast_grep::Token",

		CanonicalName: "Token",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Cargo::Entry::Struct",

		CanonicalName: "CargoEntryRow",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Cargo::File::Struct",

		CanonicalName: "CargoFile",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Kind::Enum",

		CanonicalName: "ManifestKindEnum",

		OldPath: P524,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Struct",

		CanonicalName: "ManifestManifest",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::NPM::Entry::Struct",

		CanonicalName: "NPMEntryRow",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::NPM::File::Struct",

		CanonicalName: "NPMFileRow",

		OldPath: P527,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Catalog",

		CanonicalName: "Catalog",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::IconEntry",

		CanonicalName: "IconEntry",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Dimensions",

		CanonicalName: "Dimensions",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Preset",

		CanonicalName: "Preset",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Profile",

		CanonicalName: "Profile",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Flavor",

		CanonicalName: "Flavor",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::Shell",

		CanonicalName: "Shell",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Pages::Page",

		CanonicalName: "Page",

		OldPath: P529,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Pages::Kind",

		CanonicalName: "Kind",

		OldPath: P529,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Module::Node::Enum",

		CanonicalName: "ModuleNode",

		OldPath: P530,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Module::Sheet::Struct",

		CanonicalName: "ModuleSheet",

		OldPath: P531,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Origin::Git::Struct",

		CanonicalName: "OriginGit",

		OldPath: P532,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Origin::Source::Trait",

		CanonicalName: "OriginSourceTrait",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Origin::Working::Struct",

		CanonicalName: "OriginWorking",

		OldPath: P534,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Coverage::Enum",

		CanonicalName: "RecordCoverageEnum",

		OldPath: P535,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Declaration::Struct",

		CanonicalName: "RecordDeclaration",

		OldPath: P536,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Evidence::Struct",

		CanonicalName: "RecordEvidence",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Kind::Enum",

		CanonicalName: "RecordKindEnum",

		OldPath: P538,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Member::Struct",

		CanonicalName: "RecordMember",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::MemberKind::Enum",

		CanonicalName: "RecordMemberKind",

		OldPath: P540,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Parameter::Struct",

		CanonicalName: "RecordParameter",

		OldPath: P541,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Report::Struct",

		CanonicalName: "RecordReportRow",

		OldPath: P542,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Corpus::Struct",

		CanonicalName: "ScanCorpus",

		OldPath: P543,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Import::Struct",

		CanonicalName: "ScanImport",

		OldPath: P544,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Proxy::Struct",

		CanonicalName: "ScanProxy",

		OldPath: P545,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Skip::Struct",

		CanonicalName: "ScanSkip",

		OldPath: P546,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::Dimension",

		CanonicalName: "Dimension",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::Source",

		CanonicalName: "Source",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::OTLP_Point",

		CanonicalName: "OTLP_Point",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::Extract",

		CanonicalName: "Extract",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::Benchmark",

		CanonicalName: "Benchmark",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::Kind",

		CanonicalName: "Kind",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::Why_Row",

		CanonicalName: "Why_Row",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::Row",

		CanonicalName: "Row",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::Collector",

		CanonicalName: "Collector",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Fault::Enum",

		CanonicalName: "PlanFaultEnum",

		OldPath: P549,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Input::Struct",

		CanonicalName: "PlanInputRow",

		OldPath: P550,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Selection::Struct",

		CanonicalName: "PlanSelection",

		OldPath: P551,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Type::Struct",

		CanonicalName: "PlanPlanRow",

		OldPath: P552,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Demand::Struct",

		CanonicalName: "ContractDemand",

		OldPath: P553,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Reply::Struct",

		CanonicalName: "ContractReply",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Request::Struct",

		CanonicalName: "ContractRequestRow",

		OldPath: P555,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		OldPath: P556,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Evaluation::Lowered::Enum",

		CanonicalName: "EvaluationLowered",

		OldPath: P557,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Evaluation::SourceInput::Struct",

		CanonicalName: "EvaluationSourceInput",

		OldPath: P558,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Session::Struct",

		CanonicalName: "DemandSession",

		OldPath: P559,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Exchange::Artifact::ConsumerRequire::Struct",

		CanonicalName: "ArtifactConsumerRequire",

		OldPath: P560,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Exchange::Record::Reconciled::Struct",

		CanonicalName: "RecordReconciled",

		OldPath: P561,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Input::Struct",

		CanonicalName: "QueryInputRow",

		OldPath: P562,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Receipt::Fault::Enum",

		CanonicalName: "ReceiptFaultEnum",

		OldPath: P563,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Receipt::Observed::Struct",

		CanonicalName: "ReceiptObserved",

		OldPath: P564,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Receipt::Type::Struct",

		CanonicalName: "ReceiptReceipt",

		OldPath: P565,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reconcile::Delta::Struct",

		CanonicalName: "ReconcileDelta",

		OldPath: P566,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reconcile::Fault::Enum",

		CanonicalName: "ReconcileFaultEnum",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Release::Struct",

		CanonicalName: "ReleaseRelease",

		OldPath: P568,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Release::Member::Struct",

		CanonicalName: "ReleaseMember",

		OldPath: P569,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Document::Struct",

		CanonicalName: "ModelDocument",

		OldPath: P570,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Outcome::Struct",

		CanonicalName: "ModelOutcomeRow",

		OldPath: P571,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Section::Struct",

		CanonicalName: "ModelSection",

		OldPath: P572,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Submodule::Struct",

		CanonicalName: "DeclareSubmodule",

		OldPath: P573,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Sync::Init::Counts::Struct",

		CanonicalName: "InitCountsRow",

		OldPath: P574,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Struct",

		CanonicalName: "RepositoryRepository",

		OldPath: P575,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Repository_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::Command::Verb::Enum",

		CanonicalName: "CommandVerbEnum",

		OldPath: P576,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::State::Change::Kind::Enum",

		CanonicalName: "ChangeKindEnum",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::State::Change::Struct",

		CanonicalName: "StateChange",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::State::Report::Struct",

		CanonicalName: "StateReportRow",

		OldPath: P578,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Upkeep::Mirror::Rebase::Model::Distance::Struct",

		CanonicalName: "ModelDistance",

		OldPath: P579,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Upkeep::Settings::Setting::Model::Call::Struct",

		CanonicalName: "ModelCall",

		OldPath: P580,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Candidate::Struct",

		CanonicalName: "ResolveCandidate",

		OldPath: P581,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Fact::Struct",

		CanonicalName: "ResolveFact",

		OldPath: P582,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Fault::Enum",

		CanonicalName: "ResolveFaultEnum",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Resolution::Struct",

		CanonicalName: "ResolveResolution",

		OldPath: P584,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Service::Struct",

		CanonicalName: "ResolveService",

		OldPath: P585,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunArgument::Struct",

		CanonicalName: "RunArgumentRunArgument",

		OldPath: P586,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunConfig::Struct",

		CanonicalName: "RunConfiguration",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunError::Enum",

		CanonicalName: "RunErrorRunError",

		OldPath: P588,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunError::Result::Type",

		CanonicalName: "RunErrorResultType",

		OldPath: P588,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunProfileModel::Config::Struct",

		CanonicalName: "RunProfileModelConfiguration",

		OldPath: P589,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunProfileModel::Entry::Struct",

		CanonicalName: "RunProfileModelEntryRow",

		OldPath: P590,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Output::Struct",

		CanonicalName: "CommandOutputRow",

		OldPath: P591,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::Action",

		CanonicalName: "Action",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::Struct",

		CanonicalName: "SuperviseDecisionRow",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Policy::Struct",

		CanonicalName: "SupervisePolicy",

		OldPath: P593,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Guard",

		CanonicalName: "Guard",

		OldPath: P594,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Entry::Struct",

		CanonicalName: "WalkEntryRow",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Found::Struct",

		CanonicalName: "WalkFound",

		OldPath: P596,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Shared::Struct",

		CanonicalName: "WalkShared",

		OldPath: P597,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Working::Struct",

		CanonicalName: "WalkWorking",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunWatcher::Handle::Struct",

		CanonicalName: "RunWatcherHandle",

		OldPath: P599,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunWatcher::Generation",

		CanonicalName: "Generation",

		OldPath: P600,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunWatcher::Attachment",

		CanonicalName: "Attachment",

		OldPath: P600,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunWatcher::Snapshot::Map",

		CanonicalName: "Map",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "RunWatcher::Stamp::Struct",

		CanonicalName: "RunWatcherStamp",

		OldPath: P602,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Target",

		CanonicalName: "Target",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Console_Entry",

		CanonicalName: "Console_Entry",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Exception_Entry",

		CanonicalName: "Exception_Entry",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Log_Entry",

		CanonicalName: "Log_Entry",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Events",

		CanonicalName: "Events",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Evaluation",

		CanonicalName: "Evaluation",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Stream_Type",

		CanonicalName: "Stream_Type",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Client",

		CanonicalName: "Client",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::HTTP::Fetched",

		CanonicalName: "Fetched",

		OldPath: P604,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Packaged::Request",

		CanonicalName: "Request",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Packaged::Launched",

		CanonicalName: "Launched",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Process::Completed",

		CanonicalName: "Completed",

		OldPath: P606,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Process::Owned",

		CanonicalName: "Owned",

		OldPath: P606,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::REPL::Reply",

		CanonicalName: "Reply",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::REPL::Client",

		CanonicalName: "Client",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Assertion",

		CanonicalName: "Assertion",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Statement",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Evidence",

		CanonicalName: "Evidence",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Outcome_Summary",

		CanonicalName: "Outcome_Summary",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Outcome",

		CanonicalName: "Outcome",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Selector",

		CanonicalName: "Selector",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Cache::Payload",

		CanonicalName: "Payload",

		OldPath: P609,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Cache::Verdict",

		CanonicalName: "Verdict",

		OldPath: P609,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Conformance::Invariant",

		CanonicalName: "Invariant",

		OldPath: P610,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Extension::Snapshot_Guard",

		CanonicalName: "Snapshot_Guard",

		OldPath: P611,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Extension::Staged",

		CanonicalName: "Staged",

		OldPath: P611,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Git::Options",

		CanonicalName: "Options",

		OldPath: P612,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Git::Repository",

		CanonicalName: "Repository",

		OldPath: P612,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Repository",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Options",

		CanonicalName: "Options",

		OldPath: P613,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Workspace",

		CanonicalName: "Workspace",

		OldPath: P613,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Lease",

		CanonicalName: "Lease",

		OldPath: P613,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::Activation",

		CanonicalName: "Activation",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::Counts",

		CanonicalName: "Counts",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::Whole_Counts",

		CanonicalName: "Whole_Counts",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::Analysis",

		CanonicalName: "Analysis",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Header::Header",

		CanonicalName: "Header",

		OldPath: P615,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Options",

		CanonicalName: "Options",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Environment",

		CanonicalName: "Environment",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_Candidate",

		CanonicalName: "Cocoon_Candidate",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_Init",

		CanonicalName: "Cocoon_Init",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Pointer",

		CanonicalName: "Pointer",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Header_Value",

		CanonicalName: "Header_Value",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Log_Entry",

		CanonicalName: "Log_Entry",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Located",

		CanonicalName: "Located",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Start",

		CanonicalName: "Start",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Activation_Event",

		CanonicalName: "Activation_Event",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Failed_Activation",

		CanonicalName: "Failed_Activation",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Provider_Failure",

		CanonicalName: "Provider_Failure",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Duplicate_Registration",

		CanonicalName: "Duplicate_Registration",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Proposal_Violation",

		CanonicalName: "Proposal_Violation",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Error_Line",

		CanonicalName: "Error_Line",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Segment",

		CanonicalName: "Segment",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Slice::Slice",

		CanonicalName: "Slice",

		OldPath: P618,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Summary",

		CanonicalName: "Summary",

		OldPath: P619,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::Status",

		CanonicalName: "Status",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::Action",

		CanonicalName: "Action",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::Step",

		CanonicalName: "Step",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::Definition",

		CanonicalName: "Definition",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::Request",

		CanonicalName: "Request",

		OldPath: P621,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::Gate",

		CanonicalName: "Gate",

		OldPath: P621,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Profile",

		CanonicalName: "Profile",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Ports",

		CanonicalName: "Ports",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::Gate",

		CanonicalName: "Gate",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Options",

		CanonicalName: "Options",

		OldPath: P623,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Markdown::Entry",

		CanonicalName: "Entry",

		OldPath: P624,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Markdown::Document",

		CanonicalName: "Document",

		OldPath: P624,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Summary",

		CanonicalName: "Summary",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Verdict",

		CanonicalName: "Verdict",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Step_Result",

		CanonicalName: "Step_Result",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Scenario_Reference",

		CanonicalName: "Scenario_Reference",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Report",

		CanonicalName: "Report",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::Outcome",

		CanonicalName: "Outcome",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::Context",

		CanonicalName: "Context",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::State",

		CanonicalName: "State",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::Run_Result",

		CanonicalName: "Run_Result",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::MapPath::Base",

		CanonicalName: "Base",

		OldPath: P627,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::MapPath::Candidate",

		CanonicalName: "Candidate",

		OldPath: P627,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::ParseArgument::Options",

		CanonicalName: "Options",

		OldPath: P628,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::Request::Request",

		CanonicalName: "Request",

		OldPath: P629,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Analysis::Struct",

		CanonicalName: "ServiceGraphAnalysis",

		OldPath: P630,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Bag::Struct",

		CanonicalName: "ServiceGraphBag",

		OldPath: P631,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::FieldInfo",

		CanonicalName: "FieldInfo",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::Parsed_Source",

		CanonicalName: "Parsed_Source",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::FieldCollector",

		CanonicalName: "FieldCollector",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::TauriAnalysis",

		CanonicalName: "TauriAnalysis",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::BuildTauriStateGraph::LetFinder",

		CanonicalName: "LetFinder",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Derive::Input",

		CanonicalName: "Input",

		OldPath: P633,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::DisabledImpactEntry::Struct",

		CanonicalName: "ServiceGraphDisabledImpactEntry",

		OldPath: P634,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Graph::Struct",

		CanonicalName: "ServiceGraphGraphRow",

		OldPath: P635,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Graph_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Resolution",

		CanonicalName: "Resolution",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Service",

		CanonicalName: "Service",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Consumer",

		CanonicalName: "Consumer",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::ImportBinding",

		CanonicalName: "ImportBinding",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Call",

		CanonicalName: "Call",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::CollectionCall",

		CanonicalName: "CollectionCall",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Registration",

		CanonicalName: "Registration",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Unresolved",

		CanonicalName: "Unresolved",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Dynamic",

		CanonicalName: "Dynamic",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::UnusedRegistration",

		CanonicalName: "UnusedRegistration",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::UnusedService",

		CanonicalName: "UnusedService",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DynamicOnlyService",

		CanonicalName: "DynamicOnlyService",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateModule",

		CanonicalName: "DuplicateModule",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Duplicate",

		CanonicalName: "Duplicate",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::MultiRegistrant",

		CanonicalName: "MultiRegistrant",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Exposed",

		CanonicalName: "Exposed",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::TauriProvider",

		CanonicalName: "TauriProvider",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::MissingProvider",

		CanonicalName: "MissingProvider",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Options::Struct",

		CanonicalName: "ServiceGraphOptionsRow",

		OldPath: P637,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseAccessorBagKeys::Collector",

		CanonicalName: "Collector",

		OldPath: P638,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseAccessorResolves::Collector",

		CanonicalName: "Collector",

		OldPath: P639,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseFile::Parsed",

		CanonicalName: "Parsed",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseFile::Collector",

		CanonicalName: "Collector",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseManageCalls::Collector",

		CanonicalName: "Collector",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseRustAliases::Collector",

		CanonicalName: "Collector",

		OldPath: P642,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseRustTypeNames::Collector",

		CanonicalName: "Collector",

		OldPath: P643,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseStateConsumers::Collector",

		CanonicalName: "Collector",

		OldPath: P644,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Profile::Struct",

		CanonicalName: "ServiceGraphProfile",

		OldPath: P645,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ProfileResult::PruneCandidate",

		CanonicalName: "PruneCandidate",

		OldPath: P646,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ProfileResult::Struct",

		CanonicalName: "ServiceGraphProfileResult",

		OldPath: P646,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ReadBagReaders::Collector",

		CanonicalName: "Collector",

		OldPath: P647,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Resolver::Struct",

		CanonicalName: "ServiceGraphResolver",

		OldPath: P648,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Result::Struct",

		CanonicalName: "ServiceGraphResultRow",

		OldPath: P649,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::RustSource::Struct",

		CanonicalName: "ServiceGraphRustSource",

		OldPath: P650,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::FactsSummary",

		CanonicalName: "FactsSummary",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::WorkbenchSummary",

		CanonicalName: "WorkbenchSummary",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::BagSummary",

		CanonicalName: "BagSummary",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::TauriSummary",

		CanonicalName: "TauriSummary",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::Struct",

		CanonicalName: "ServiceGraphSummaryRow",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Tauri::Struct",

		CanonicalName: "ServiceGraphTauri",

		OldPath: P652,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Input",

		CanonicalName: "Input",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::ServiceUpstream",

		CanonicalName: "ServiceUpstream",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::ServiceFact",

		CanonicalName: "ServiceFact",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::GateFact",

		CanonicalName: "GateFact",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Projection",

		CanonicalName: "Projection",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::CocoonOwnership",

		CanonicalName: "CocoonOwnership",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Mirror",

		CanonicalName: "Mirror",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DomMirror",

		CanonicalName: "DomMirror",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::AdapterPolicyFile",

		CanonicalName: "AdapterPolicyFile",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::AdapterFamilyPolicy",

		CanonicalName: "AdapterFamilyPolicy",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::AdapterChannelPolicy",

		CanonicalName: "AdapterChannelPolicy",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::AdapterPolicy",

		CanonicalName: "AdapterPolicy",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::RemovedSymbol",

		CanonicalName: "RemovedSymbol",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::InstallSite",

		CanonicalName: "InstallSite",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DomainRow",

		CanonicalName: "DomainRow",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DerivedFrom",

		CanonicalName: "DerivedFrom",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Summary",

		CanonicalName: "Summary",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Output",

		CanonicalName: "Output",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::Domain",

		CanonicalName: "Domain",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TelemetryStack::Verb::Enum",

		CanonicalName: "TelemetryStackVerbEnum",

		OldPath: P654,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TemplateCore::Model::Struct",

		CanonicalName: "TemplateCoreModelRow",

		OldPath: P655,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TemplateCore::TsconfigCheck::Model::Struct",

		CanonicalName: "TsconfigCheckModelRow",

		OldPath: P656,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::CertificateSchema::Leaf",

		CanonicalName: "Leaf",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::CertificateSchema::Upper",

		CanonicalName: "Upper",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::DispatchRoutes::Support::Collector::Struct",

		CanonicalName: "SupportCollectorRow",

		OldPath: P658,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::DispatchRoutes::Support::Extracted::Struct",

		CanonicalName: "SupportExtracted",

		OldPath: P659,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Export::Support::Environment::Struct",

		CanonicalName: "SupportEnvironment",

		OldPath: P660,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::GenerationEffect::Support::Echo::Struct",

		CanonicalName: "SupportEchoRow",

		OldPath: P661,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::GenerationEffect::Support::Scratch::Struct",

		CanonicalName: "SupportScratch",

		OldPath: P662,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Case::Struct",

		CanonicalName: "SupportCaseRow",

		OldPath: P663,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Contract::Struct",

		CanonicalName: "SupportContractRow",

		OldPath: P664,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Key::Struct",

		CanonicalName: "SupportKeyRow",

		OldPath: P665,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Recorded::Struct",

		CanonicalName: "SupportRecorded",

		OldPath: P666,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Text::Struct",

		CanonicalName: "SupportTextRow",

		OldPath: P667,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Contract::Support::Vector::Struct",

		CanonicalName: "SupportVectorRow",

		OldPath: P668,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Derivation::Support::Case::Struct",

		CanonicalName: "SupportCaseRowType",

		OldPath: P669,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Identity::Derivation::Support::Vector::Struct",

		CanonicalName: "SupportVectorRowType",

		OldPath: P670,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Static::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		OldPath: P671,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::TypeScript::Support::Echo::Struct",

		CanonicalName: "SupportEchoRowType",

		OldPath: P672,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::TypeScriptValidation::Support::Checked::Struct",

		CanonicalName: "SupportChecked",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Validate::LocalStyle",

		CanonicalName: "LocalStyle",

		OldPath: P674,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GapRegister::GapRow",

		CanonicalName: "GapRow",

		OldPath: P675,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GapRegister::Row",

		CanonicalName: "Row",

		OldPath: P675,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::TableRow",

		CanonicalName: "TableRow",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Table",

		CanonicalName: "Table",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GroupRow",

		CanonicalName: "GroupRow",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Group",

		CanonicalName: "Group",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::GroupCounts",

		CanonicalName: "GroupCounts",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::CoverageMatrix::Evaluation",

		CanonicalName: "Evaluation",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::PackageRow",

		CanonicalName: "PackageRow",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LocaleRow",

		CanonicalName: "LocaleRow",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LabelRow",

		CanonicalName: "LabelRow",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputFile",

		CanonicalName: "OutputFile",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::Output",

		CanonicalName: "Output",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::Locale_Visitor",

		CanonicalName: "Locale_Visitor",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Scope",

		CanonicalName: "Scope",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Options",

		CanonicalName: "Options",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Candidate",

		CanonicalName: "Candidate",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::SectionReport",

		CanonicalName: "SectionReport",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Report",

		CanonicalName: "Report",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Build_Gc_Mode",

		CanonicalName: "Build_Gc_Mode",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::Session",

		CanonicalName: "Session",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::TauriConfig::Configs",

		CanonicalName: "Configs",

		OldPath: P679,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Transfer::File::Struct",

		CanonicalName: "TransferFile",

		OldPath: P680,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Transfer::Struct",

		CanonicalName: "TransferTransfer",

		OldPath: P681,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Options::Struct",

		CanonicalName: "ValidateModelOptionsRow",

		OldPath: P682,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Define_Row",

		CanonicalName: "Define_Row",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Generate_Entry",

		CanonicalName: "Generate_Entry",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Generate_Handler",

		CanonicalName: "Generate_Handler",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Kind",

		CanonicalName: "Environment_Kind",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Access",

		CanonicalName: "Environment_Access",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Ts_Hit",

		CanonicalName: "Runtime_Ts_Hit",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Pick",

		CanonicalName: "Tier_Pick",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Resolve_Flags",

		CanonicalName: "Resolve_Flags",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Sky_Define_Flags",

		CanonicalName: "Sky_Define_Flags",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Sky_Baked_Flags",

		CanonicalName: "Sky_Baked_Flags",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Handler_Visitor",

		CanonicalName: "Handler_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Language_Arms_Visitor",

		CanonicalName: "Language_Arms_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Define_Table_Visitor",

		CanonicalName: "Define_Table_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Environment_Visitor",

		CanonicalName: "Environment_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Process_Environment_Visitor",

		CanonicalName: "Process_Environment_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Land_Tiers_Visitor",

		CanonicalName: "Land_Tiers_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Ts_Visitor",

		CanonicalName: "Runtime_Ts_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Unions_Visitor",

		CanonicalName: "Tier_Unions_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Tier_Defaults_Visitor",

		CanonicalName: "Tier_Defaults_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Channel_Route_Visitor",

		CanonicalName: "Channel_Route_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Resolve_Visitor",

		CanonicalName: "Resolve_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Define_Block_Visitor",

		CanonicalName: "Define_Block_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Define_Block_Finder",

		CanonicalName: "Define_Block_Finder",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Shim_Fallback_Visitor",

		CanonicalName: "Shim_Fallback_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Baked_Visitor",

		CanonicalName: "Baked_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Rust_Hit",

		CanonicalName: "Runtime_Rust_Hit",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Runtime_Rust_Visitor",

		CanonicalName: "Runtime_Rust_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Local_Binding_Visitor",

		CanonicalName: "Local_Binding_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Parse::Tauri_Plugin_Visitor",

		CanonicalName: "Tauri_Plugin_Visitor",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::Level",

		CanonicalName: "Level",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::Result",

		CanonicalName: "Result",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::Counts",

		CanonicalName: "Counts",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::Report",

		CanonicalName: "Report",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Repository::Walk_Options",

		CanonicalName: "Walk_Options",

		OldPath: P685,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Repository",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Repository::Diff",

		CanonicalName: "Diff",

		OldPath: P685,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Invariant_Kind",

		CanonicalName: "Invariant_Kind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Kind",

		CanonicalName: "Gate_Kind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Reference",

		CanonicalName: "Gate_Reference",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_Input",

		CanonicalName: "Gate_Input",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Test_Reference",

		CanonicalName: "Test_Reference",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Control_Kind",

		CanonicalName: "Control_Kind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Negative_Control",

		CanonicalName: "Negative_Control",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Evidence_Reference",

		CanonicalName: "Evidence_Reference",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Probe_Reference",

		CanonicalName: "Probe_Reference",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Row",

		CanonicalName: "Row",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Coverage",

		CanonicalName: "Coverage",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Finding_Kind",

		CanonicalName: "Finding_Kind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gap",

		CanonicalName: "Gap",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Matrix",

		CanonicalName: "Matrix",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Verify::Fault::Enum",

		CanonicalName: "VerifyFaultEnum",

		OldPath: P687,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Verify::Replay::Divergence::Struct",

		CanonicalName: "ReplayDivergence",

		OldPath: P688,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Verify::Replay::Report::Struct",

		CanonicalName: "ReplayReportRow",

		OldPath: P689,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Domain::Domain",

		CanonicalName: "Domain",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Domain::Input",

		CanonicalName: "Input",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Package",

		CanonicalName: "Package",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Export_Rule",

		CanonicalName: "Export_Rule",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Package_Dependency",

		CanonicalName: "Package_Dependency",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::External_Pin",

		CanonicalName: "External_Pin",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Tsconfig_Path",

		CanonicalName: "Tsconfig_Path",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Source_Alias",

		CanonicalName: "Source_Alias",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Crate",

		CanonicalName: "Crate",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Workspace_Dependency",

		CanonicalName: "Workspace_Dependency",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Crate_Edge",

		CanonicalName: "Crate_Edge",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Finding",

		CanonicalName: "Finding",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Model::Map",

		CanonicalName: "Map",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Package_Spec",

		CanonicalName: "Package_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Export_Spec",

		CanonicalName: "Export_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Dependency_Spec",

		CanonicalName: "Dependency_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Pin_Spec",

		CanonicalName: "Pin_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Tsconfig_Spec",

		CanonicalName: "Tsconfig_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "WorkspaceTopology::Owner::Alias_Block_Spec",

		CanonicalName: "Alias_Block_Spec",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Crate_Pin::Section",

		CanonicalName: "Section",

		OldPath: P693,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Crate_Pin::Struct",

		CanonicalName: "CratePin",

		OldPath: P693,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Section"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Drift::Severity",

		CanonicalName: "Severity",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Drift::Finding",

		CanonicalName: "Finding",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &["Severity"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Drift::Summary",

		CanonicalName: "Summary",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &["Finding"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Extension::Struct",

		CanonicalName: "DependencyExtension",

		OldPath: P695,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Gitlink::Struct",

		CanonicalName: "DependencyGitlink",

		OldPath: P696,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Manifest::Struct",

		CanonicalName: "DependencyManifest",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[
			"CratePin",
			"DependencyExtension",
			"DependencyGitlink",
			"DependencyPackageManager",
			"DependencyUpstream",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Package_Manager::Override",

		CanonicalName: "Override",

		OldPath: P698,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Package_Manager::Package_Extension",

		CanonicalName: "Package_Extension",

		OldPath: P698,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Package_Manager::Struct",

		CanonicalName: "DependencyPackageManager",

		OldPath: P698,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Override", "Package_Extension"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Cargo",

		CanonicalName: "Cargo",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Package",

		CanonicalName: "Package",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Pnpm_Override",

		CanonicalName: "Pnpm_Override",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Pnpm_Extension",

		CanonicalName: "Pnpm_Extension",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Pnpm",

		CanonicalName: "Pnpm",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Product_Extension",

		CanonicalName: "Product_Extension",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Product",

		CanonicalName: "Product",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Gitlink",

		CanonicalName: "Gitlink",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Gitlinks",

		CanonicalName: "Gitlinks",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &["Gitlink"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Upstream",

		CanonicalName: "Upstream",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Project::Struct",

		CanonicalName: "DependencyProject",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[
			"Cargo", "Package", "Pnpm", "Product", "Gitlinks", "Upstream",
		],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Provenance::Target",

		CanonicalName: "Target",

		OldPath: P700,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Provenance::Struct",

		CanonicalName: "DependencyProvenance",

		OldPath: P700,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["Target", "DependencyManifest"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Toolchain::Row",

		CanonicalName: "Row",

		OldPath: P701,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Dependency::Upstream::Struct",

		CanonicalName: "DependencyUpstream",

		OldPath: P702,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DocumentationCore::Scope::Struct",

		CanonicalName: "DocumentationScope",

		OldPath: P703,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DocumentationCore::Verb::Enum",

		CanonicalName: "DocumentationVerb",

		OldPath: P704,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "BuildTarget::Supported::Row",

		CanonicalName: "Row",

		OldPath: P705,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::StageDescriptor",

		CanonicalName: "StageDescriptor",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::StageRow",

		CanonicalName: "StageRow",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["StageDescriptor", "BuildStageKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Build::Pipeline::BuildStageKind",

		CanonicalName: "BuildStageKind",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["StageRow", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::MIMERowContainer",

		CanonicalName: "MIMERowContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::ThemeRowContainer",

		CanonicalName: "ThemeRowContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::IconRowContainer",

		CanonicalName: "IconRowContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::AssetRowContainer",

		CanonicalName: "AssetRowContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::GalleryRowContainer",

		CanonicalName: "GalleryRowContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "AssetTables::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Boundary::Elements::ElementSummary::ElementSummaryContainer",

		CanonicalName: "ElementSummaryContainer",

		OldPath: P707,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Boundary::Report::Summary::ReportSummaryContainer",

		CanonicalName: "ReportSummaryContainer",

		OldPath: P708,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDirectoryFence::DirectoryFence::Target::Struct",

		CanonicalName: "Struct",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::RenderRust::EntryRow",

		CanonicalName: "EntryRow",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTransport::Output::Transport::Rust::RenderRust::ChannelRow",

		CanonicalName: "ChannelRow",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Input",

		CanonicalName: "Input",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Output",

		CanonicalName: "Output",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Derivation::SelfSolution::Domain",

		CanonicalName: "Domain",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Functionality::Claims::ClaimFields",

		CanonicalName: "ClaimFields",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Functionality::Claims::Claim",

		CanonicalName: "Claim",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Outcome::GateOutcome",

		CanonicalName: "GateOutcome",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Artifact::ArtifactRow",

		CanonicalName: "ArtifactRow",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Finding::FindingRow",

		CanonicalName: "FindingRow",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Owner::OwnerRow",

		CanonicalName: "OwnerRow",

		OldPath: P716,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::Row::GeneratorRow",

		CanonicalName: "GeneratorRow",

		OldPath: P717,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Chunk",

		CanonicalName: "Chunk",

		OldPath: P718,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Sample",

		CanonicalName: "Sample",

		OldPath: P718,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Layer",

		CanonicalName: "Layer",

		OldPath: P718,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Inventory_Layer",

		CanonicalName: "Inventory_Layer",

		OldPath: P718,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Measurement::CounterRow",

		CanonicalName: "CounterRow",

		OldPath: P719,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Container_Placeholder::LinkTargetRow",

		CanonicalName: "LinkTargetRow",

		OldPath: P720,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Dependency",

		CanonicalName: "Dependency",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Member",

		CanonicalName: "Member",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Module_Declaration",

		CanonicalName: "Module_Declaration",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Resolved_Module_Declaration",

		CanonicalName: "Resolved_Module_Declaration",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Include_Declaration",

		CanonicalName: "Include_Declaration",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Dependency_Graph::Findings",

		CanonicalName: "Findings",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ProfileLivenessContainer",

		CanonicalName: "ProfileLivenessContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GraphFindingContainer",

		CanonicalName: "GraphFindingContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GateDefinitionContainer",

		CanonicalName: "GateDefinitionContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::OrphanContainer",

		CanonicalName: "OrphanContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::PruneCandidateContainer",

		CanonicalName: "PruneCandidateContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::EdgeContainer",

		CanonicalName: "EdgeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::CommandNodeContainer",

		CanonicalName: "CommandNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::MenuNodeContainer",

		CanonicalName: "MenuNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::KeybindingNodeContainer",

		CanonicalName: "KeybindingNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionPointNodeContainer",

		CanonicalName: "ExtensionPointNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ConfigurationNodeContainer",

		CanonicalName: "ConfigurationNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ViewNodeContainer",

		CanonicalName: "ViewNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ViewContainerNodeContainer",

		CanonicalName: "ViewContainerNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ContextKeyNodeContainer",

		CanonicalName: "ContextKeyNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::APIProposalNodeContainer",

		CanonicalName: "APIProposalNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ActivationEventNodeContainer",

		CanonicalName: "ActivationEventNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionDependencyNodeContainer",

		CanonicalName: "ExtensionDependencyNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::LanguageNodeContainer",

		CanonicalName: "LanguageNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GrammarNodeContainer",

		CanonicalName: "GrammarNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ThemeNodeContainer",

		CanonicalName: "ThemeNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ExtensionNodeContainer",

		CanonicalName: "ExtensionNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::ModuleNodeContainer",

		CanonicalName: "ModuleNodeContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ContributionGraph::Model::GraphContainer",

		CanonicalName: "GraphContainer",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::DecisionContainer",

		CanonicalName: "DecisionContainer",

		OldPath: P723,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::SummaryContainer",

		CanonicalName: "SummaryContainer",

		OldPath: P723,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		OldPath: P723,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DecisionPolicy::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P723,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Relay::MainContext::Struct",

		CanonicalName: "Struct",

		OldPath: P724,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Relay::Routes::Literals::Struct",

		CanonicalName: "Struct",

		OldPath: P725,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Emit::Target::Enum",

		CanonicalName: "Enum",

		OldPath: P726,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::SourceFields",

		CanonicalName: "SourceFields",

		OldPath: P727,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::SourceKind",

		CanonicalName: "SourceKind",

		OldPath: P727,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTransport::Transport::Project::Classified::Source",

		CanonicalName: "Source",

		OldPath: P727,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureMatrix::Cargo::ManifestContainer",

		CanonicalName: "ManifestContainer",

		OldPath: P728,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureMatrix::Facts::KnowledgeContainer",

		CanonicalName: "KnowledgeContainer",

		OldPath: P729,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Exclusion::Model::Group",

		CanonicalName: "Group",

		OldPath: P730,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Exclusion::Model::Rule",

		CanonicalName: "Rule",

		OldPath: P730,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Target::Struct",

		CanonicalName: "Struct",

		OldPath: P731,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Generator::Projection::Pool",

		CanonicalName: "Pool",

		OldPath: P732,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::OwnerRow",

		CanonicalName: "OwnerRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::FindingRow",

		CanonicalName: "FindingRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::LedgerRow",

		CanonicalName: "LedgerRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::GeneratorRow",

		CanonicalName: "GeneratorRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::DerivationRow",

		CanonicalName: "DerivationRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::ExtraArtifactRow",

		CanonicalName: "ExtraArtifactRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::InputDeclarationRow",

		CanonicalName: "InputDeclarationRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "GeneratorRegistry::CLIVerbRow",

		CanonicalName: "CLIVerbRow",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::InputDigestContainer",

		CanonicalName: "InputDigestContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::ExtensionRowContainer",

		CanonicalName: "ExtensionRowContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::FilenameRowContainer",

		CanonicalName: "FilenameRowContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::PatternRowContainer",

		CanonicalName: "PatternRowContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::AliasRowContainer",

		CanonicalName: "AliasRowContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::CountsContainer",

		CanonicalName: "CountsContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "LanguageAssociations::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Selection::SelectionContainer",

		CanonicalName: "SelectionContainer",

		OldPath: P735,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Plan::Type::PlanContainer",

		CanonicalName: "PlanContainer",

		OldPath: P736,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Evaluation::Dependency::Struct",

		CanonicalName: "Struct",

		OldPath: P737,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Receipt::Observed::ObservedContainer",

		CanonicalName: "ObservedContainer",

		OldPath: P738,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Receipt::Type::ReceiptContainer",

		CanonicalName: "ReceiptContainer",

		OldPath: P739,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reconcile::Delta::DeltaContainer",

		CanonicalName: "DeltaContainer",

		OldPath: P740,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Candidate::CandidateContainer",

		CanonicalName: "CandidateContainer",

		OldPath: P741,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Fact::FactContainer",

		CanonicalName: "FactContainer",

		OldPath: P742,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Resolve::Resolution::ResolutionContainer",

		CanonicalName: "ResolutionContainer",

		OldPath: P743,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::ServiceUpstreamContainer",

		CanonicalName: "ServiceUpstreamContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::ServiceFactContainer",

		CanonicalName: "ServiceFactContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::GateFactContainer",

		CanonicalName: "GateFactContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::ProjectionContainer",

		CanonicalName: "ProjectionContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::CocoonOwnershipContainer",

		CanonicalName: "CocoonOwnershipContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::MirrorContainer",

		CanonicalName: "MirrorContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DomMirrorContainer",

		CanonicalName: "DomMirrorContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::RemovedSymbolContainer",

		CanonicalName: "RemovedSymbolContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::InstallSiteContainer",

		CanonicalName: "InstallSiteContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DomainRowContainer",

		CanonicalName: "DomainRowContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::DerivedFromContainer",

		CanonicalName: "DerivedFromContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::SummaryContainer",

		CanonicalName: "SummaryContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "StateAuthority::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P745,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::CandidateContainer",

		CanonicalName: "CandidateContainer",

		OldPath: P745,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::SectionReportContainer",

		CanonicalName: "SectionReportContainer",

		OldPath: P745,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::PruneIncremental::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P745,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::TauriConfig::ConfigsContainer",

		CanonicalName: "ConfigsContainer",

		OldPath: P746,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::ResultContainer",

		CanonicalName: "ResultContainer",

		OldPath: P747,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::CountsContainer",

		CanonicalName: "CountsContainer",

		OldPath: P747,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ValidateModel::Report::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P747,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixRow",

		CanonicalName: "MatrixRow",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixCoverage",

		CanonicalName: "MatrixCoverage",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixFinding",

		CanonicalName: "MatrixFinding",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixGap",

		CanonicalName: "MatrixGap",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::MatrixContainer",

		CanonicalName: "MatrixContainer",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Verify::Replay::Report::ReplayReportContainer",

		CanonicalName: "ReplayReportContainer",

		OldPath: P749,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Rename_Migration::RenameGateRow",

		CanonicalName: "RenameGateRow",

		OldPath: P750,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Allow::ManifestAllowContainer",

		CanonicalName: "ManifestAllowContainer",

		OldPath: P751,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Classification::ManifestClassificationContainer",

		CanonicalName: "ManifestClassificationContainer",

		OldPath: P752,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family::ManifestFamilyRowContainer",

		CanonicalName: "ManifestFamilyRowContainer",

		OldPath: P753,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Family_Manifest::ManifestFamily_ManifestContainer",

		CanonicalName: "ManifestFamily_ManifestContainer",

		OldPath: P754,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Mapped::ManifestMappedContainer",

		CanonicalName: "ManifestMappedContainer",

		OldPath: P755,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Outputs::ManifestOutputsContainer",

		CanonicalName: "ManifestOutputsContainer",

		OldPath: P756,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Manifest::Pending::ManifestPendingContainer",

		CanonicalName: "ManifestPendingContainer",

		OldPath: P757,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Family_Model::ModelFamily_ModelContainer",

		CanonicalName: "ModelFamily_ModelContainer",

		OldPath: P758,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Field_Model::ModelField_ModelContainer",

		CanonicalName: "ModelField_ModelContainer",

		OldPath: P759,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Item_Model::ModelItem_ModelContainer",

		CanonicalName: "ModelItem_ModelContainer",

		OldPath: P760,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Mountain_Item::ModelMountain_ItemContainer",

		CanonicalName: "ModelMountain_ItemContainer",

		OldPath: P761,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Project::ModelProjectContainer",

		CanonicalName: "ModelProjectContainer",

		OldPath: P762,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Model::Variant_Model::ModelVariant_ModelContainer",

		CanonicalName: "ModelVariant_ModelContainer",

		OldPath: P763,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Family::RawRaw_FamilyContainer",

		CanonicalName: "RawRaw_FamilyContainer",

		OldPath: P764,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Field::RawRaw_FieldContainer",

		CanonicalName: "RawRaw_FieldContainer",

		OldPath: P765,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Item::RawRaw_ItemContainer",

		CanonicalName: "RawRaw_ItemContainer",

		OldPath: P766,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Raw_Variant::RawRaw_VariantContainer",

		CanonicalName: "RawRaw_VariantContainer",

		OldPath: P767,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Serde_Info::RawSerde_InfoContainer",

		CanonicalName: "RawSerde_InfoContainer",

		OldPath: P768,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDTO::DTO::Raw::Wire_Pair::RawWire_PairContainer",

		CanonicalName: "RawWire_PairContainer",

		OldPath: P769,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::InputContainer",

		CanonicalName: "InputContainer",

		OldPath: P770,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::RenderedContainer",

		CanonicalName: "RenderedContainer",

		OldPath: P770,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Derivation::DTO::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P770,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenDTO::Generator::DTO::Alias::Node::AliasNodeContainer",

		CanonicalName: "AliasNodeContainer",

		OldPath: P771,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Rename::Selected",

		CanonicalName: "Selected",

		OldPath: P772,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Rename::Report",

		CanonicalName: "Report",

		OldPath: P772,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Generated_Projection_Freshness::Schema_Name",

		CanonicalName: "Schema_Name",

		OldPath: P773,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Contribution::ProjectContributionContainer",

		CanonicalName: "ProjectContributionContainer",

		OldPath: P774,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Extraction::ProjectExtractionContainer",

		CanonicalName: "ProjectExtractionContainer",

		OldPath: P775,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Command::Project::Registration::ProjectRegistrationContainer",

		CanonicalName: "ProjectRegistrationContainer",

		OldPath: P776,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Define::Project::Row::ProjectRowRowContainer",

		CanonicalName: "ProjectRowRowContainer",

		OldPath: P777,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Extract::Contract::Found::ContractFoundContainer",

		CanonicalName: "ContractFoundContainer",

		OldPath: P778,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Project::Realization::ProjectRealizationContainer",

		CanonicalName: "ProjectRealizationContainer",

		OldPath: P779,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Diff::Project::Receipt::ProjectReceiptRowContainer",

		CanonicalName: "ProjectReceiptRowContainer",

		OldPath: P780,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Cancellation::ProjectCancellationContainer",

		CanonicalName: "ProjectCancellationContainer",

		OldPath: P781,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Operation::ProjectOperationRowContainer",

		CanonicalName: "ProjectOperationRowContainer",

		OldPath: P782,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Outcome::ProjectOutcomeRowContainer",

		CanonicalName: "ProjectOutcomeRowContainer",

		OldPath: P783,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::IPC::Project::Parameter::ProjectParameterContainer",

		CanonicalName: "ProjectParameterContainer",

		OldPath: P784,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Extract::Found::ExtractFoundRowContainer",

		CanonicalName: "ExtractFoundRowContainer",

		OldPath: P785,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Project::Receipt::ProjectReceiptRowTypeContainer",

		CanonicalName: "ProjectReceiptRowTypeContainer",

		OldPath: P786,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Registration::Project::Service::ProjectServiceContainer",

		CanonicalName: "ProjectServiceContainer",

		OldPath: P787,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Check::Report::CheckReportRowContainer",

		CanonicalName: "CheckReportRowContainer",

		OldPath: P788,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Check::Vocabulary::CheckVocabularyContainer",

		CanonicalName: "CheckVocabularyContainer",

		OldPath: P789,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Claim::RecordClaimContainer",

		CanonicalName: "RecordClaimContainer",

		OldPath: P790,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Entry::RecordEntryRowContainer",

		CanonicalName: "RecordEntryRowContainer",

		OldPath: P791,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Derive::Relay::Record::Table::RecordTableContainer",

		CanonicalName: "RecordTableContainer",

		OldPath: P792,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Relay::MainContext::SourceMainContextContainer",

		CanonicalName: "SourceMainContextContainer",

		OldPath: P793,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Extract::Table::ExtractTableContainer",

		CanonicalName: "ExtractTableContainer",

		OldPath: P794,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Alias::ProjectAliasContainer",

		CanonicalName: "ProjectAliasContainer",

		OldPath: P795,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Call::ProjectCallContainer",

		CanonicalName: "ProjectCallContainer",

		OldPath: P796,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Event::ProjectEventRowContainer",

		CanonicalName: "ProjectEventRowContainer",

		OldPath: P797,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Predicate::ProjectPredicateRowContainer",

		CanonicalName: "ProjectPredicateRowContainer",

		OldPath: P798,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Relay::ProjectRelayContainer",

		CanonicalName: "ProjectRelayContainer",

		OldPath: P799,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Route::ProjectRouteContainer",

		CanonicalName: "ProjectRouteContainer",

		OldPath: P800,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Swallow::ProjectSwallowContainer",

		CanonicalName: "ProjectSwallowContainer",

		OldPath: P801,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Project::Tier::ProjectTierContainer",

		CanonicalName: "ProjectTierContainer",

		OldPath: P802,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveChannel::Channel::Route::ArtefactContainer",

		CanonicalName: "ArtefactContainer",

		OldPath: P803,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDiscard::Discard::Extract::Collector::ExtractCollectorContainer",

		CanonicalName: "ExtractCollectorContainer",

		OldPath: P804,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveDiscard::Discard::Project::Record::ProjectRecordRowContainer",

		CanonicalName: "ProjectRecordRowContainer",

		OldPath: P805,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Found::ContractFoundContainer",

		CanonicalName: "ContractFoundContainer",

		OldPath: P806,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Binding::ImportBindingContainer",

		CanonicalName: "ImportBindingContainer",

		OldPath: P807,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Export::ImportExportContainer",

		CanonicalName: "ImportExportContainer",

		OldPath: P808,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Import::ImportImportContainer",

		CanonicalName: "ImportImportContainer",

		OldPath: P809,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Import::Reexport::ImportReexportContainer",

		CanonicalName: "ImportReexportContainer",

		OldPath: P810,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Refusal::ContractRefusalContainer",

		CanonicalName: "ContractRefusalContainer",

		OldPath: P811,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Lower::Contract::Scope::ContractScopeRowContainer",

		CanonicalName: "ContractScopeRowContainer",

		OldPath: P812,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Diagnostic::ContractDiagnosticContainer",

		CanonicalName: "ContractDiagnosticContainer",

		OldPath: P813,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Fingerprint::ContractFingerprintContainer",

		CanonicalName: "ContractFingerprintContainer",

		OldPath: P814,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::GeneratorIdentity::ContractGeneratorIdentityContainer",

		CanonicalName: "ContractGeneratorIdentityContainer",

		OldPath: P815,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Module::ContractModuleContainer",

		CanonicalName: "ContractModuleContainer",

		OldPath: P816,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Projection::ContractProjectionContainer",

		CanonicalName: "ContractProjectionContainer",

		OldPath: P817,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::SourceIdentity::ContractSourceIdentityContainer",

		CanonicalName: "ContractSourceIdentityContainer",

		OldPath: P818,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Contract::Span::ContractSpanContainer",

		CanonicalName: "ContractSpanContainer",

		OldPath: P819,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Field::ModelFieldContainer",

		CanonicalName: "ModelFieldContainer",

		OldPath: P820,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Operation::ModelOperationRowContainer",

		CanonicalName: "ModelOperationRowContainer",

		OldPath: P821,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Parameter::ModelParameterContainer",

		CanonicalName: "ModelParameterContainer",

		OldPath: P822,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::RecordField::ModelRecordFieldContainer",

		CanonicalName: "ModelRecordFieldContainer",

		OldPath: P823,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Service::ModelServiceContainer",

		CanonicalName: "ModelServiceContainer",

		OldPath: P824,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Type::ProjectModelRowContainer",

		CanonicalName: "ProjectModelRowContainer",

		OldPath: P825,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Project::Model::Variant::ModelVariantContainer",

		CanonicalName: "ModelVariantContainer",

		OldPath: P826,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Compute::ArtifactsContainer",

		CanonicalName: "ArtifactsContainer",

		OldPath: P827,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::InputContainer",

		CanonicalName: "InputContainer",

		OldPath: P828,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveFactKeys::FactKeys::Domain::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P828,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Extract::Record::Wires::RecordWiresContainer",

		CanonicalName: "RecordWiresContainer",

		OldPath: P829,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Call::ProjectCallContainer",

		CanonicalName: "ProjectCallContainer",

		OldPath: P830,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveHandler::Handler::Project::Handler::ProjectHandlerRowContainer",

		CanonicalName: "ProjectHandlerRowContainer",

		OldPath: P831,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingGroup::RowBindingGroupContainer",

		CanonicalName: "RowBindingGroupContainer",

		OldPath: P832,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::BindingRow::RowBindingRowContainer",

		CanonicalName: "RowBindingRowContainer",

		OldPath: P833,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KeyGroup::RowKeyGroupContainer",

		CanonicalName: "RowKeyGroupContainer",

		OldPath: P834,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindGroup::RowKindGroupContainer",

		CanonicalName: "RowKindGroupContainer",

		OldPath: P835,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::KindRow::RowKindRowContainer",

		CanonicalName: "RowKindRowContainer",

		OldPath: P836,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Extract::Row::LegacyGroup::RowLegacyGroupContainer",

		CanonicalName: "RowLegacyGroupContainer",

		OldPath: P837,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Derived::Struct::ProjectDerivedContainer",

		CanonicalName: "ProjectDerivedContainer",

		OldPath: P838,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Binding::PolicyBindingContainer",

		CanonicalName: "PolicyBindingContainer",

		OldPath: P839,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Kind::PolicyKindRowContainer",

		CanonicalName: "PolicyKindRowContainer",

		OldPath: P840,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Policy::Struct::ProjectPolicyContainer",

		CanonicalName: "ProjectPolicyContainer",

		OldPath: P841,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Proxy::ProtocolProxyContainer",

		CanonicalName: "ProtocolProxyContainer",

		OldPath: P842,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Shape::ProtocolShapeRowContainer",

		CanonicalName: "ProtocolShapeRowContainer",

		OldPath: P843,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Protocol::Struct::ProjectProtocolContainer",

		CanonicalName: "ProjectProtocolContainer",

		OldPath: P844,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Fact::RouteFactContainer",

		CanonicalName: "RouteFactContainer",

		OldPath: P845,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Project::Route::Struct::ProjectRouteContainer",

		CanonicalName: "ProjectRouteContainer",

		OldPath: P846,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Protocol::Struct::ReverseProtocolRowContainer",

		CanonicalName: "ReverseProtocolRowContainer",

		OldPath: P847,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Call::SenderCallContainer",

		CanonicalName: "SenderCallContainer",

		OldPath: P848,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Found::SenderFoundContainer",

		CanonicalName: "SenderFoundContainer",

		OldPath: P849,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveReverse::Reverse::Sender::Patterns::SenderPatternsContainer",

		CanonicalName: "SenderPatternsContainer",

		OldPath: P850,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Entry::ProjectEntryRowContainer",

		CanonicalName: "ProjectEntryRowContainer",

		OldPath: P851,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveRuntime::Runtime::Project::Resolution::ProjectResolutionContainer",

		CanonicalName: "ProjectResolutionContainer",

		OldPath: P852,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Extract::Helper::Helper::HelperHelperContainer",

		CanonicalName: "HelperHelperContainer",

		OldPath: P853,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Channel::ProjectChannelRowContainer",

		CanonicalName: "ProjectChannelRowContainer",

		OldPath: P854,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Emit::ProjectEmitContainer",

		CanonicalName: "ProjectEmitContainer",

		OldPath: P855,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveSkyChannel::SkyChannel::Project::Listen::ProjectListenContainer",

		CanonicalName: "ProjectListenContainer",

		OldPath: P856,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTrack::Track::Project::Domain::ProjectDomainContainer",

		CanonicalName: "ProjectDomainContainer",

		OldPath: P857,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveTrack::Track::Project::Selection::ProjectSelectionContainer",

		CanonicalName: "ProjectSelectionContainer",

		OldPath: P858,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Families::Fold::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P859,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::FieldContainer",

		CanonicalName: "FieldContainer",

		OldPath: P860,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::PinContainer",

		CanonicalName: "PinContainer",

		OldPath: P860,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::Type_DefContainer",

		CanonicalName: "Type_DefContainer",

		OldPath: P860,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::OutputsContainer",

		CanonicalName: "OutputsContainer",

		OldPath: P860,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Model::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P860,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Typed::IdentityTypedContainer",

		CanonicalName: "IdentityTypedContainer",

		OldPath: P861,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::KeyRowContainer",

		CanonicalName: "KeyRowContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::IDRowContainer",

		CanonicalName: "IDRowContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::ExtensionRowContainer",

		CanonicalName: "ExtensionRowContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::ContributionFactContainer",

		CanonicalName: "ContributionFactContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::SupplementalFactContainer",

		CanonicalName: "SupplementalFactContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenIdentity::Identity::Vocabulary::Facts::Tests::CategoriesContainer",

		CanonicalName: "CategoriesContainer",

		OldPath: P862,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::PairContainer",

		CanonicalName: "PairContainer",

		OldPath: P863,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive::LanguageFeatureSurfaceDeriveContainer",

		CanonicalName: "LanguageFeatureSurfaceDeriveContainer",

		OldPath: P863,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::ExceptionContainer",

		CanonicalName: "ExceptionContainer",

		OldPath: P864,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::InferenceContainer",

		CanonicalName: "InferenceContainer",

		OldPath: P864,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenObjectOwnership::ObjectOwnership::Families::DerivedContainer",

		CanonicalName: "DerivedContainer",

		OldPath: P865,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProduct::Product::Struct::CodegenProductProductContainer",

		CanonicalName: "CodegenProductProductContainer",

		OldPath: P866,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::HandlerRowContainer",

		CanonicalName: "HandlerRowContainer",

		OldPath: P867,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::MethodRowContainer",

		CanonicalName: "MethodRowContainer",

		OldPath: P867,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::DispatchRowContainer",

		CanonicalName: "DispatchRowContainer",

		OldPath: P867,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Row::GapRowContainer",

		CanonicalName: "GapRowContainer",

		OldPath: P867,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::ProtocolRowsContainer",

		CanonicalName: "ProtocolRowsContainer",

		OldPath: P868,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Rows::DigestsContainer",

		CanonicalName: "DigestsContainer",

		OldPath: P868,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::BagKey::RecordBagKeyContainer",

		CanonicalName: "RecordBagKeyContainer",

		OldPath: P869,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Derived::RecordDerivedContainer",

		CanonicalName: "RecordDerivedContainer",

		OldPath: P870,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::FactRef::RecordFactRefContainer",

		CanonicalName: "RecordFactRefContainer",

		OldPath: P871,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Manifest::RecordManifestContainer",

		CanonicalName: "RecordManifestContainer",

		OldPath: P872,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Member::RecordMemberContainer",

		CanonicalName: "RecordMemberContainer",

		OldPath: P873,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Record::Row::RecordRowRowContainer",

		CanonicalName: "RecordRowRowContainer",

		OldPath: P874,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Registry::Row::RegistryRowRowContainer",

		CanonicalName: "RegistryRowRowContainer",

		OldPath: P875,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Gate::Checks::GateCheck",

		CanonicalName: "GateCheck",

		OldPath: P876,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Docs::Verify::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		OldPath: P877,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Profiles::Source::PairingContainer",

		CanonicalName: "PairingContainer",

		OldPath: P878,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactRequest",

		CanonicalName: "TestImpactRequest",

		OldPath: P879,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactSuite",

		CanonicalName: "TestImpactSuite",

		OldPath: P879,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactPlan",

		CanonicalName: "TestImpactPlan",

		OldPath: P879,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Test::Impact::TestImpactSummary",

		CanonicalName: "TestImpactSummary",

		OldPath: P879,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceInputContainer",

		CanonicalName: "TauriSurfaceInputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::RenderedFileContainer",

		CanonicalName: "RenderedFileContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::TauriSurfaceOutputContainer",

		CanonicalName: "TauriSurfaceOutputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigurationInputContainer",

		CanonicalName: "BuildConfigurationInputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::BuildConfigurationOutputContainer",

		CanonicalName: "BuildConfigurationOutputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSInputContainer",

		CanonicalName: "NLSInputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::Derive::NLSOutputContainer",

		CanonicalName: "NLSOutputContainer",

		OldPath: P880,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityPolicyContainer",

		CanonicalName: "CapabilityPolicyContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RemotePolicyContainer",

		CanonicalName: "RemotePolicyContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::DescriptorContainer",

		CanonicalName: "DescriptorContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CapabilityContainer",

		CanonicalName: "CapabilityContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::HandlerEntryContainer",

		CanonicalName: "HandlerEntryContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RegisteredCommandContainer",

		CanonicalName: "RegisteredCommandContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::CommandDefinitionContainer",

		CanonicalName: "CommandDefinitionContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ParsedPermissionsContainer",

		CanonicalName: "ParsedPermissionsContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionReferenceContainer",

		CanonicalName: "PermissionReferenceContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionCatalogContainer",

		CanonicalName: "PermissionCatalogContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ClassifiedPermissionContainer",

		CanonicalName: "ClassifiedPermissionContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::RedundantGrantContainer",

		CanonicalName: "RedundantGrantContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::PermissionValidationContainer",

		CanonicalName: "PermissionValidationContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::MIMERowContainer",

		CanonicalName: "MIMERowContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ArtifactsContainer",

		CanonicalName: "ArtifactsContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileProjectionContainer",

		CanonicalName: "ProfileProjectionContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileSurfaceContainer",

		CanonicalName: "ProfileSurfaceContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ProfileManifestRowContainer",

		CanonicalName: "ProfileManifestRowContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ValidationContainer",

		CanonicalName: "ValidationContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::ManifestArtifactContainer",

		CanonicalName: "ManifestArtifactContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriSurface::SurfaceManifestContainer",

		CanonicalName: "SurfaceManifestContainer",

		OldPath: P881,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::PackageRowContainer",

		CanonicalName: "PackageRowContainer",

		OldPath: P882,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LocaleRowContainer",

		CanonicalName: "LocaleRowContainer",

		OldPath: P882,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::LabelRowContainer",

		CanonicalName: "LabelRowContainer",

		OldPath: P882,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputFileContainer",

		CanonicalName: "OutputFileContainer",

		OldPath: P882,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ToolsCore::NLS::Projection::OutputContainer",

		CanonicalName: "OutputContainer",

		OldPath: P882,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Render::Container",

		CanonicalName: "Container",

		OldPath: P883,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Render::Kind",

		CanonicalName: "Kind",

		OldPath: P883,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenContract::Contract::Render::NoticeID",

		CanonicalName: "NoticeID",

		OldPath: P883,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P884,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireOverrideContainer",

		CanonicalName: "WireOverrideContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::LegacyWireRowContainer",

		CanonicalName: "LegacyWireRowContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::GuardValueContainer",

		CanonicalName: "GuardValueContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::ProviderIDOwnerValueContainer",

		CanonicalName: "ProviderIDOwnerValueContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipExceptionContainer",

		CanonicalName: "OwnershipExceptionContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RefreshRouteContainer",

		CanonicalName: "RefreshRouteContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::RawMethodContractContainer",

		CanonicalName: "RawMethodContractContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::PayloadShapeContainer",

		CanonicalName: "PayloadShapeContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::WireDerivationContainer",

		CanonicalName: "WireDerivationContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::OwnershipContainer",

		CanonicalName: "OwnershipContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocol::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P885,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenMainThreadProtocol::MainThreadProtocolInference::MountainIndexContainer",

		CanonicalName: "MountainIndexContainer",

		OldPath: P886,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::ProviderOverrideContainer",

		CanonicalName: "ProviderOverrideContainer",

		OldPath: P887,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenProtocol::Protocol::Policy::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P887,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenServices::Services::Registry::RenderRust::EntryContainer",

		CanonicalName: "EntryContainer",

		OldPath: P888,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "CodegenTier::Output::Tier::Table::Capability::TableCapabilityContainer",

		CanonicalName: "TableCapabilityContainer",

		OldPath: P889,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Registry::Ledger::RegistryLedgerRowContainer",

		CanonicalName: "RegistryLedgerRowContainer",

		OldPath: P890,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::LayerContainer",

		CanonicalName: "LayerContainer",

		OldPath: P891,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::EnvironmentLayerDescriptor::Model::Inventory_LayerContainer",

		CanonicalName: "Inventory_LayerContainer",

		OldPath: P891,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Template::Profiles::Resolve::ResolvedContainer",

		CanonicalName: "ResolvedContainer",

		OldPath: P892,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Tools::TauriPatchBoundary::ForkContainer",

		CanonicalName: "ForkContainer",

		OldPath: P893,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Notarize::NotarizeMacOSContainer",

		CanonicalName: "NotarizeMacOSContainer",

		OldPath: P894,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Linux::SignLinuxContainer",

		CanonicalName: "SignLinuxContainer",

		OldPath: P895,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::MacOS::SignMacOSRowContainer",

		CanonicalName: "SignMacOSRowContainer",

		OldPath: P896,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::Windows::SignWindowsContainer",

		CanonicalName: "SignWindowsContainer",

		OldPath: P897,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Sign::BinarySignContainer",

		CanonicalName: "BinarySignContainer",

		OldPath: P898,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::Updater::BinaryUpdaterContainer",

		CanonicalName: "BinaryUpdaterContainer",

		OldPath: P899,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Binary::ConfigurationCoreBinaryContainer",

		CanonicalName: "ConfigurationCoreBinaryContainer",

		OldPath: P900,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::CLI::ConfigurationCoreCLIContainer",

		CanonicalName: "ConfigurationCoreCLIContainer",

		OldPath: P901,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Environment::Info::EnvironmentInfoContainer",

		CanonicalName: "EnvironmentInfoContainer",

		OldPath: P902,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Environment::Inventory::EnvironmentInventoryContainer",

		CanonicalName: "EnvironmentInventoryContainer",

		OldPath: P903,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Feature::ConfigurationCoreFeatureContainer",

		CanonicalName: "ConfigurationCoreFeatureContainer",

		OldPath: P904,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConfigurationCore::Template::ConfigurationCoreTemplateContainer",

		CanonicalName: "ConfigurationCoreTemplateContainer",

		OldPath: P905,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DocumentationCore::Scope::DocumentationScopeContainer",

		CanonicalName: "DocumentationScopeContainer",

		OldPath: P906,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P907,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::CountersContainer",

		CanonicalName: "CountersContainer",

		OldPath: P907,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::RecordContainer",

		CanonicalName: "RecordContainer",

		OldPath: P907,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		OldPath: P907,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Facts::Proactor::HandleContainer",

		CanonicalName: "HandleContainer",

		OldPath: P907,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureDefContainer",

		CanonicalName: "FeatureDefContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CapabilityDefContainer",

		CanonicalName: "CapabilityDefContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::SnapshotFeatureContainer",

		CanonicalName: "SnapshotFeatureContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::ConformanceHookContainer",

		CanonicalName: "ConformanceHookContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureSnapshotContainer",

		CanonicalName: "FeatureSnapshotContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::InvariantRowContainer",

		CanonicalName: "InvariantRowContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::GapRowContainer",

		CanonicalName: "GapRowContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CountsRowContainer",

		CanonicalName: "CountsRowContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CoreContainer",

		CanonicalName: "CoreContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::FeatureRowContainer",

		CanonicalName: "FeatureRowContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Model::CapabilityRowContainer",

		CanonicalName: "CapabilityRowContainer",

		OldPath: P908,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "FeatureCore::Registry::TierFeatureRowContainer",

		CanonicalName: "TierFeatureRowContainer",

		OldPath: P909,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Exclusion::Model::RuleContainer",

		CanonicalName: "RuleContainer",

		OldPath: P910,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Model::Report::ModelReportRowContainer",

		CanonicalName: "ModelReportRowContainer",

		OldPath: P911,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Outcome::FormatOutcomeRowContainer",

		CanonicalName: "FormatOutcomeRowContainer",

		OldPath: P912,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Rule::Blank::Rust::Support::Scan::Mid::ScanMidContainer",

		CanonicalName: "ScanMidContainer",

		OldPath: P913,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Format::Target::TargetContainer",

		CanonicalName: "TargetContainer",

		OldPath: P914,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Set::IconSetContainer",

		CanonicalName: "IconSetContainer",

		OldPath: P915,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::Set::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P915,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Icon::SVG::RecipeContainer",

		CanonicalName: "RecipeContainer",

		OldPath: P916,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Declared::InputContainer",

		CanonicalName: "InputContainer",

		OldPath: P917,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Ledger::DocumentLedgerContainer",

		CanonicalName: "DocumentLedgerContainer",

		OldPath: P918,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::ModuleTree::DocumentModuleTreeContainer",

		CanonicalName: "DocumentModuleTreeContainer",

		OldPath: P919,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Document::Source::DocumentSourceRowContainer",

		CanonicalName: "DocumentSourceRowContainer",

		OldPath: P920,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Candidate::StateCandidateContainer",

		CanonicalName: "StateCandidateContainer",

		OldPath: P921,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Completed::StateCompletedContainer",

		CanonicalName: "StateCompletedContainer",

		OldPath: P922,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Counts::StateCountsRowContainer",

		CanonicalName: "StateCountsRowContainer",

		OldPath: P923,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Flight::StateFlightContainer",

		CanonicalName: "StateFlightContainer",

		OldPath: P924,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Row::StateRowRowContainer",

		CanonicalName: "StateRowRowContainer",

		OldPath: P925,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::StateRow::StateStateRowRowContainer",

		CanonicalName: "StateStateRowRowContainer",

		OldPath: P926,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Transition::StateTransitionContainer",

		CanonicalName: "StateTransitionContainer",

		OldPath: P927,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::State::Verification::StateVerificationContainer",

		CanonicalName: "StateVerificationContainer",

		OldPath: P928,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestProxyRow::TableRestProxyRowContainer",

		CanonicalName: "TableRestProxyRowContainer",

		OldPath: P929,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Implementation::Implementation::Record::Table::RestSurfaceRow::TableRestSurfaceRowContainer",

		CanonicalName: "TableRestSurfaceRowContainer",

		OldPath: P930,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::CLI::Root::CLIRootRowContainer",

		CanonicalName: "CLIRootRowContainer",

		OldPath: P931,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Client::RecordClientContainer",

		CanonicalName: "RecordClientContainer",

		OldPath: P932,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::ConsumerProjection::RecordConsumerProjectionContainer",

		CanonicalName: "RecordConsumerProjectionContainer",

		OldPath: P933,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Context::RecordContextRowContainer",

		CanonicalName: "RecordContextRowContainer",

		OldPath: P934,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Observation::RecordObservationContainer",

		CanonicalName: "RecordObservationContainer",

		OldPath: P935,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Intake::Record::Offer::RecordOfferContainer",

		CanonicalName: "RecordOfferContainer",

		OldPath: P936,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Database::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P937,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Reader::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P938,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::ReadOnly::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P939,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Artefact::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P940,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Clock::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P941,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Metadata::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P942,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Receipt::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P943,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Knowledge::Record::Reconciliation::TypeContainer",

		CanonicalName: "TypeContainer",

		OldPath: P944,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Dispatch::Outcome::DispatchOutcomeRowContainer",

		CanonicalName: "DispatchOutcomeRowContainer",

		OldPath: P945,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Duplicate::Group::DuplicateGroupContainer",

		CanonicalName: "DuplicateGroupContainer",

		OldPath: P946,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "KnowledgeCore::Round::Outcome::RoundOutcomeRowContainer",

		CanonicalName: "RoundOutcomeRowContainer",

		OldPath: P947,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Cargo::Entry::CargoEntryRowContainer",

		CanonicalName: "CargoEntryRowContainer",

		OldPath: P948,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::Cargo::File::CargoFileContainer",

		CanonicalName: "CargoFileContainer",

		OldPath: P949,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::ManifestManifestContainer",

		CanonicalName: "ManifestManifestContainer",

		OldPath: P950,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::NPM::Entry::NPMEntryRowContainer",

		CanonicalName: "NPMEntryRowContainer",

		OldPath: P951,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manifest::NPM::File::NPMFileRowContainer",

		CanonicalName: "NPMFileRowContainer",

		OldPath: P952,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::CatalogContainer",

		CanonicalName: "CatalogContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::IconEntryContainer",

		CanonicalName: "IconEntryContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::DimensionsContainer",

		CanonicalName: "DimensionsContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::PresetContainer",

		CanonicalName: "PresetContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::ProfileContainer",

		CanonicalName: "ProfileContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::FlavorContainer",

		CanonicalName: "FlavorContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Model::ShellContainer",

		CanonicalName: "ShellContainer",

		OldPath: P953,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Manual::Pages::PageContainer",

		CanonicalName: "PageContainer",

		OldPath: P954,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Origin::Git::OriginGitContainer",

		CanonicalName: "OriginGitContainer",

		OldPath: P955,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Origin::Working::OriginWorkingContainer",

		CanonicalName: "OriginWorkingContainer",

		OldPath: P956,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Declaration::RecordDeclarationContainer",

		CanonicalName: "RecordDeclarationContainer",

		OldPath: P957,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Evidence::RecordEvidenceContainer",

		CanonicalName: "RecordEvidenceContainer",

		OldPath: P958,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Member::RecordMemberContainer",

		CanonicalName: "RecordMemberContainer",

		OldPath: P959,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Parameter::RecordParameterContainer",

		CanonicalName: "RecordParameterContainer",

		OldPath: P960,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Record::Report::RecordReportRowContainer",

		CanonicalName: "RecordReportRowContainer",

		OldPath: P961,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Corpus::ScanCorpusContainer",

		CanonicalName: "ScanCorpusContainer",

		OldPath: P962,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Import::ScanImportContainer",

		CanonicalName: "ScanImportContainer",

		OldPath: P963,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Proxy::ScanProxyContainer",

		CanonicalName: "ScanProxyContainer",

		OldPath: P964,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Oracle::Scan::Skip::ScanSkipContainer",

		CanonicalName: "ScanSkipContainer",

		OldPath: P965,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceCore::Model::BenchmarkContainer",

		CanonicalName: "BenchmarkContainer",

		OldPath: P966,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::Why_RowContainer",

		CanonicalName: "Why_RowContainer",

		OldPath: P967,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::RowContainer",

		CanonicalName: "RowContainer",

		OldPath: P967,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "PerformanceDocumentation::CollectorContainer",

		CanonicalName: "CollectorContainer",

		OldPath: P967,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Demand::ContractDemandContainer",

		CanonicalName: "ContractDemandContainer",

		OldPath: P968,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Reply::ContractReplyContainer",

		CanonicalName: "ContractReplyContainer",

		OldPath: P969,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Contract::Request::ContractRequestRowContainer",

		CanonicalName: "ContractRequestRowContainer",

		OldPath: P970,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Demand::Session::DemandSessionContainer",

		CanonicalName: "DemandSessionContainer",

		OldPath: P971,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Query::Input::QueryInputRowContainer",

		CanonicalName: "QueryInputRowContainer",

		OldPath: P972,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Release::ReleaseReleaseContainer",

		CanonicalName: "ReleaseReleaseContainer",

		OldPath: P973,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Release::Member::ReleaseMemberContainer",

		CanonicalName: "ReleaseMemberContainer",

		OldPath: P974,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Document::ModelDocumentContainer",

		CanonicalName: "ModelDocumentContainer",

		OldPath: P975,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Outcome::ModelOutcomeRowContainer",

		CanonicalName: "ModelOutcomeRowContainer",

		OldPath: P976,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Module::Model::Section::ModelSectionContainer",

		CanonicalName: "ModelSectionContainer",

		OldPath: P977,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Declare::Submodule::DeclareSubmoduleContainer",

		CanonicalName: "DeclareSubmoduleContainer",

		OldPath: P978,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Gitlink::Sync::Init::Counts::InitCountsRowContainer",

		CanonicalName: "InitCountsRowContainer",

		OldPath: P979,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::RepositoryRepositoryContainer",

		CanonicalName: "RepositoryRepositoryContainer",

		OldPath: P980,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::State::Change::StateChangeContainer",

		CanonicalName: "StateChangeContainer",

		OldPath: P981,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Read::State::Report::StateReportRowContainer",

		CanonicalName: "StateReportRowContainer",

		OldPath: P982,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Upkeep::Mirror::Rebase::Model::Distance::ModelDistanceContainer",

		CanonicalName: "ModelDistanceContainer",

		OldPath: P983,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Repository::Upkeep::Settings::Setting::Model::Call::ModelCallContainer",

		CanonicalName: "ModelCallContainer",

		OldPath: P984,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Output::CommandOutputRowContainer",

		CanonicalName: "CommandOutputRowContainer",

		OldPath: P985,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Decision::SuperviseDecisionRowContainer",

		CanonicalName: "SuperviseDecisionRowContainer",

		OldPath: P986,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Command::Supervise::Policy::SupervisePolicyContainer",

		CanonicalName: "SupervisePolicyContainer",

		OldPath: P987,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Entry::WalkEntryRowContainer",

		CanonicalName: "WalkEntryRowContainer",

		OldPath: P988,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Runtime::Runtime::Walk::Found::WalkFoundContainer",

		CanonicalName: "WalkFoundContainer",

		OldPath: P989,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::TargetContainer",

		CanonicalName: "TargetContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Console_EntryContainer",

		CanonicalName: "Console_EntryContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Exception_EntryContainer",

		CanonicalName: "Exception_EntryContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::Log_EntryContainer",

		CanonicalName: "Log_EntryContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::EventsContainer",

		CanonicalName: "EventsContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::EvaluationContainer",

		CanonicalName: "EvaluationContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::CDP::ClientContainer",

		CanonicalName: "ClientContainer",

		OldPath: P990,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::HTTP::FetchedContainer",

		CanonicalName: "FetchedContainer",

		OldPath: P991,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Packaged::RequestContainer",

		CanonicalName: "RequestContainer",

		OldPath: P992,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Process::CompletedContainer",

		CanonicalName: "CompletedContainer",

		OldPath: P993,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::Process::OwnedContainer",

		CanonicalName: "OwnedContainer",

		OldPath: P993,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::REPL::ReplyContainer",

		CanonicalName: "ReplyContainer",

		OldPath: P994,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Adapter::REPL::ClientContainer",

		CanonicalName: "ClientContainer",

		OldPath: P994,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::EvidenceContainer",

		CanonicalName: "EvidenceContainer",

		OldPath: P995,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::Outcome_SummaryContainer",

		CanonicalName: "Outcome_SummaryContainer",

		OldPath: P995,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Assertion::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		OldPath: P995,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Cache::VerdictContainer",

		CanonicalName: "VerdictContainer",

		OldPath: P996,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Extension::Snapshot_GuardContainer",

		CanonicalName: "Snapshot_GuardContainer",

		OldPath: P997,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Extension::StagedContainer",

		CanonicalName: "StagedContainer",

		OldPath: P997,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Git::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P998,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::Git::RepositoryContainer",

		CanonicalName: "RepositoryContainer",

		OldPath: P998,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P999,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::WorkspaceContainer",

		CanonicalName: "WorkspaceContainer",

		OldPath: P999,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Fixture::LeaseContainer",

		CanonicalName: "LeaseContainer",

		OldPath: P999,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::ActivationContainer",

		CanonicalName: "ActivationContainer",

		OldPath: P1000,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::CountsContainer",

		CanonicalName: "CountsContainer",

		OldPath: P1000,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::Whole_CountsContainer",

		CanonicalName: "Whole_CountsContainer",

		OldPath: P1000,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Analyze::AnalysisContainer",

		CanonicalName: "AnalysisContainer",

		OldPath: P1000,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Header::HeaderContainer",

		CanonicalName: "HeaderContainer",

		OldPath: P1001,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::EnvironmentContainer",

		CanonicalName: "EnvironmentContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_CandidateContainer",

		CanonicalName: "Cocoon_CandidateContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Cocoon_InitContainer",

		CanonicalName: "Cocoon_InitContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::PointerContainer",

		CanonicalName: "PointerContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Header_ValueContainer",

		CanonicalName: "Header_ValueContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::Log_EntryContainer",

		CanonicalName: "Log_EntryContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Locate::LocatedContainer",

		CanonicalName: "LocatedContainer",

		OldPath: P1002,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::StartContainer",

		CanonicalName: "StartContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Activation_EventContainer",

		CanonicalName: "Activation_EventContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Failed_ActivationContainer",

		CanonicalName: "Failed_ActivationContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Provider_FailureContainer",

		CanonicalName: "Provider_FailureContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Duplicate_RegistrationContainer",

		CanonicalName: "Duplicate_RegistrationContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Proposal_ViolationContainer",

		CanonicalName: "Proposal_ViolationContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::Error_LineContainer",

		CanonicalName: "Error_LineContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Segment::SegmentContainer",

		CanonicalName: "SegmentContainer",

		OldPath: P1003,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::Slice::SliceContainer",

		CanonicalName: "SliceContainer",

		OldPath: P1004,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Log::SummaryContainer",

		CanonicalName: "SummaryContainer",

		OldPath: P1005,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::StepContainer",

		CanonicalName: "StepContainer",

		OldPath: P1006,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Model::DefinitionContainer",

		CanonicalName: "DefinitionContainer",

		OldPath: P1006,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::RequestContainer",

		CanonicalName: "RequestContainer",

		OldPath: P1007,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Binding::GateContainer",

		CanonicalName: "GateContainer",

		OldPath: P1007,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::PortsContainer",

		CanonicalName: "PortsContainer",

		OldPath: P1008,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Environment::GateContainer",

		CanonicalName: "GateContainer",

		OldPath: P1008,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::ProductionParity::Tests::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P1009,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Markdown::EntryContainer",

		CanonicalName: "EntryContainer",

		OldPath: P1010,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Markdown::DocumentContainer",

		CanonicalName: "DocumentContainer",

		OldPath: P1010,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::SummaryContainer",

		CanonicalName: "SummaryContainer",

		OldPath: P1011,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Step_ResultContainer",

		CanonicalName: "Step_ResultContainer",

		OldPath: P1011,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::Scenario_ReferenceContainer",

		CanonicalName: "Scenario_ReferenceContainer",

		OldPath: P1011,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Report::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P1011,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::ContextContainer",

		CanonicalName: "ContextContainer",

		OldPath: P1012,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Scenario::Runner::Run_ResultContainer",

		CanonicalName: "Run_ResultContainer",

		OldPath: P1012,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::MapPath::CandidateContainer",

		CanonicalName: "CandidateContainer",

		OldPath: P1013,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::ParseArgument::OptionsContainer",

		CanonicalName: "OptionsContainer",

		OldPath: P1014,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Serve::Request::RequestContainer",

		CanonicalName: "RequestContainer",

		OldPath: P1015,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Analysis::ServiceGraphAnalysisContainer",

		CanonicalName: "ServiceGraphAnalysisContainer",

		OldPath: P1016,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Bag::ServiceGraphBagContainer",

		CanonicalName: "ServiceGraphBagContainer",

		OldPath: P1017,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Derive::InputContainer",

		CanonicalName: "InputContainer",

		OldPath: P1018,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::DisabledImpactEntry::ServiceGraphDisabledImpactEntryContainer",

		CanonicalName: "ServiceGraphDisabledImpactEntryContainer",

		OldPath: P1019,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Graph::ServiceGraphGraphRowContainer",

		CanonicalName: "ServiceGraphGraphRowContainer",

		OldPath: P1020,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::ImportBindingContainer",

		CanonicalName: "ImportBindingContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::CallContainer",

		CanonicalName: "CallContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::CollectionCallContainer",

		CanonicalName: "CollectionCallContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::RegistrationContainer",

		CanonicalName: "RegistrationContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::UnresolvedContainer",

		CanonicalName: "UnresolvedContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DynamicContainer",

		CanonicalName: "DynamicContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::UnusedRegistrationContainer",

		CanonicalName: "UnusedRegistrationContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::UnusedServiceContainer",

		CanonicalName: "UnusedServiceContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DynamicOnlyServiceContainer",

		CanonicalName: "DynamicOnlyServiceContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateModuleContainer",

		CanonicalName: "DuplicateModuleContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::DuplicateContainer",

		CanonicalName: "DuplicateContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::MultiRegistrantContainer",

		CanonicalName: "MultiRegistrantContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::ExposedContainer",

		CanonicalName: "ExposedContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::TauriProviderContainer",

		CanonicalName: "TauriProviderContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::MissingProviderContainer",

		CanonicalName: "MissingProviderContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Model::FindingContainer",

		CanonicalName: "FindingContainer",

		OldPath: P1021,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Options::ServiceGraphOptionsRowContainer",

		CanonicalName: "ServiceGraphOptionsRowContainer",

		OldPath: P1022,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ParseFile::ParsedContainer",

		CanonicalName: "ParsedContainer",

		OldPath: P1023,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Profile::ServiceGraphProfileContainer",

		CanonicalName: "ServiceGraphProfileContainer",

		OldPath: P1024,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ProfileResult::PruneCandidateContainer",

		CanonicalName: "PruneCandidateContainer",

		OldPath: P1025,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::ProfileResult::ServiceGraphProfileResultContainer",

		CanonicalName: "ServiceGraphProfileResultContainer",

		OldPath: P1025,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Result::ServiceGraphResultRowContainer",

		CanonicalName: "ServiceGraphResultRowContainer",

		OldPath: P1026,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::FactsSummaryContainer",

		CanonicalName: "FactsSummaryContainer",

		OldPath: P1027,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::WorkbenchSummaryContainer",

		CanonicalName: "WorkbenchSummaryContainer",

		OldPath: P1027,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::BagSummaryContainer",

		CanonicalName: "BagSummaryContainer",

		OldPath: P1027,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::TauriSummaryContainer",

		CanonicalName: "TauriSummaryContainer",

		OldPath: P1027,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Summary::ServiceGraphSummaryRowContainer",

		CanonicalName: "ServiceGraphSummaryRowContainer",

		OldPath: P1027,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ServiceGraph::Tauri::ServiceGraphTauriContainer",

		CanonicalName: "ServiceGraphTauriContainer",

		OldPath: P1028,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TemplateCore::Model::TemplateCoreModelRowContainer",

		CanonicalName: "TemplateCoreModelRowContainer",

		OldPath: P1029,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TemplateCore::TsconfigCheck::Model::TsconfigCheckModelRowContainer",

		CanonicalName: "TsconfigCheckModelRowContainer",

		OldPath: P1030,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Transfer::File::TransferFileContainer",

		CanonicalName: "TransferFileContainer",

		OldPath: P1031,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Transfer::TransferTransferContainer",

		CanonicalName: "TransferTransferContainer",

		OldPath: P1032,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_ReferenceContainer",

		CanonicalName: "Gate_ReferenceContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Gate_InputContainer",

		CanonicalName: "Gate_InputContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Test_ReferenceContainer",

		CanonicalName: "Test_ReferenceContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Negative_ControlContainer",

		CanonicalName: "Negative_ControlContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Evidence_ReferenceContainer",

		CanonicalName: "Evidence_ReferenceContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "VerificationMatrix::Model::Probe_ReferenceContainer",

		CanonicalName: "Probe_ReferenceContainer",

		OldPath: P1033,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Relay::MainContext::SourceMainContext",

		CanonicalName: "SourceMainContext",

		OldPath: P793,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Relay::Routes::Literals::RoutesLiterals",

		CanonicalName: "RoutesLiterals",

		OldPath: P725,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Contract::Request::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::Extractor::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "DeriveEditor::Editor::Extract::Projection::PendingParameter::ProjectModelRow",

		CanonicalName: "ProjectModelRow",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Rust_Source::Token_Kind",

		CanonicalName: "Token_Kind",

		OldPath: P1034,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Rust_Source::Token_Row",

		CanonicalName: "Token_Row",

		OldPath: P1034,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Connective_Match_Arms::Match_Arm_Duplicate",

		CanonicalName: "Match_Arm_Duplicate",

		OldPath: P1035,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Domain_Names::Domain_Name",

		CanonicalName: "Domain_Name",

		OldPath: P1036,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Seal_Scratch::Seal_Pattern",

		CanonicalName: "Seal_Pattern",

		OldPath: P1037,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Maintain::Validate::Check::Store_Seal_Scratch::Allowed_Seal",

		CanonicalName: "Allowed_Seal",

		OldPath: P1037,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
