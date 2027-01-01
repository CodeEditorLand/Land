//! # Carrier::Ontology::Migration::Manifest::Substrate: Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates).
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

const P0: &str = "Substrate/Composite/Source/Carrier.rs";

const P1: &str =
	"Substrate/Composite/Source/Foundation/Coordinate/Coordinate.rs";

const P2: &str = "Substrate/Composite/Source/Foundation/Delta/Delta.rs";

const P3: &str =
	"Substrate/Composite/Source/Foundation/Native/Contract/Clock.rs";

const P4: &str =
	"Substrate/Composite/Source/Foundation/Native/Contract/Environment.rs";

const P5: &str =
	"Substrate/Composite/Source/Foundation/Native/Contract/Storage.rs";

const P6: &str =
	"Substrate/Composite/Source/Foundation/Native/Double/Empty_Environment.rs";

const P7: &str =
	"Substrate/Composite/Source/Foundation/Native/Double/Fixed_Clock.rs";

const P8: &str = "Substrate/Composite/Source/Foundation/Seal/Digest.rs";

const P9: &str = "Substrate/Composite/Source/Material/Assembly.rs";

const P10: &str = "Substrate/Composite/Source/Material/Material.rs";

const P11: &str = "Substrate/Composite/Source/Material/Provider/Empty.rs";

const P12: &str = "Substrate/Composite/Source/Material/Provider/Provider.rs";

const P13: &str =
	"Substrate/Composite/Source/Material/Provider/Qualification.rs";

const P14: &str =
	"Substrate/Composite/Source/Material/Provider/Value_Provider.rs";

const P15: &str = "Substrate/Composite/Source/Structure/Atlas/Atlas.rs";

const P16: &str = "Substrate/Composite/Source/Structure/Atlas/Node.rs";

const P17: &str = "Substrate/Composite/Source/Structure/Level/Level.rs";

const P18: &str = "Substrate/Composite/Source/Structure/Proposal/Proposal.rs";

const P19: &str = "Substrate/Composite/Source/Vocabulary/Catalogue/Division.rs";

const P20: &str = "Substrate/Composite/Source/Vocabulary/Dialect/Dialect.rs";

const P21: &str = "Substrate/Composite/Source/Vocabulary/Export/Export.rs";

const P22: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/All.rs";

const P23: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/Any.rs";

const P24: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/Not.rs";

const P25: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Contract/Predicate.rs";

const P26: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Contains.rs";

const P27: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Equals.rs";

const P28: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Prefix.rs";

const P29: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Suffix.rs";

const P30: &str = "Substrate/Composite/Source/Vocabulary/Version/Version.rs";

const P31: &str = "Substrate/Compositional/Source/Build/Build.rs";

const P32: &str = "Substrate/Compositional/Source/Carrier.rs";

const P33: &str = "Substrate/Compositional/Source/Cfg/Cfg.rs";

const P34: &str = "Substrate/Compositional/Source/Graph/Structure/Attribute.rs";

const P35: &str = "Substrate/Compositional/Source/Graph/Structure/Cell.rs";

const P36: &str =
	"Substrate/Compositional/Source/Graph/Structure/Connection.rs";

const P37: &str =
	"Substrate/Compositional/Source/Graph/Structure/Connective.rs";

const P38: &str =
	"Substrate/Compositional/Source/Graph/Structure/Fold_Error.rs";

const P39: &str = "Substrate/Compositional/Source/Graph/Structure/Port.rs";

const P40: &str = "Substrate/Compositional/Source/Graph/Vocabulary/Digest.rs";

const P41: &str = "Substrate/Compositional/Source/Graph/Vocabulary/Edge.rs";

const P42: &str = "Substrate/Compositional/Source/Graph/Vocabulary/Node.rs";

const P43: &str =
	"Substrate/Compositional/Source/Graph/Vocabulary/Port_Direction.rs";

const P44: &str =
	"Substrate/Compositional/Source/Graph/Vocabulary/Port_Kind.rs";

const P48: &str = "Substrate/Console/Source/Carrier.rs";

const P49: &str = "Substrate/Console/Source/DevLog/State/DedupState.rs";

const P50: &str = "Substrate/Constructive/Source/Carrier.rs";

const P51: &str =
	"Substrate/Constructive/Source/Registry/Contract/Registry_Render.rs";

const P52: &str =
	"Substrate/Constructive/Source/Registry/Contract/Registry_Spec.rs";

const P53: &str =
	"Substrate/Constructive/Source/Registry/Fixpoint/Settle/Tests.rs";

const P54: &str = "Substrate/Constructive/Source/Requirement/Binary.rs";

const P55: &str =
	"Substrate/Constructive/Source/Requirement/Declaration/Spec.rs";

const P56: &str = "Substrate/Constructive/Test/Binary/Support/Fixture.rs";

const P57: &str = "Substrate/Eliminate/Source/Carrier.rs";

const P58: &str = "Substrate/Eliminate/Source/Contract/Error.rs";

const P59: &str = "Substrate/Eliminate/Source/Contract/Language.rs";

const P60: &str = "Substrate/Eliminate/Source/Contract/Options.rs";

const P61: &str = "Substrate/Eliminate/Source/Contract/Result.rs";

const P62: &str = "Substrate/Eliminate/Source/Stage/Emit/Batch/Tests.rs";

const P63: &str = "Substrate/Eliminate/Source/Stage/Emit/Cache.rs";

const P64: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/Counter.rs";

const P65: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/FreeNames.rs";

const P66: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/Hazards.rs";

const P67: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/Scan.rs";

const P68: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Function/Forbidden.rs";

const P69: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Function/FreeBody.rs";

const P70: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Validator.rs";

const P71: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Count/ExprCounter.rs";

const P72: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Count/Pat_Binds.rs";

const P73: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live/Before/BeforeIdentifiers.rs";

const P74: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live/Collect/FreeIdentifierCollector.rs";

const P75: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Live/Move/MoveDetector.rs";

const P76: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/FreeNames.rs";

const P77: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/MentionCheck.rs";

const P78: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/Mentions.rs";

const P79: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/QuietCheck.rs";

const P80: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/EffectDetector.rs";

const P81: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/NodeCounter.rs";

const P82: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/UnsafeDetector.rs";

const P83: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Await/AwaitCheck.rs";

const P84: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Await/AwaitFinder.rs";

const P85: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Effect/Before.rs";

const P86: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Effect/Effects.rs";

const P87: &str =
	"Substrate/Eliminate/Source/Transform/Apply/PreservePass/Locator.rs";

const P88: &str =
	"Substrate/Eliminate/Source/Transform/Apply/PreservePass/Struct.rs";

const P89: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Replacer.rs";

const P90: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Struct.rs";

const P91: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Substitutor.rs";

const P92: &str = "Substrate/Eliminate/Source/Transform/Decide/Candidate.rs";

const P93: &str = "Substrate/Eliminate/Source/Transform/Decide/Eligible.rs";

const P94: &str = "Substrate/Eliminate/Source/Transform/Locate/Edit.rs";

const P95: &str =
	"Substrate/Eliminate/Source/Transform/Locate/Find/Struct_Finder.rs";

const P96: &str = "Substrate/Eliminate/Source/Transform/Locate/Find.rs";

const P97: &str =
	"Substrate/Eliminate/Test/Integration/Support/CompileSupport/ScratchDir.rs";

const P98: &str = "Substrate/Evidential/Source/Record/Row.rs";

const P99: &str = "Substrate/Evidential/Source/Record/Word/Enum.rs";

const P100: &str = "Substrate/Fact/Source/Library.rs";

const P101: &str = "Substrate/Factory/Lexeme/Source/Local/Request.rs";

const P102: &str = "Substrate/Factory/Lexeme/Source/Test/Support/Rng.rs";

const P103: &str = "Substrate/Factory/Source/Carrier.rs";

const P104: &str = "Substrate/Factory/Source/Declaration/Binding.rs";

const P105: &str = "Substrate/Factory/Source/Declaration/ErrorDeclaration.rs";

const P106: &str = "Substrate/Factory/Source/Declaration.rs";

const P107: &str = "Substrate/Factory/Source/Provider/Empty.rs";

const P108: &str = "Substrate/Factory/Source/Provider/Provider.rs";

const P109: &str = "Substrate/Factory/Source/Report/Manifest.rs";

const P110: &str = "Substrate/Factory/Source/Report/Record.rs";

const P111: &str = "Substrate/Factory/Source/Tree/Summary.rs";

const P112: &str = "Substrate/Factory/Test/Support/Defaults.rs";

const P113: &str = "Substrate/Factory/Test/Support/Flags.rs";

const P114: &str = "Substrate/Hosted/Source/Authorization.rs";

const P115: &str = "Substrate/Hosted/Source/Backoff/Policy.rs";

const P116: &str = "Substrate/Hosted/Source/Boundary/Descriptor.rs";

const P117: &str = "Substrate/Hosted/Source/Boundary/Error.rs";

const P118: &str = "Substrate/Hosted/Source/Boundary/Limit.rs";

const P119: &str = "Substrate/Hosted/Source/Boundary/Scan.rs";

const P120: &str = "Substrate/Hosted/Source/Cache/Bounded.rs";

const P121: &str = "Substrate/Hosted/Source/Cache/Collect.rs";

const P122: &str = "Substrate/Hosted/Source/Cache/Entry.rs";

const P123: &str = "Substrate/Hosted/Source/Cache/Key.rs";

const P124: &str = "Substrate/Hosted/Source/Cache/Layout.rs";

const P125: &str = "Substrate/Hosted/Source/Cache/Lease.rs";

const P126: &str = "Substrate/Hosted/Source/Cache/Limits.rs";

const P127: &str = "Substrate/Hosted/Source/Cache/Lock.rs";

const P128: &str = "Substrate/Hosted/Source/Cache/Manager.rs";

const P129: &str = "Substrate/Hosted/Source/Cache/Metadata.rs";

const P130: &str = "Substrate/Hosted/Source/Cache/Metrics.rs";

const P131: &str = "Substrate/Hosted/Source/Cache/Object.rs";

const P132: &str = "Substrate/Hosted/Source/Cache/Policy.rs";

const P133: &str = "Substrate/Hosted/Source/Cache/Stats.rs";

const P134: &str = "Substrate/Hosted/Source/Cache/Usage.rs";

const P135: &str = "Substrate/Hosted/Source/Certificate.rs";

const P136: &str = "Substrate/Hosted/Source/Coverage/Error.rs";

const P137: &str = "Substrate/Hosted/Source/Debounce/Arm.rs";

const P138: &str = "Substrate/Hosted/Source/Debounce/Coalescer.rs";

const P139: &str = "Substrate/Hosted/Source/Debounce/Dispose_Outcome.rs";

const P140: &str = "Substrate/Hosted/Source/Debounce/Options.rs";

const P141: &str = "Substrate/Hosted/Source/Debounce/Stats.rs";

const P142: &str = "Substrate/Hosted/Source/Debounce/Submit_Outcome.rs";

const P143: &str = "Substrate/Hosted/Source/Debounce/Tick_Outcome.rs";

const P144: &str = "Substrate/Hosted/Source/Debounce/Timer.rs";

const P145: &str = "Substrate/Hosted/Source/Derivation/Drift.rs";

const P146: &str = "Substrate/Hosted/Source/Derivation/Incremental.rs";

const P147: &str = "Substrate/Hosted/Source/Derivation.rs";

const P148: &str = "Substrate/Hosted/Source/Diagnostic/Log.rs";

const P149: &str = "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs";

const P150: &str = "Substrate/Hosted/Source/Diagnostic.rs";

const P151: &str = "Substrate/Hosted/Source/Dictionary/Error.rs";

const P152: &str = "Substrate/Hosted/Source/Digest/Fnv64/Value.rs";

const P153: &str = "Substrate/Hosted/Source/Digest/Rows.rs";

const P154: &str = "Substrate/Hosted/Source/Digest/Stream.rs";

const P155: &str = "Substrate/Hosted/Source/Environment/Baked.rs";

const P156: &str = "Substrate/Hosted/Source/Environment/Registry.rs";

const P157: &str =
	"Substrate/Hosted/Source/Environment/Toolchain/Descriptor.rs";

const P158: &str =
	"Substrate/Hosted/Source/Environment/Toolchain/Diagnostic.rs";

const P159: &str =
	"Substrate/Hosted/Source/Environment/Toolchain/Requirement.rs";

const P160: &str =
	"Substrate/Hosted/Source/Environment/Toolchain/Resolution.rs";

const P161: &str = "Substrate/Hosted/Source/Environment/Toolchain/Tool.rs";

const P162: &str = "Substrate/Hosted/Source/Environment/Toolchain/Version.rs";

const P163: &str = "Substrate/Hosted/Source/ErrorTaxonomy.rs";

const P164: &str = "Substrate/Hosted/Source/Execution/BestEffort/Attempt.rs";

const P165: &str = "Substrate/Hosted/Source/Execution/BestEffort/Attempted.rs";

const P166: &str = "Substrate/Hosted/Source/Execution/BestEffort/Metrics.rs";

const P167: &str = "Substrate/Hosted/Source/Execution/BestEffort/Outcome.rs";

const P168: &str =
	"Substrate/Hosted/Source/Execution/BestEffort/OutcomeKind.rs";

const P169: &str = "Substrate/Hosted/Source/Execution/BestEffort/Retryable.rs";

const P170: &str =
	"Substrate/Hosted/Source/Execution/BestEffort/RetryPolicy.rs";

const P171: &str = "Substrate/Hosted/Source/Execution/BestEffort/Skip.rs";

const P172: &str = "Substrate/Hosted/Source/Execution/Handle.rs";

const P173: &str = "Substrate/Hosted/Source/Execution/InLane.rs";

const P174: &str = "Substrate/Hosted/Source/Execution/Lane.rs";

const P175: &str = "Substrate/Hosted/Source/Execution/Metrics.rs";

const P176: &str = "Substrate/Hosted/Source/Execution/Recovery/Action.rs";

const P177: &str = "Substrate/Hosted/Source/Execution/Recovery/Decision.rs";

const P178: &str =
	"Substrate/Hosted/Source/Execution/Recovery/Failure_Class.rs";

const P179: &str = "Substrate/Hosted/Source/Execution/Recovery/Idempotency.rs";

const P180: &str = "Substrate/Hosted/Source/Execution/Recovery/Jitter.rs";

const P181: &str =
	"Substrate/Hosted/Source/Execution/Recovery/OperationClass.rs";

const P182: &str = "Substrate/Hosted/Source/Execution/Recovery/Policy.rs";

const P183: &str = "Substrate/Hosted/Source/Execution/Recovery/Policy_Row.rs";

const P184: &str = "Substrate/Hosted/Source/Execution/Recovery/Retryability.rs";

const P185: &str = "Substrate/Hosted/Source/Execution/Spawn.rs";

const P186: &str = "Substrate/Hosted/Source/Execution/Topology.rs";

const P187: &str = "Substrate/Hosted/Source/Execution/Worker.rs";

const P188: &str = "Substrate/Hosted/Source/ExtensionCompatibility.rs";

const P189: &str = "Substrate/Hosted/Source/ExtensionManifest.rs";

const P190: &str = "Substrate/Hosted/Source/FactScan/Configuration.rs";

const P191: &str = "Substrate/Hosted/Source/FactScan/Lock/Exclusive.rs";

const P192: &str = "Substrate/Hosted/Source/FactScan/Metrics.rs";

const P193: &str = "Substrate/Hosted/Source/FactScan/Record.rs";

const P194: &str = "Substrate/Hosted/Source/FactScan/Stats.rs";

const P195: &str = "Substrate/Hosted/Source/FactSnapshot.rs";

const P196: &str = "Substrate/Hosted/Source/File/CopyChanged.rs";

const P197: &str = "Substrate/Hosted/Source/File/Port/Async.rs";

const P198: &str = "Substrate/Hosted/Source/File/Port/Entry.rs";

const P199: &str = "Substrate/Hosted/Source/File/Port/Entry_Kind.rs";

const P200: &str = "Substrate/Hosted/Source/File/Port/Error.rs";

const P201: &str = "Substrate/Hosted/Source/File/Port/Kind.rs";

const P202: &str = "Substrate/Hosted/Source/File/Port/Local.rs";

const P203: &str = "Substrate/Hosted/Source/File/Port/Metadata.rs";

const P204: &str = "Substrate/Hosted/Source/File/Port/Provider.rs";

const P205: &str = "Substrate/Hosted/Source/File/Port/Remote.rs";

const P206: &str = "Substrate/Hosted/Source/File/Port/Request.rs";

const P207: &str = "Substrate/Hosted/Source/File/Port/Response.rs";

const P208: &str = "Substrate/Hosted/Source/File/Port/Virtual.rs";

const P209: &str = "Substrate/Hosted/Source/File/Port/Watch.rs";

const P210: &str = "Substrate/Hosted/Source/File/Transaction.rs";

const P211: &str = "Substrate/Hosted/Source/Glob/Cache.rs";

const P212: &str = "Substrate/Hosted/Source/Glob/Compile.rs";

const P213: &str = "Substrate/Hosted/Source/HTML/Attribute.rs";

const P214: &str = "Substrate/Hosted/Source/Identity.rs";

const P215: &str = "Substrate/Hosted/Source/Map/Error.rs";

const P216: &str = "Substrate/Hosted/Source/Markdown/Table/Align.rs";

const P217: &str =
	"Substrate/Hosted/Source/Markdown/Table/Format/Markup/Node.rs";

const P218: &str = "Substrate/Hosted/Source/Markdown/Table/Table.rs";

const P219: &str = "Substrate/Hosted/Source/Object/Dom.rs";

const P220: &str = "Substrate/Hosted/Source/Object/Entry.rs";

const P221: &str = "Substrate/Hosted/Source/Object/Key.rs";

const P222: &str = "Substrate/Hosted/Source/Object/Owner.rs";

const P223: &str = "Substrate/Hosted/Source/Object/Registry.rs";

const P224: &str = "Substrate/Hosted/Source/Object/Rejection.rs";

const P225: &str = "Substrate/Hosted/Source/Persistence/Change.rs";

const P226: &str = "Substrate/Hosted/Source/Persistence/Error.rs";

const P227: &str = "Substrate/Hosted/Source/Persistence/Options.rs";

const P228: &str = "Substrate/Hosted/Source/Persistence/Record.rs";

const P229: &str = "Substrate/Hosted/Source/Persistence/Schema.rs";

const P230: &str = "Substrate/Hosted/Source/Persistence/Store.rs";

const P231: &str = "Substrate/Hosted/Source/Platform/Memory.rs";

const P232: &str = "Substrate/Hosted/Source/Platform/Process/Supervisor/Child_Specification.rs";

const P233: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Log_Record.rs";

const P234: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Readiness_Probe.rs";

const P235: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Restart_Policy.rs";

const P236: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Runtime.rs";

const P237: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Supervisor_Event.rs";

const P238: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Supervisor_State.rs";

const P239: &str = "Substrate/Hosted/Source/Platform/Process/Usage.rs";

const P240: &str = "Substrate/Hosted/Source/Platform/Process.rs";

const P241: &str = "Substrate/Hosted/Source/Platform/Retry_Lock.rs";

const P242: &str = "Substrate/Hosted/Source/Predicate/Evaluation.rs";

const P243: &str = "Substrate/Hosted/Source/Predicate.rs";

const P244: &str = "Substrate/Hosted/Source/Process/Capture.rs";

const P245: &str = "Substrate/Hosted/Source/Process/Child.rs";

const P246: &str = "Substrate/Hosted/Source/Process/Error.rs";

const P247: &str = "Substrate/Hosted/Source/Process/Outcome.rs";

const P248: &str = "Substrate/Hosted/Source/Process/Output.rs";

const P249: &str = "Substrate/Hosted/Source/Process/Run.rs";

const P250: &str = "Substrate/Hosted/Source/Process/Specification.rs";

const P251: &str = "Substrate/Hosted/Source/Process/Status.rs";

const P252: &str = "Substrate/Hosted/Source/Process/Stdin.rs";

const P253: &str = "Substrate/Hosted/Source/Process/Terminate.rs";

const P254: &str = "Substrate/Hosted/Source/Provenance/Emit.rs";

const P255: &str = "Substrate/Hosted/Source/Provenance/Parse.rs";

const P256: &str = "Substrate/Hosted/Source/Regex/Compile/Options.rs";

const P257: &str = "Substrate/Hosted/Source/Registration/Broker.rs";

const P258: &str = "Substrate/Hosted/Source/Registration/Entry.rs";

const P259: &str = "Substrate/Hosted/Source/Registration/Key.rs";

const P260: &str = "Substrate/Hosted/Source/Registration/Key_Kind.rs";

const P261: &str = "Substrate/Hosted/Source/Registration/Outcome.rs";

const P262: &str = "Substrate/Hosted/Source/Registration/Refusal.rs";

const P263: &str = "Substrate/Hosted/Source/Registration/Refusal_Kind.rs";

const P264: &str = "Substrate/Hosted/Source/Remap/AffinePacking.rs";

const P265: &str = "Substrate/Hosted/Source/Remap/AssociativeCombine.rs";

const P266: &str = "Substrate/Hosted/Source/Remap/BitSwizzle.rs";

const P267: &str = "Substrate/Hosted/Source/Remap/Collision.rs";

const P268: &str = "Substrate/Hosted/Source/Remap/CollisionPolicy.rs";

const P269: &str = "Substrate/Hosted/Source/Remap/Combine.rs";

const P270: &str = "Substrate/Hosted/Source/Remap/CommutativeCombine.rs";

const P271: &str = "Substrate/Hosted/Source/Remap/ComponentProduct.rs";

const P272: &str = "Substrate/Hosted/Source/Remap/Compose.rs";

const P273: &str = "Substrate/Hosted/Source/Remap/ContiguousModulo.rs";

const P274: &str = "Substrate/Hosted/Source/Remap/DenseView.rs";

const P275: &str = "Substrate/Hosted/Source/Remap/Entry.rs";

const P276: &str = "Substrate/Hosted/Source/Remap/EntryDescriptor.rs";

const P277: &str = "Substrate/Hosted/Source/Remap/FoldOrder.rs";

const P278: &str = "Substrate/Hosted/Source/Remap/FullRankAffine.rs";

const P279: &str = "Substrate/Hosted/Source/Remap/Grouped.rs";

const P280: &str = "Substrate/Hosted/Source/Remap/KeepKey.rs";

const P281: &str = "Substrate/Hosted/Source/Remap/Key.rs";

const P282: &str = "Substrate/Hosted/Source/Remap/Layout.rs";

const P283: &str = "Substrate/Hosted/Source/Remap/LiftKeyMap.rs";

const P284: &str = "Substrate/Hosted/Source/Remap/MapKey.rs";

const P285: &str = "Substrate/Hosted/Source/Remap/MonotoneAffine.rs";

const P286: &str = "Substrate/Hosted/Source/Remap/Parallel/DenseKey.rs";

const P287: &str = "Substrate/Hosted/Source/Remap/Parallel/ScatterSparse.rs";

const P288: &str = "Substrate/Hosted/Source/Remap/Parallel.rs";

const P289: &str = "Substrate/Hosted/Source/Remap/Permute.rs";

const P290: &str = "Substrate/Hosted/Source/Remap/Project.rs";

const P291: &str = "Substrate/Hosted/Source/Remap/ProjectError.rs";

const P292: &str = "Substrate/Hosted/Source/Remap/Refusal.rs";

const P293: &str = "Substrate/Hosted/Source/Remap/RefusalReason.rs";

const P294: &str = "Substrate/Hosted/Source/Remap/RemapDescriptor.rs";

const P295: &str = "Substrate/Hosted/Source/Remap/RemapError.rs";

const P296: &str = "Substrate/Hosted/Source/Remap/RepairHint.rs";

const P297: &str = "Substrate/Hosted/Source/Remap/Scanned.rs";

const P298: &str = "Substrate/Hosted/Source/Remap/StructuralInjectivity.rs";

const P299: &str = "Substrate/Hosted/Source/Remap/StructuralProof.rs";

const P300: &str = "Substrate/Hosted/Source/Remap/Truncate.rs";

const P301: &str = "Substrate/Hosted/Source/Remap/Verified.rs";

const P302: &str = "Substrate/Hosted/Source/Remap/Widen.rs";

const P303: &str = "Substrate/Hosted/Source/Remap/WidenBy.rs";

const P304: &str = "Substrate/Hosted/Source/Scan/Cache.rs";

const P305: &str = "Substrate/Hosted/Source/Scan/Metrics.rs";

const P306: &str = "Substrate/Hosted/Source/Scan/Options.rs";

const P307: &str = "Substrate/Hosted/Source/Scan/Tree.rs";

const P308: &str = "Substrate/Hosted/Source/SessionScope.rs";

const P309: &str = "Substrate/Hosted/Source/Stage/Budget.rs";

const P310: &str = "Substrate/Hosted/Source/Stage/Cache.rs";

const P311: &str = "Substrate/Hosted/Source/Stage.rs";

const P312: &str = "Substrate/Hosted/Source/Template/Mode.rs";

const P313: &str = "Substrate/Hosted/Source/Text/Builder.rs";

const P314: &str = "Substrate/Hosted/Source/Time/Clock.rs";

const P315: &str = "Substrate/Hosted/Source/Time/Manual_Clock.rs";

const P316: &str = "Substrate/Hosted/Source/Time/Scope.rs";

const P317: &str = "Substrate/Hosted/Source/Time/Sleep.rs";

const P318: &str = "Substrate/Hosted/Source/Time/System_Clock.rs";

const P319: &str = "Substrate/Hosted/Source/Watch/Adapter.rs";

const P320: &str = "Substrate/Hosted/Source/Watch/Event.rs";

const P321: &str = "Substrate/Hosted/Source/Watch/Kind.rs";

const P322: &str = "Substrate/Hosted/Source/Watch/Session.rs";

const P323: &str = "Substrate/Hosted/Source/Watch/Submit_Outcome.rs";

const P324: &str = "Substrate/Hosted/Source/Watch/Tick_Outcome.rs";

const P325: &str = "Substrate/Hosted/Source/Workspace.rs";

const P326: &str = "Substrate/Hosted/Test/Cache.rs";

const P327: &str = "Substrate/Hosted/Test/Derivation.rs";

const P328: &str = "Substrate/Hosted/Test/ExecutionSizing.rs";

const P329: &str = "Substrate/Hosted/Test/FactScan.rs";

const P330: &str = "Substrate/Hosted/Test/Remap.rs";

const P331: &str = "Substrate/Hosted/Test/StageCache.rs";

const P332: &str = "Substrate/Identity/Source/BuildInfo/Input.rs";

const P333: &str = "Substrate/Identity/Source/BuildInfo/Model.rs";

const P334: &str = "Substrate/Identity/Source/Canonical/sealed.rs";

const P335: &str = "Substrate/Identity/Source/Canonical.rs";

const P336: &str = "Substrate/Identity/Source/Configuration.rs";

const P337: &str = "Substrate/Identity/Source/Coverage/Wire.rs";

const P338: &str = "Substrate/Identity/Source/Coverage.rs";

const P339: &str = "Substrate/Identity/Source/Digest.rs";

const P340: &str = "Substrate/Identity/Source/Domain/Name/Type.rs";

const P341: &str = "Substrate/Identity/Source/Domain/Question.rs";

const P342: &str = "Substrate/Identity/Source/Error.rs";

const P343: &str = "Substrate/Identity/Source/Evidence.rs";

const P344: &str = "Substrate/Identity/Source/Inventory/Class.rs";

const P345: &str = "Substrate/Identity/Source/Inventory/Environment.rs";

const P346: &str = "Substrate/Identity/Source/Inventory/Tests.rs";

const P347: &str = "Substrate/Identity/Source/Inventory.rs";

const P348: &str = "Substrate/Identity/Source/Library.rs";

const P349: &str = "Substrate/Identity/Source/Profile.rs";

const P350: &str = "Substrate/Identity/Source/Render/Address.rs";

const P351: &str = "Substrate/Identity/Source/Render/Projection.rs";

const P352: &str = "Substrate/Identity/Source/Schema.rs";

const P353: &str = "Substrate/Identity/Source/Snapshot/Entry.rs";

const P354: &str = "Substrate/Identity/Source/Snapshot/Tree.rs";

const P355: &str = "Substrate/Identity/Source/Snapshot.rs";

const P356: &str = "Substrate/Kernel/Source/Algebra.rs";

const P357: &str = "Substrate/Kernel/Source/Carried.rs";

const P358: &str = "Substrate/Kernel/Source/Coalgebra.rs";

const P359: &str = "Substrate/Kernel/Source/Fix/Error.rs";

const P360: &str = "Substrate/Kernel/Source/For.rs";

const P361: &str = "Substrate/Kernel/Source/Group.rs";

const P362: &str = "Substrate/Kernel/Source/Identity/Digest.rs";

const P363: &str = "Substrate/Kernel/Source/Lens.rs";

const P364: &str = "Substrate/Kernel/Source/Optional.rs";

const P365: &str = "Substrate/Kernel/Source/Position.rs";

const P366: &str = "Substrate/Kernel/Source/Recursor.rs";

const P367: &str = "Substrate/Kernel/Source/Refusal/Kind.rs";

const P368: &str = "Substrate/Kernel/Source/Refusal.rs";

const P369: &str = "Substrate/Kernel/Source/Shape.rs";

const P370: &str = "Substrate/Kernel/Test/Support/Algebra/Arity.rs";

const P371: &str = "Substrate/Kernel/Test/Support/Algebra/Count.rs";

const P372: &str = "Substrate/Kernel/Test/Support/Lens/Person.rs";

const P373: &str = "Substrate/Kernel/Test/Support/Recursor/Double.rs";

const P374: &str = "Substrate/Kernel/Test/Support/Recursor/Refuse.rs";

const P375: &str = "Substrate/Lexical/Source/Carrier.rs";

const P376: &str = "Substrate/Lexical/Source/Declare/Block/Body.rs";

const P377: &str = "Substrate/Lexical/Source/Declare/Block/Declaration.rs";

const P378: &str = "Substrate/Lexical/Source/Declare/Block/Step.rs";

const P379: &str = "Substrate/Lexical/Source/Declare/Block.rs";

const P380: &str = "Substrate/Lexical/Source/Declare/Cursor.rs";

const P381: &str = "Substrate/Lexical/Source/Declare/Folder.rs";

const P382: &str = "Substrate/Lexical/Source/Declare/Index.rs";

const P383: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token/Delimiter.rs";

const P384: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token/Kind.rs";

const P385: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token/Leaf.rs";

const P386: &str = "Substrate/Lexical/Source/Lexeme/Piece/Tree/Group.rs";

const P387: &str = "Substrate/Lexical/Source/Lexeme/Piece.rs";

const P388: &str = "Substrate/Lexical/Source/Pipeline/Expand/Step.rs";

const P389: &str = "Substrate/Lexical/Source/Pipeline/Table/Atom.rs";

const P390: &str = "Substrate/Lexical/Source/Pipeline/Table/Shape.rs";

const P391: &str = "Substrate/Lexical/Source/Pipeline/Table.rs";

const P392: &str = "Substrate/Operational/Source/Activation/Activation.rs";

const P393: &str = "Substrate/Operational/Source/Activation/Cue.rs";

const P394: &str = "Substrate/Operational/Source/Activation/Guard.rs";

const P395: &str = "Substrate/Operational/Source/Activation/Invocation.rs";

const P396: &str = "Substrate/Operational/Source/Activation/Machine.rs";

const P397: &str = "Substrate/Operational/Source/Activation/Outcome.rs";

const P398: &str = "Substrate/Operational/Source/Activation/Reason.rs";

const P399: &str = "Substrate/Operational/Source/Activation/Receipt.rs";

const P400: &str = "Substrate/Operational/Source/Activation/State.rs";

const P401: &str = "Substrate/Operational/Source/Carrier.rs";

const P402: &str = "Substrate/Operational/Source/Context/Restore.rs";

const P403: &str = "Substrate/Operational/Source/Context/Type.rs";

const P404: &str = "Substrate/Projective/Source/Carrier.rs";

const P405: &str = "Substrate/Projective/Source/Render/Cell.rs";

const P406: &str = "Substrate/Projective/Source/Render/Column.rs";

const P407: &str = "Substrate/Projective/Source/Render/Plan.rs";

const P408: &str = "Substrate/Projective/Test/File/Scratch.rs";

const P409: &str = "Substrate/Pulse/Source/Capture/Null.rs";

const P410: &str = "Substrate/Pulse/Source/Capture/Ring.rs";

const P411: &str = "Substrate/Pulse/Source/Capture/Trait.rs";

const P412: &str = "Substrate/Pulse/Source/Carrier.rs";

const P413: &str = "Substrate/Pulse/Source/Record/Entry.rs";

const P414: &str = "Substrate/Pulse/Source/Record/Watch.rs";

const P415: &str = "Substrate/Pulse/Source/Span.rs";

const P416: &str = "Substrate/Reactive/Source/Carrier.rs";

const P417: &str = "Substrate/Reactor/Source/Actor/Outbox.rs";

const P418: &str = "Substrate/Reactor/Source/Actor/Proactor.rs";

const P419: &str = "Substrate/Reactor/Source/Actor/ProactorHandle.rs";

const P420: &str = "Substrate/Reactor/Source/Actor/Reactor.rs";

const P421: &str = "Substrate/Reactor/Source/Actor/ReactorHandle.rs";

const P422: &str = "Substrate/Reactor/Source/BytePort.rs";

const P423: &str = "Substrate/Reactor/Source/ByteRing.rs";

const P424: &str = "Substrate/Reactor/Source/Capability/Capability.rs";

const P425: &str = "Substrate/Reactor/Source/Capability/CapabilitySet.rs";

const P426: &str = "Substrate/Reactor/Source/Capability/Coverage.rs";

const P427: &str = "Substrate/Reactor/Source/Capability/Fallback.rs";

const P428: &str = "Substrate/Reactor/Source/Capability/Plan.rs";

const P429: &str = "Substrate/Reactor/Source/Capability/Requirement.rs";

const P430: &str = "Substrate/Reactor/Source/Capability/Resolution.rs";

const P431: &str = "Substrate/Reactor/Source/Capability/Route.rs";

const P432: &str = "Substrate/Reactor/Source/Codec/CodecError.rs";

const P433: &str = "Substrate/Reactor/Source/Codec/Shape.rs";

const P434: &str = "Substrate/Reactor/Source/Conformance/Certificate.rs";

const P435: &str = "Substrate/Reactor/Source/Conformance/CertificateKind.rs";

const P436: &str = "Substrate/Reactor/Source/Conformance/Check.rs";

const P437: &str = "Substrate/Reactor/Source/Conformance/OracleKind.rs";

const P438: &str = "Substrate/Reactor/Source/Conformance/Report.rs";

const P439: &str = "Substrate/Reactor/Source/Conformance/Suite.rs";

const P440: &str = "Substrate/Reactor/Source/Conformance/Verdict.rs";

const P441: &str = "Substrate/Reactor/Source/Coverage/Classification.rs";

const P442: &str = "Substrate/Reactor/Source/Coverage/Confidence.rs";

const P443: &str = "Substrate/Reactor/Source/Coverage/CoveragePlan.rs";

const P444: &str = "Substrate/Reactor/Source/Coverage/CoverageReport.rs";

const P445: &str = "Substrate/Reactor/Source/Coverage/Decision.rs";

const P446: &str = "Substrate/Reactor/Source/Coverage/Flags.rs";

const P447: &str = "Substrate/Reactor/Source/Coverage/GapEntry.rs";

const P448: &str = "Substrate/Reactor/Source/Coverage/GapRing.rs";

const P449: &str = "Substrate/Reactor/Source/Coverage/Policy.rs";

const P450: &str = "Substrate/Reactor/Source/Coverage/RouteCounts.rs";

const P451: &str = "Substrate/Reactor/Source/Coverage/Rule.rs";

const P452: &str = "Substrate/Reactor/Source/Coverage/RuleKind.rs";

const P453: &str = "Substrate/Reactor/Source/Job/CancelToken.rs";

const P454: &str = "Substrate/Reactor/Source/Job/Command.rs";

const P455: &str = "Substrate/Reactor/Source/Job/Counters.rs";

const P456: &str = "Substrate/Reactor/Source/Job/Event.rs";

const P457: &str = "Substrate/Reactor/Source/Job/Flight.rs";

const P458: &str = "Substrate/Reactor/Source/Job/Forward.rs";

const P459: &str = "Substrate/Reactor/Source/Job/Handle.rs";

const P460: &str = "Substrate/Reactor/Source/Job/JobError.rs";

const P461: &str = "Substrate/Reactor/Source/Job/Options.rs";

const P462: &str = "Substrate/Reactor/Source/Job/Record.rs";

const P463: &str = "Substrate/Reactor/Source/Job/RecordCause.rs";

const P464: &str = "Substrate/Reactor/Source/Job/RecordKind.rs";

const P465: &str = "Substrate/Reactor/Source/Job/Session.rs";

const P466: &str = "Substrate/Reactor/Source/Job/Snapshot.rs";

const P467: &str = "Substrate/Reactor/Source/Latest.rs";

const P468: &str = "Substrate/Reactor/Source/Operation/AttemptPolicy.rs";

const P469: &str = "Substrate/Reactor/Source/Operation/Completion.rs";

const P470: &str = "Substrate/Reactor/Source/Operation/CompletionStatus.rs";

const P471: &str = "Substrate/Reactor/Source/Operation/Inner.rs";

const P472: &str = "Substrate/Reactor/Source/Operation/Metrics.rs";

const P473: &str = "Substrate/Reactor/Source/Operation/MetricsSnapshot.rs";

const P474: &str = "Substrate/Reactor/Source/Operation/OperationError.rs";

const P475: &str = "Substrate/Reactor/Source/Operation/OperationHandle.rs";

const P476: &str = "Substrate/Reactor/Source/Operation/Operations.rs";

const P477: &str = "Substrate/Reactor/Source/Operation/Outcome.rs";

const P478: &str = "Substrate/Reactor/Source/Operation/Pending.rs";

const P479: &str = "Substrate/Reactor/Source/Operation/Registry.rs";

const P480: &str = "Substrate/Reactor/Source/Operation/Step.rs";

const P481: &str = "Substrate/Reactor/Source/Operation/SubmitError.rs";

const P482: &str = "Substrate/Reactor/Source/Port.rs";

const P483: &str = "Substrate/Reactor/Source/RequestSlab.rs";

const P484: &str = "Substrate/Reactor/Source/Ring.rs";

const P485: &str = "Substrate/Reactor/Source/Routing/Candidate.rs";

const P486: &str = "Substrate/Reactor/Source/Routing/Contract.rs";

const P487: &str = "Substrate/Reactor/Source/Routing/Decision.rs";

const P488: &str = "Substrate/Reactor/Source/Routing/Endpoint.rs";

const P489: &str = "Substrate/Reactor/Source/Routing/EndpointStats.rs";

const P490: &str = "Substrate/Reactor/Source/Routing/Fidelity.rs";

const P491: &str = "Substrate/Reactor/Source/Routing/Health.rs";

const P492: &str = "Substrate/Reactor/Source/Routing/Kind.rs";

const P493: &str = "Substrate/Reactor/Source/Routing/Ledger.rs";

const P494: &str = "Substrate/Reactor/Source/Routing/Observation.rs";

const P495: &str = "Substrate/Reactor/Source/Routing/ObservationReport.rs";

const P496: &str = "Substrate/Reactor/Source/Routing/Plan.rs";

const P497: &str = "Substrate/Reactor/Source/Routing/PlanReport.rs";

const P498: &str = "Substrate/Reactor/Source/Routing/Policy.rs";

const P499: &str = "Substrate/Reactor/Source/Routing/ResultKind.rs";

const P500: &str = "Substrate/Reactor/Source/Routing/Route.rs";

const P501: &str = "Substrate/Reactor/Source/Routing/Router.rs";

const P502: &str = "Substrate/Reactor/Source/Schema/Descriptor.rs";

const P503: &str = "Substrate/Reactor/Source/Schema/DescriptorKind.rs";

const P504: &str = "Substrate/Reactor/Source/Schema/Mechanism.rs";

const P505: &str = "Substrate/Reactor/Source/Schema/Param.rs";

const P506: &str = "Substrate/Reactor/Source/Schema/Plane.rs";

const P507: &str = "Substrate/Reactor/Source/Schema/ReturnKind.rs";

const P508: &str = "Substrate/Reactor/Source/Schema/Schema.rs";

const P509: &str = "Substrate/Reactor/Source/Schema/SchemaSummary.rs";

const P510: &str = "Substrate/Reactor/Source/Schema/Signature/Parse.rs";

const P511: &str = "Substrate/Reactor/Source/Schema/Signature.rs";

const P512: &str = "Substrate/Reactor/Source/Scratch.rs";

const P513: &str = "Substrate/Reactor/Source/Supervisor/ChildExit.rs";

const P514: &str = "Substrate/Reactor/Source/Supervisor/ChildID.rs";

const P515: &str = "Substrate/Reactor/Source/Supervisor/ChildOutcome.rs";

const P516: &str = "Substrate/Reactor/Source/Supervisor/RestartPolicy.rs";

const P517: &str = "Substrate/Reactor/Source/Supervisor.rs";

const P518: &str =
	"Substrate/Reactor/Test/Round/Actor_Orders_Replies_And_Batches.rs";

const P519: &str = "Substrate/Reactor/Test/Round/API_Surface.rs";

const P520: &str =
	"Substrate/Reactor/Test/Round/BestEffort_Degrades_Predictably.rs";

const P521: &str =
	"Substrate/Reactor/Test/Round/Operation_Metrics_And_Retries.rs";

const P522: &str = "Substrate/Reactor/Test/Round/Operation_Support.rs";

const P523: &str =
	"Substrate/Reactor/Test/Round/Proactor_Orders_And_Batches.rs";

const P524: &str =
	"Substrate/Reactor/Test/Round/Ring_Helpers_And_Properties.rs";

const P525: &str =
	"Substrate/Reactor/Test/Round/Supervisor_Supervises_Children.rs";

const P526: &str = "Substrate/Spatial/Source/Carrier.rs";

const P527: &str = "Substrate/Spatial/Source/Query/Row/Keyed_Row.rs";

const P528: &str = "Substrate/Spatial/Source/Query/Row/Link_Row.rs";

const P529: &str = "Substrate/Spatial/Source/Query/Row/Path_Row.rs";

const P530: &str = "Substrate/Spatial/Source/Reflow/Row.rs";

const P531: &str = "Substrate/Spatial/Test/Query/Support/KeyedItem.rs";

const P532: &str = "Substrate/Spatial/Test/Query/Support/LinkItem.rs";

const P533: &str = "Substrate/Spatial/Test/Query/Support/PathItem.rs";

const P534: &str = "Substrate/Spatial/Test/Reflow/Support/Record.rs";

const P535: &str = "Substrate/Store/Source/Build/Check/Diagnostic.rs";

const P536: &str = "Substrate/Store/Source/Build/Emit/Cell_Token.rs";

const P537: &str = "Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs";

const P538: &str = "Substrate/Store/Source/Build/Freeze/Platform/Source.rs";

const P539: &str = "Substrate/Store/Source/Build/Freeze/Platform/Values.rs";

const P540: &str = "Substrate/Store/Source/Build/Generation/Artifact/Kind.rs";

const P541: &str =
	"Substrate/Store/Source/Build/Generation/Artifact/Machine.rs";

const P542: &str =
	"Substrate/Store/Source/Build/Generation/Effect/Apply/Outcome.rs";

const P543: &str =
	"Substrate/Store/Source/Build/Generation/Effect/Apply/Stage.rs";

const P544: &str = "Substrate/Store/Source/Build/Generation/Effect.rs";

const P545: &str = "Substrate/Store/Source/Build/Manifest.rs";

const P546: &str = "Substrate/Store/Source/Cache/FactScan/Record.rs";

const P547: &str = "Substrate/Store/Source/Cache/FactScan/Session.rs";

const P548: &str = "Substrate/Store/Source/Cache/FactScan/Shard/Enum.rs";

const P549: &str = "Substrate/Store/Source/Cache/FactScan/Shard/Migrate.rs";

const P550: &str = "Substrate/Store/Source/Cache/FactScan/Shard/Session.rs";

const P551: &str = "Substrate/Store/Source/Contract/Schema/Hole.rs";

const P552: &str = "Substrate/Store/Source/Contract/Schema.rs";

const P553: &str = "Substrate/Store/Source/Contract/Service.rs";

const P554: &str = "Substrate/Store/Source/Derived/Codec.rs";

const P555: &str = "Substrate/Store/Source/Derived/Collect.rs";

const P556: &str = "Substrate/Store/Source/Derived/Column.rs";

const P557: &str = "Substrate/Store/Source/Derived/Compact/Decision.rs";

const P558: &str = "Substrate/Store/Source/Derived/Compact/Metrics.rs";

const P559: &str = "Substrate/Store/Source/Derived/Compact/Outcome.rs";

const P560: &str = "Substrate/Store/Source/Derived/Compact/Policy.rs";

const P561: &str = "Substrate/Store/Source/Derived/Compact/Usage.rs";

const P562: &str = "Substrate/Store/Source/Derived/Kind.rs";

const P563: &str = "Substrate/Store/Source/Derived/Migration/Step.rs";

const P564: &str = "Substrate/Store/Source/Derived/Publish.rs";

const P565: &str = "Substrate/Store/Source/Derived/Read/Snapshot.rs";

const P566: &str = "Substrate/Store/Source/Derived/Repair.rs";

const P567: &str = "Substrate/Store/Source/Derived/Row.rs";

const P568: &str = "Substrate/Store/Source/Derived/Schema/Column.rs";

const P569: &str = "Substrate/Store/Source/Derived/Schema/Declaration.rs";

const P570: &str = "Substrate/Store/Source/Derived/Schema/Shape.rs";

const P571: &str = "Substrate/Store/Source/Derived/Value.rs";

const P572: &str = "Substrate/Store/Source/Derived/View.rs";

const P573: &str = "Substrate/Store/Source/Flow/Fanout/Change.rs";

const P574: &str = "Substrate/Store/Source/Flow/Fanout.rs";

const P575: &str = "Substrate/Store/Source/Flow/Rail.rs";

const P576: &str = "Substrate/Store/Source/Flow/Reducer/External.rs";

const P577: &str = "Substrate/Store/Source/Flow/Stream.rs";

const P578: &str = "Substrate/Store/Source/Foundation/Codec.rs";

const P579: &str = "Substrate/Store/Source/Foundation/Discard/Counter.rs";

const P580: &str = "Substrate/Store/Source/Foundation/Discard/Reason.rs";

const P581: &str = "Substrate/Store/Source/Foundation/Discard/Scan.rs";

const P582: &str = "Substrate/Store/Source/Foundation/Family/Row_Diff.rs";

const P583: &str = "Substrate/Store/Source/Foundation/Family/Snapshot.rs";

const P584: &str = "Substrate/Store/Source/Foundation/Replay/State.rs";

const P585: &str = "Substrate/Store/Source/Foundation/Snapshot/Emit.rs";

const P586: &str = "Substrate/Store/Source/Foundation/Snapshot.rs";

const P587: &str = "Substrate/Store/Source/Foundation/Spec.rs";

const P588: &str = "Substrate/Store/Source/Inventory/Join.rs";

const P589: &str = "Substrate/Store/Source/Inventory/Query/Database/Store.rs";

const P590: &str = "Substrate/Store/Source/Inventory/Query/Database/Trait.rs";

const P591: &str = "Substrate/Store/Source/Inventory/Query/Table.rs";

const P592: &str = "Substrate/Store/Source/Inventory/S2/Address/Reflow.rs";

const P593: &str = "Substrate/Store/Source/Inventory/Surface.rs";

const P594: &str = "Substrate/Store/Source/Knowledge/Carrier/Project.rs";

const P595: &str = "Substrate/Store/Source/Knowledge/Tree.rs";

const P596: &str = "Substrate/Store/Source/Lifecycle/Delta.rs";

const P597: &str = "Substrate/Store/Source/Lifecycle/Derived.rs";

const P598: &str = "Substrate/Store/Source/Lifecycle/State/Step.rs";

const P599: &str = "Substrate/Store/Source/Lifecycle/Transition/Derive.rs";

const P600: &str = "Substrate/Store/Source/Projection/Column.rs";

const P601: &str = "Substrate/Store/Source/Projection/Listener/Delta.rs";

const P602: &str = "Substrate/Store/Source/Projection/Listener.rs";

const P603: &str = "Substrate/Store/Source/Projection/View.rs";

const P604: &str = "Substrate/Store/Source/Runtime/CLI/Root.rs";

const P605: &str = "Substrate/Store/Source/Runtime/CLI/Verb.rs";

const P606: &str = "Substrate/Store/Source/Runtime/Junction/Board.rs";

const P607: &str = "Substrate/Store/Source/Runtime/Junction/Junction.rs";

const P608: &str = "Substrate/Store/Source/Runtime/Junction/Producer.rs";

const P609: &str = "Substrate/Store/Source/Runtime/Junction/State.rs";

const P610: &str = "Substrate/Store/Source/Runtime/Poll/Need.rs";

const P611: &str = "Substrate/Store/Source/Runtime/Poll/Readiness.rs";

const P612: &str = "Substrate/Store/Source/Runtime/Publish/Published.rs";

const P613: &str = "Substrate/Store/Source/Shard/Enum.rs";

const P614: &str = "Substrate/Store/Source/Shard/Manifest.rs";

const P615: &str = "Substrate/Store/Source/Shard/Verify.rs";

const P616: &str = "Substrate/Store/Source/Upstream/Contribution.rs";

const P617: &str = "Substrate/Store/Source/Upstream/ContributionExtension.rs";

const P618: &str = "Substrate/Store/Source/Upstream/FactScan.rs";

const P619: &str = "Substrate/Store/Source/Upstream/FactSnapshot.rs";

const P620: &str = "Substrate/Store/Source/Upstream/VSCodeProtocol.rs";

const P621: &str = "Substrate/Store/Source/Upstream/VSCodeProtocolMethod.rs";

const P622: &str = "Substrate/Store/Source/Upstream/VSCodeSchema.rs";

const P623: &str = "Substrate/Store/Source/Upstream/VSCodeSchemaAPI.rs";

const P624: &str = "Substrate/Store/Source/Upstream/VSCodeSchemaInterface.rs";

const P625: &str = "Substrate/Store/Source/Upstream/VSCodeSchemaMethod.rs";

const P626: &str = "Substrate/Store/Source/Upstream/VSCodeType.rs";

const P627: &str = "Substrate/Store/Source/Workflow/Claim.rs";

const P628: &str = "Substrate/Store/Test/Discard/ack_with_answers_null_for_a_non_string_error_type.rs";

const P629: &str = "Substrate/Store/Test/Support/Runtime/Junction/Realize.rs";

const P630: &str = "Substrate/Store/Test/Support/Runtime/Junction/Silent.rs";

const P631: &str = "Substrate/Store/Test/Support/Shared/Fixture.rs";

const P632: &str = "Substrate/Style/Source/Blank/Scan.rs";

const P633: &str = "Substrate/Style/Source/Blank/State.rs";

const P634: &str = "Substrate/Style/Source/Blank/TypeScript/Info.rs";

const P635: &str = "Substrate/Style/Source/Keys/Collect/Script_Collector.rs";

const P636: &str = "Substrate/Style/Source/Keys/Entry.rs";

const P637: &str = "Substrate/Style/Source/Keys/Object_Literal.rs";

const P638: &str = "Substrate/Syntactic/Source/Carrier.rs";

const P639: &str = "Substrate/Syntactic/Source/Fault.rs";

const P640: &str = "Substrate/Syntactic/Source/Summary/Item.rs";

const P641: &str = "Substrate/Syntactic/Source/Summary/Type.rs";

const P642: &str = "Substrate/Syntactic/Source/Text/Patch/Edit.rs";

const P643: &str = "Substrate/Syntactic/Source/Text/Patch/Refusal.rs";

const P644: &str = "Substrate/Syntactic/Source/TypeScript/Bind.rs";

const P645: &str = "Substrate/Syntactic/Source/TypeScript/Emit/Fault.rs";

const P646: &str =
	"Substrate/Syntactic/Source/TypeScript/Machine/Contract/Commit.rs";

const P647: &str =
	"Substrate/Syntactic/Source/TypeScript/Machine/Contract/State.rs";

const P648: &str = "Substrate/Syntactic/Source/TypeScript/Machine.rs";

const P649: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Declaration.rs";

const P650: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Import.rs";

const P651: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Import_Decl.rs";

const P652: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Kind.rs";

const P653: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Patch.rs";

const P654: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Type_Decl.rs";

const P655: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Type_Member.rs";

const P656: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Module/Section.rs";

const P657: &str = "Substrate/Syntactic/Source/TypeScript/Model/Module.rs";

const P658: &str = "Substrate/Syntactic/Source/TypeScript/Model/Source.rs";

const P659: &str = "Substrate/Syntactic/Source/TypeScript/Model/Type.rs";

const P660: &str = "Substrate/Syntactic/Source/TypeScript/Model/Value.rs";

const P661: &str = "Substrate/Syntactic/Source/TypeScript/Parse/Diagnostic.rs";

const P662: &str =
	"Substrate/Syntactic/Source/TypeScript/Rewrite/Call/Argument.rs";

const P663: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite/Edits.rs";

const P664: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite/Fault.rs";

const P665: &str =
	"Substrate/Syntactic/Source/TypeScript/Rewrite/Import_Call.rs";

const P666: &str =
	"Substrate/Syntactic/Source/TypeScript/Rewrite/Import_Specifier.rs";

const P667: &str =
	"Substrate/Syntactic/Source/TypeScript/Rewrite/Module/Source.rs";

const P668: &str = "Substrate/Syntactic/Source/TypeScript/Validate/Capture.rs";

const P669: &str =
	"Substrate/Syntactic/Source/TypeScript/Validate/Diagnostic.rs";

const P670: &str = "Substrate/Syntactic/Source/TypeScript/Validate/Report.rs";

const P671: &str = "Substrate/Syntactic/Test/Library/Parse/rust_file_summarises_items_and_imports.rs";

const P672: &str = "Substrate/Syntactic/Test/Library/TypeScript/ast_rewrite_pass_uses_span_edits.rs";

const P673: &str = "Substrate/Syntactic/Test/Library/TypeScript/facade_reexports_preserve_upstream_types.rs";

const P674: &str = "Substrate/Tabular/Source/Record/Descriptor/Key_Mode.rs";

const P675: &str = "Substrate/Tabular/Source/Record/Descriptor.rs";

const P676: &str = "Substrate/Tabular/Source/Storage/Open/Access/Write_Db.rs";

const P677: &str = "Substrate/Tabular/Test/JSON/Support/Failing.rs";

const P678: &str = "Substrate/Tabular/Test/Row/Support/Item.rs";

const P679: &str = "Substrate/TestSupport/Source/Environment.rs";

const P680: &str = "Substrate/TestSupport/Source/Scratch/Temp.rs";

const P681: &str = "Substrate/TestSupport/Source/Stage/Capture/Guard.rs";

const P682: &str = "Substrate/Carrier/Source/ContainerSchema.rs";

const P683: &str = "Substrate/Carrier/Source/CarrierModel.rs";

const P684: &str = "Substrate/Carrier/Source/LawModel.rs";

const P685: &str = "Substrate/Carrier/Source/ConnectorModel.rs";

const P686: &str = "Substrate/Carrier/Source/FunctionalityModel.rs";

const P687: &str = "Substrate/Carrier/Source/Ontology/Framework.rs";

const P688: &str = "Substrate/Constructive/Source/Carrier.rs";

const P689: &str = "Substrate/Eliminate/Source/Carrier.rs";

const P690: &str = "Substrate/Eliminate/Source/Contract/Options.rs";

const P691: &str = "Substrate/Factory/Source/Carrier.rs";

const P692: &str = "Substrate/Factory/Test/Support/Defaults.rs";

const P693: &str = "Substrate/Factory/Test/Support/Flags.rs";

const P694: &str = "Substrate/Hosted/Source/Environment/Vocabulary.rs";

const P695: &str = "Substrate/Identity/Source/Dependency.rs";

const P696: &str = "Substrate/Operational/Source/Carrier.rs";

const P697: &str = "Substrate/Projective/Source/Carrier.rs";

const P698: &str = "Substrate/Projective/Source/Render/Cell.rs";

const P699: &str = "Substrate/Pulse/Source/Carrier.rs";

const P700: &str = "Substrate/Rail/Source/Descriptor.rs";

const P701: &str = "Substrate/Store/Source/Build/Freeze/Platform/Target.rs";

const P702: &str = "Substrate/Syntactic/Test/Library/Parse/rust_file_summarises_items_and_imports.rs";

const P703: &str = "Substrate/Syntactic/Test/Library/TypeScript/ast_rewrite_pass_uses_span_edits.rs";

const P704: &str = "Substrate/Syntactic/Test/Library/TypeScript/facade_reexports_preserve_upstream_types.rs";

const P705: &str = "Substrate/Tabular/Source/Query/Filter/Predicate.rs";

const P706: &str = "Substrate/Tabular/Source/Record/Codec.rs";

const P707: &str = "Substrate/Tabular/Source/Record/Descriptor/Ontology.rs";

const P708: &str = "Substrate/Tabular/Source/Record/Descriptor.rs";

const P709: &str = "Substrate/TestSupport/Source/Stage/Capture.rs";

const P710: &str = "Substrate/Reactor/Source/Job.rs";

const P711: &str = "Substrate/Reactor/Source/Operation.rs";

const P712: &str = "Substrate/Reactor/Source/Coverage.rs";

const P713: &str = "Substrate/Reactor/Source/Capability.rs";

const P714: &str = "Substrate/Reactor/Source/Conformance.rs";

const P715: &str = "Substrate/Reactor/Source/Routing.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Composite::Carrier::MaterialBody::Struct",

		CanonicalName: "CarrierMaterialBody",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::MaterialRow",

		CanonicalName: "MaterialRow",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::CoordinateBody::Struct",

		CanonicalName: "CarrierCoordinateBody",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::CoordinateRow",

		CanonicalName: "CoordinateRow",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::ProposalBody::Struct",

		CanonicalName: "CarrierProposalBody",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::ProposalRow",

		CanonicalName: "ProposalRow",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::AtlasNodeBody::Struct",

		CanonicalName: "CarrierAtlasNodeBody",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Carrier::AtlasNodeRow",

		CanonicalName: "AtlasNodeRow",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Coordinate::Coordinate::Struct",

		CanonicalName: "CoordinateCoordinate",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Delta::Delta::Enum",

		CanonicalName: "DeltaDelta",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Clock::Trait",

		CanonicalName: "ContractClock",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Environment::Trait",

		CanonicalName: "ContractEnvironment",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Native::Contract::Storage::Trait",

		CanonicalName: "ContractStorage",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Native::Double::Empty_Environment::Struct",

		CanonicalName: "DoubleEmpty_Environment",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Native::Double::Fixed_Clock::Struct",

		CanonicalName: "DoubleFixed_Clock",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Foundation::Seal::Digest::Type",

		CanonicalName: "SealDigest",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Assembly::Struct",

		CanonicalName: "MaterialAssembly",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Material::Struct",

		CanonicalName: "MaterialMaterial",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Provider::Empty::Struct",

		CanonicalName: "ProviderEmpty",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Provider::Provider::Struct",

		CanonicalName: "ProviderProvider",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Provider::Qualification::Struct",

		CanonicalName: "ProviderQualification",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Material::Provider::Value_Provider::Trait",

		CanonicalName: "ProviderValue_Provider",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Structure::Atlas::Atlas::Struct",

		CanonicalName: "AtlasAtlas",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Structure::Atlas::Node::Struct",

		CanonicalName: "AtlasNode",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Structure::Level::Level::Enum",

		CanonicalName: "LevelLevelEnum",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Structure::Proposal::Proposal::Struct",

		CanonicalName: "ProposalProposal",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Catalogue::Division::Enum",

		CanonicalName: "CatalogueDivision",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Dialect::Dialect::Struct",

		CanonicalName: "DialectDialect",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Export::Export::Struct",

		CanonicalName: "ExportExport",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::All::Struct",

		CanonicalName: "ComposeAll",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::Any::Struct",

		CanonicalName: "ComposeAny",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Compose::Not::Struct",

		CanonicalName: "ComposeNot",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Contract::Predicate::Trait",

		CanonicalName: "ContractPredicateTrait",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Contains::Struct",

		CanonicalName: "MatchContains",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Equals::Struct",

		CanonicalName: "MatchEquals",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Prefix::Struct",

		CanonicalName: "MatchPrefix",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Predicate::Match::Suffix::Struct",

		CanonicalName: "MatchSuffix",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::Vocabulary::Version::Version::Struct",

		CanonicalName: "VersionVersion",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Build::Build::Struct",

		CanonicalName: "BuildBuild",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphNodeBody::Struct",

		CanonicalName: "CarrierGraphNodeBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphNodeRow",

		CanonicalName: "GraphNodeRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectionBody::Struct",

		CanonicalName: "CarrierGraphConnectionBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectionRow",

		CanonicalName: "GraphConnectionRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphCellBody::Struct",

		CanonicalName: "CarrierGraphCellBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphCellRow",

		CanonicalName: "GraphCellRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphPortBody::Struct",

		CanonicalName: "CarrierGraphPortBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphPortRow",

		CanonicalName: "GraphPortRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphAttributeBody::Struct",

		CanonicalName: "CarrierGraphAttributeBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphAttributeRow",

		CanonicalName: "GraphAttributeRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectiveBody::Struct",

		CanonicalName: "CarrierGraphConnectiveBody",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Carrier::GraphConnectiveRow",

		CanonicalName: "GraphConnectiveRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Cfg::Cfg::Struct",

		CanonicalName: "CfgCfg",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::Struct",

		CanonicalName: "Struct",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::Struct",

		CanonicalName: "Struct",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::Struct",

		CanonicalName: "Struct",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::Struct",

		CanonicalName: "Struct",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::Body",

		CanonicalName: "Body",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::Body",

		CanonicalName: "Body",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::Body",

		CanonicalName: "Body",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::Body",

		CanonicalName: "Body",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::Struct",

		CanonicalName: "Struct",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::Body",

		CanonicalName: "Body",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Fold_Error::Enum",

		CanonicalName: "StructureFold_Error",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Digest::Type",

		CanonicalName: "VocabularyDigest",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Edge::Enum",

		CanonicalName: "VocabularyEdge",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::Struct",

		CanonicalName: "Struct",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::Body",

		CanonicalName: "Body",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Port_Direction::Enum",

		CanonicalName: "VocabularyPort_Direction",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Port_Kind::Enum",

		CanonicalName: "VocabularyPort_Kind",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetrySpanBody::Struct",

		CanonicalName: "CarrierTelemetrySpanBody",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetrySpanRow",

		CanonicalName: "TelemetrySpanRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetryEventBody::Struct",

		CanonicalName: "CarrierTelemetryEventBody",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetryEventRow",

		CanonicalName: "TelemetryEventRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetryMetricBody::Struct",

		CanonicalName: "CarrierTelemetryMetricBody",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::Carrier::TelemetryMetricRow",

		CanonicalName: "TelemetryMetricRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::DevLog::State::DedupState::Struct",

		CanonicalName: "StateDedupState",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Carrier::RequirementBody::Struct",

		CanonicalName: "DeclarationSpec",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["DeclarationSpec", "RequirementKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Carrier::RequirementRow",

		CanonicalName: "RequirementRow",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RequirementRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Registry::Contract::Registry_Render::Type",

		CanonicalName: "ContractRegistry_Render",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Registry::Contract::Registry_Spec::Type",

		CanonicalName: "ContractRegistry_Spec",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Registry::Fixpoint::Settle::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Requirement::Binary::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::Struct",

		CanonicalName: "DeclarationSpec",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Test::Binary::Support::Fixture::Struct",

		CanonicalName: "SupportFixtureRow",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Carrier::OptionsBody::Struct",

		CanonicalName: "ContractOptionsRow",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["ContractOptionsRow", "OptionsKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Carrier::OptionsRow",

		CanonicalName: "ContractOptionsRow",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["ContractOptionsRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Carrier::FailureBody::Struct",

		CanonicalName: "CarrierFailureBody",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Carrier::FailureRow",

		CanonicalName: "FailureRow",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Error::Enum",

		CanonicalName: "ContractErrorEnum",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Language::Enum",

		CanonicalName: "ContractLanguage",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Options::Struct",

		CanonicalName: "ContractOptionsRow",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Result::Type",

		CanonicalName: "ContractResultType",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Batch::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Context",

		CanonicalName: "Context",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Key",

		CanonicalName: "Key",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Payload",

		CanonicalName: "Payload",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Entry",

		CanonicalName: "Entry",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Plan",

		CanonicalName: "Plan",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::Emit::Cache::Decision",

		CanonicalName: "Decision",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Counter::Struct",

		CanonicalName: "AnalysisCounter",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::FreeNames::Collector",

		CanonicalName: "Collector",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Hazards::Struct",

		CanonicalName: "AnalysisHazards",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Analysis::Scan::Struct",

		CanonicalName: "AnalysisScan",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Function::Forbidden::Finder",

		CanonicalName: "Finder",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Function::FreeBody::Collector",

		CanonicalName: "Collector",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Stage::TypeScript::Validator::Type",

		CanonicalName: "TypeScriptValidator",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Count::ExprCounter::Struct",

		CanonicalName: "CountExprCounter",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Count::Pat_Binds::Finder",

		CanonicalName: "Finder",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Before::BeforeIdentifiers::Struct",

		CanonicalName: "BeforeBeforeIdentifiers",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Collect::FreeIdentifierCollector::Struct",

		CanonicalName: "CollectFreeIdentifierCollector",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Live::Move::MoveDetector::Struct",

		CanonicalName: "MoveMoveDetector",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::FreeNames::Struct",

		CanonicalName: "CheckFreeNames",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::MentionCheck::Struct",

		CanonicalName: "CheckMentionCheck",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::Mentions::Walker",

		CanonicalName: "Walker",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Check::QuietCheck::Struct",

		CanonicalName: "CheckQuietCheck",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::EffectDetector::Struct",

		CanonicalName: "MeasureEffectDetector",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::NodeCounter::Struct",

		CanonicalName: "MeasureNodeCounter",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Safe::Measure::UnsafeDetector::Struct",

		CanonicalName: "MeasureUnsafeDetector",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Await::AwaitCheck::Struct",

		CanonicalName: "AwaitAwaitCheck",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Await::AwaitFinder::Struct",

		CanonicalName: "AwaitAwaitFinder",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Effect::Before::Struct",

		CanonicalName: "EffectBefore",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Analyze::Splice::Support::Effect::Effects::Struct",

		CanonicalName: "EffectEffects",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Apply::PreservePass::Locator::Struct",

		CanonicalName: "PreservePassLocator",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Apply::PreservePass::Struct::Struct",

		CanonicalName: "ApplyPreservePass",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Replacer::Struct",

		CanonicalName: "RewriteReplacer",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Struct::Struct",

		CanonicalName: "ApplyRewrite",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Transformation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Apply::Rewrite::Substitutor::Struct",

		CanonicalName: "RewriteSubstitutor",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Decide::Candidate::Struct",

		CanonicalName: "DecideCandidate",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Decide::Eligible::Struct",

		CanonicalName: "DecideEligible",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Locate::Edit::Struct",

		CanonicalName: "LocateEdit",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Locate::Find::Struct_Finder::Struct",

		CanonicalName: "FindStruct_Finder",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Transform::Locate::Find::Struct",

		CanonicalName: "LocateFind",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Test::Integration::Support::CompileSupport::ScratchDir::Struct",

		CanonicalName: "ScratchDirectory",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Evidential::Record::Row::RecordFields::Struct",

		CanonicalName: "RowRecordFields",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Evidential::Record::Row::Row",

		CanonicalName: "Row",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Evidential::Record::Word::Enum::Enum",

		CanonicalName: "RecordWord",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Fact::ServiceBody",

		CanonicalName: "ServiceBody",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexeme::Local::Request::Struct",

		CanonicalName: "LocalRequestRow",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexeme::Test::Support::Rng::Struct",

		CanonicalName: "SupportRng",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Carrier::DeclarationBody::Struct",

		CanonicalName: "FactoryDeclaration",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["FactoryDeclaration", "DeclarationKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Carrier::DeclarationRow",

		CanonicalName: "FactoryDeclaration",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["FactoryDeclaration"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Declaration::Binding::Struct",

		CanonicalName: "DeclarationBinding",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Declaration::ErrorDeclaration::Struct",

		CanonicalName: "DeclarationErrorDeclaration",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Declaration::Struct",

		CanonicalName: "FactoryDeclaration",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Provider::Empty::Struct",

		CanonicalName: "ProviderEmpty",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Provider::Provider::Trait",

		CanonicalName: "ProviderProvider",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Report::Manifest::Struct",

		CanonicalName: "ReportManifest",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Report::Record::Struct",

		CanonicalName: "Row",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Tree::Summary::Struct",

		CanonicalName: "TreeSummaryRow",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Support::Defaults::Struct",

		CanonicalName: "SupportDefaults",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Support::Flags::Struct",

		CanonicalName: "SupportFlags",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ProfileCapability",

		CanonicalName: "ProfileCapability",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Policy",

		CanonicalName: "Policy",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Requirement",

		CanonicalName: "Requirement",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::UserConsent",

		CanonicalName: "UserConsent",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::SignatureTrust",

		CanonicalName: "SignatureTrust",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ContentSecurityPolicy",

		CanonicalName: "ContentSecurityPolicy",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::WorkspaceSupport",

		CanonicalName: "WorkspaceSupport",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::PromptReason",

		CanonicalName: "PromptReason",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::DenyReason",

		CanonicalName: "DenyReason",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Decision",

		CanonicalName: "Decision",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Audit",

		CanonicalName: "Audit",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Outcome",

		CanonicalName: "Outcome",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ManifestFacts",

		CanonicalName: "ManifestFacts",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::Verdict",

		CanonicalName: "Verdict",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::OperationClass",

		CanonicalName: "OperationClass",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Operation_Class",

		CanonicalName: "Operation_Class",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Class_Ceiling",

		CanonicalName: "Class_Ceiling",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Counters",

		CanonicalName: "Counters",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::AttemptOutcome",

		CanonicalName: "AttemptOutcome",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Settlement",

		CanonicalName: "Settlement",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Decision",

		CanonicalName: "Decision",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Backoff::Policy::Governor",

		CanonicalName: "Governor",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Descriptor::BoundaryDescriptor",

		CanonicalName: "BoundaryDescriptor",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Descriptor::BoundaryNotice",

		CanonicalName: "BoundaryNotice",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Error::ErrorCode",

		CanonicalName: "ErrorCode",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Error::BoundaryError",

		CanonicalName: "BoundaryError",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Limit::UnknownFieldPolicy",

		CanonicalName: "UnknownFieldPolicy",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Limit::BoundaryLimit",

		CanonicalName: "BoundaryLimit",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Boundary::Scan::Hit",

		CanonicalName: "Hit",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Bounded::Struct",

		CanonicalName: "CacheBounded",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Collect::Content",

		CanonicalName: "Content",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Collect::Report",

		CanonicalName: "Report",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Collect::Options",

		CanonicalName: "Options",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Key::Key",

		CanonicalName: "Key",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Layout::Kind",

		CanonicalName: "Kind",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Lease::Guard",

		CanonicalName: "Guard",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Limits::Limits",

		CanonicalName: "Limits",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Lock::Lock",

		CanonicalName: "Lock",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Manager::Read",

		CanonicalName: "Read",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Manager::Evict",

		CanonicalName: "Evict",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Manager::Manager",

		CanonicalName: "Manager",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Manager::Inner",

		CanonicalName: "Inner",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Manager::Candidate",

		CanonicalName: "Candidate",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metadata::Last",

		CanonicalName: "Last",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metadata::Struct",

		CanonicalName: "CacheMetadata",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metrics::Compaction_Verdict",

		CanonicalName: "Compaction_Verdict",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metrics::Counters",

		CanonicalName: "Counters",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metrics::Shard_Counters",

		CanonicalName: "Shard_Counters",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Metrics::Shard_Snapshot",

		CanonicalName: "Shard_Snapshot",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Object::Swept",

		CanonicalName: "Swept",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Policy::Retention",

		CanonicalName: "Retention",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Policy::Struct",

		CanonicalName: "CachePolicyRow",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Stats::Counters",

		CanonicalName: "Counters",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Stats::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Cache::Usage::Struct",

		CanonicalName: "CacheUsageRow",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::DigestRow",

		CanonicalName: "DigestRow",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Stage",

		CanonicalName: "Stage",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Invariant",

		CanonicalName: "Invariant",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Problem",

		CanonicalName: "Problem",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Authority",

		CanonicalName: "Authority",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Task",

		CanonicalName: "Task",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Current_Row",

		CanonicalName: "Current_Row",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::Test::Temp",

		CanonicalName: "Temp",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Coverage::Error::Enum",

		CanonicalName: "CoverageErrorEnum",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Arm::Arm",

		CanonicalName: "Arm",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Coalescer::Entry",

		CanonicalName: "Entry",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Coalescer::Coalescer",

		CanonicalName: "Coalescer",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Dispose_Outcome::Dispose_Outcome",

		CanonicalName: "Dispose_Outcome",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Options::Options",

		CanonicalName: "Options",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Stats::Stats",

		CanonicalName: "Stats",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Submit_Outcome::Submit_Outcome",

		CanonicalName: "Submit_Outcome",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Tick_Outcome::Tick_Outcome",

		CanonicalName: "Tick_Outcome",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Debounce::Timer::Timer",

		CanonicalName: "Timer",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Kind",

		CanonicalName: "Kind",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Finding",

		CanonicalName: "Finding",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::State",

		CanonicalName: "State",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::ArtifactState",

		CanonicalName: "ArtifactState",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::RowSet",

		CanonicalName: "RowSet",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Declaration",

		CanonicalName: "Declaration",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Report",

		CanonicalName: "Report",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Certificate_Outcome_Cache",

		CanonicalName: "Certificate_Outcome_Cache",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Drift::Test::Memory_Cache",

		CanonicalName: "Memory_Cache",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Mode",

		CanonicalName: "Mode",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Policy",

		CanonicalName: "Policy",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Machine_Scope",

		CanonicalName: "Machine_Scope",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Part",

		CanonicalName: "Part",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Stamp",

		CanonicalName: "Stamp",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::File_Basic_Info",

		CanonicalName: "File_Basic_Info",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::File_Time",

		CanonicalName: "File_Time",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::By_Handle_File_Information",

		CanonicalName: "By_Handle_File_Information",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_Record",

		CanonicalName: "Digest_Record",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_Memo",

		CanonicalName: "Digest_Memo",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Digest_State",

		CanonicalName: "Digest_State",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Key_Record",

		CanonicalName: "Key_Record",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Incremental::Map_Outcome",

		CanonicalName: "Map_Outcome",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Key",

		CanonicalName: "Key",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::ErrorKind",

		CanonicalName: "ErrorKind",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Error",

		CanonicalName: "Error",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Fingerprint",

		CanonicalName: "Fingerprint",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Severity",

		CanonicalName: "Severity",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Finding",

		CanonicalName: "Finding",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Dependency",

		CanonicalName: "Dependency",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Certificate",

		CanonicalName: "Certificate",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Artifact",

		CanonicalName: "Artifact",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Cache",

		CanonicalName: "Cache",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Stats",

		CanonicalName: "Stats",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Outcome",

		CanonicalName: "Outcome",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Emitted",

		CanonicalName: "Emitted",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Emission",

		CanonicalName: "Emission",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Domain",

		CanonicalName: "Domain",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Store",

		CanonicalName: "Store",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::FileStore",

		CanonicalName: "FileStore",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::MemoEntry",

		CanonicalName: "MemoEntry",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Record",

		CanonicalName: "Record",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Prelude",

		CanonicalName: "Prelude",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Machine",

		CanonicalName: "Machine",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::Context",

		CanonicalName: "Context",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Log::Sink",

		CanonicalName: "Sink",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Family",

		CanonicalName: "Family",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Field_Kind",

		CanonicalName: "Field_Kind",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Field_Definition",

		CanonicalName: "Field_Definition",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Telemetry_Projection",

		CanonicalName: "Telemetry_Projection",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Log_Projection",

		CanonicalName: "Log_Projection",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Row",

		CanonicalName: "Row",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::MessageCatalog::Diagnostic_Row",

		CanonicalName: "Diagnostic_Row",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Severity",

		CanonicalName: "Severity",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Correlation",

		CanonicalName: "Correlation",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Limits",

		CanonicalName: "Limits",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Record",

		CanonicalName: "Record",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::DiagnosticContainer",

		CanonicalName: "DiagnosticContainer",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::DiagnosticNotice",

		CanonicalName: "DiagnosticNotice",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::Registry",

		CanonicalName: "Registry",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Dictionary::Error::Enum",

		CanonicalName: "DictionaryErrorEnum",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Digest::Fnv64::Value::Struct",

		CanonicalName: "Fnv64ValueRow",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Digest::Rows::Builder",

		CanonicalName: "Builder",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Digest::Stream::Struct",

		CanonicalName: "DigestStream",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Digest::Stream::Writer",

		CanonicalName: "Writer",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Digest::Stream::Reader",

		CanonicalName: "Reader",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Baked::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Registry::Kind",

		CanonicalName: "Kind",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Registry::Scope",

		CanonicalName: "Scope",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Registry::Row",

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
		ID: "Hosted::Environment::Toolchain::Descriptor::Capability",

		CanonicalName: "Capability",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Diagnostic::Diagnostic",

		CanonicalName: "Diagnostic",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Requirement::Requirement",

		CanonicalName: "Requirement",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Source",

		CanonicalName: "Source",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Status",

		CanonicalName: "Status",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Resolution::Resolution",

		CanonicalName: "Resolution",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Tool::Tool",

		CanonicalName: "Tool",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Toolchain::Version::Version",

		CanonicalName: "Version",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Category",

		CanonicalName: "Category",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Severity",

		CanonicalName: "Severity",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Shape",

		CanonicalName: "Shape",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Entry",

		CanonicalName: "Entry",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::ErrorEntryContainer",

		CanonicalName: "ErrorEntryContainer",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::ErrorEntryNotice",

		CanonicalName: "ErrorEntryNotice",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::Failure",

		CanonicalName: "Failure",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::FailureContainer",

		CanonicalName: "FailureContainer",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ErrorTaxonomy::FailureNotice",

		CanonicalName: "FailureNotice",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Attempt::Attempt",

		CanonicalName: "Attempt",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Attempted::Attempted",

		CanonicalName: "Attempted",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Metrics::Metrics",

		CanonicalName: "Metrics",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::OutcomeKind::OutcomeKind",

		CanonicalName: "OutcomeKind",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Retryable::Retryable",

		CanonicalName: "Retryable",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy",

		CanonicalName: "RetryPolicy",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::BestEffort::Skip::Skip",

		CanonicalName: "Skip",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::State",

		CanonicalName: "State",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::LaneState",

		CanonicalName: "LaneState",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::Overloaded",

		CanonicalName: "Overloaded",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::Unavailable",

		CanonicalName: "Unavailable",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::WaitingGuard",

		CanonicalName: "WaitingGuard",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Handle::SettleGuard",

		CanonicalName: "SettleGuard",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::InLane::Reset",

		CanonicalName: "Reset",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Lane::Enum",

		CanonicalName: "ExecutionLane",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Metrics::LaneSnapshot",

		CanonicalName: "LaneSnapshot",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Action::Action",

		CanonicalName: "Action",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Decision::Decision",

		CanonicalName: "Decision",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Failure_Class::Failure_Class",

		CanonicalName: "Failure_Class",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Idempotency::Idempotency",

		CanonicalName: "Idempotency",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Jitter::Jitter",

		CanonicalName: "Jitter",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::OperationClass::OperationClass",

		CanonicalName: "OperationClass",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Policy_Row::Policy_Row",

		CanonicalName: "Policy_Row",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Recovery::Retryability::Retryability",

		CanonicalName: "Retryability",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Spawn::Admission",

		CanonicalName: "Admission",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Spawn::Backpressure",

		CanonicalName: "Backpressure",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Spawn::Policy",

		CanonicalName: "Policy",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Spawn::Outcome",

		CanonicalName: "Outcome",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Spawn::Refused",

		CanonicalName: "Refused",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Topology::Tokio",

		CanonicalName: "Tokio",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Topology::Rayon",

		CanonicalName: "Rayon",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Topology::Topology",

		CanonicalName: "Topology",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Worker::Workload",

		CanonicalName: "Workload",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Execution::Worker::Resources",

		CanonicalName: "Resources",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Refusal",

		CanonicalName: "Refusal",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Compatibility",

		CanonicalName: "Compatibility",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::ManifestFacts",

		CanonicalName: "ManifestFacts",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Request",

		CanonicalName: "Request",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Range_Version",

		CanonicalName: "Range_Version",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Prim",

		CanonicalName: "Prim",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionCompatibility::Engine_Range",

		CanonicalName: "Engine_Range",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::MenuRow",

		CanonicalName: "MenuRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::KeybindingRow",

		CanonicalName: "KeybindingRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::ConfigurationRow",

		CanonicalName: "ConfigurationRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::ConfigurationDefaultRow",

		CanonicalName: "ConfigurationDefaultRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::ViewRow",

		CanonicalName: "ViewRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::ViewContainerRow",

		CanonicalName: "ViewContainerRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::LanguageRow",

		CanonicalName: "LanguageRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::GrammarRow",

		CanonicalName: "GrammarRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::ThemeRow",

		CanonicalName: "ThemeRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::SectionRow",

		CanonicalName: "SectionRow",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::ExtensionManifest::Manifest",

		CanonicalName: "Manifest",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactScan::Configuration::Struct",

		CanonicalName: "FactScanConfigurationRow",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactScan::Lock::Exclusive::Guard",

		CanonicalName: "Guard",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactScan::Metrics::Counters",

		CanonicalName: "Counters",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactScan::Record::Struct",

		CanonicalName: "FactScanRecordRow",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactScan::Stats::Struct",

		CanonicalName: "FactScanStatsRow",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Table",

		CanonicalName: "Table",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Upstream",

		CanonicalName: "Upstream",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Manifest",

		CanonicalName: "Manifest",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Problem",

		CanonicalName: "Problem",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Freshness",

		CanonicalName: "Freshness",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::FactSnapshot::Sources",

		CanonicalName: "Sources",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::CopyChanged::Fault",

		CanonicalName: "Fault",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::CopyChanged::Utf8_Stream",

		CanonicalName: "Utf8_Stream",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::CopyChanged::Copy_Reader",

		CanonicalName: "Copy_Reader",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Async::Box_Future",

		CanonicalName: "Box_Future",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Async::Trait",

		CanonicalName: "PortAsync",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Async::Adapter",

		CanonicalName: "Adapter",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Async::Transport_Trait",

		CanonicalName: "Transport_Trait",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Async::Remote",

		CanonicalName: "Remote",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Entry::Struct",

		CanonicalName: "PortEntryRow",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Entry_Kind::Enum",

		CanonicalName: "PortEntry_Kind",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Error::Enum",

		CanonicalName: "PortErrorEnum",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Kind::Enum",

		CanonicalName: "PortKindEnum",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Local::Struct",

		CanonicalName: "PortLocal",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Metadata::Struct",

		CanonicalName: "PortMetadataRow",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Provider::Trait",

		CanonicalName: "PortProvider",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Remote::Transport_Trait",

		CanonicalName: "Transport_Trait",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Remote::Struct",

		CanonicalName: "PortRemoteRow",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Remote::Function_Transport",

		CanonicalName: "Function_Transport",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Request::Enum",

		CanonicalName: "PortRequestEnum",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Response::Enum",

		CanonicalName: "PortResponseEnum",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Virtual::State",

		CanonicalName: "State",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Virtual::Struct",

		CanonicalName: "PortVirtual",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Port::Watch::Struct",

		CanonicalName: "PortWatch",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Options",

		CanonicalName: "Options",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::State",

		CanonicalName: "State",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Entry_State",

		CanonicalName: "Entry_State",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Entry_Report",

		CanonicalName: "Entry_Report",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Report",

		CanonicalName: "Report",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Failure",

		CanonicalName: "Failure",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Recovery_Report",

		CanonicalName: "Recovery_Report",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Pending",

		CanonicalName: "Pending",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Journal_Entry",

		CanonicalName: "Journal_Entry",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Journal",

		CanonicalName: "Journal",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Classified_Target",

		CanonicalName: "Classified_Target",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::File::Transaction::Transaction",

		CanonicalName: "Transaction",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Glob::Cache::Key",

		CanonicalName: "Key",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Glob::Compile::Pattern",

		CanonicalName: "Pattern",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Glob::Compile::Token",

		CanonicalName: "Token",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::HTML::Attribute::Struct",

		CanonicalName: "HTMLAttribute",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Identity::IdentifierError",

		CanonicalName: "IdentifierError",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Identity::Counter",

		CanonicalName: "Counter",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Map::Error::Enum",

		CanonicalName: "MapErrorEnum",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Markdown::Table::Align::Enum",

		CanonicalName: "TableAlign",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Markdown::Table::Format::Markup::Node::Struct",

		CanonicalName: "MarkupNode",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Markdown::Table::Table::Struct",

		CanonicalName: "TableTableRow",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Dom::Audit",

		CanonicalName: "Audit",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Entry::Receipt",

		CanonicalName: "Receipt",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Entry::Counters",

		CanonicalName: "Counters",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Key::Key",

		CanonicalName: "Key",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Owner::Owner",

		CanonicalName: "Owner",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Registry::State",

		CanonicalName: "State",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Registry::Registry",

		CanonicalName: "Registry",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Object::Rejection::Rejection",

		CanonicalName: "Rejection",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Change::Kind",

		CanonicalName: "Kind",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Change::Event",

		CanonicalName: "Event",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Error::Error",

		CanonicalName: "Error",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Options::Options",

		CanonicalName: "Options",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Record::Record",

		CanonicalName: "Record",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Record::Decoded",

		CanonicalName: "Decoded",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Schema::Legacy",

		CanonicalName: "Legacy",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Schema::Field_Kind",

		CanonicalName: "Field_Kind",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Schema::Field",

		CanonicalName: "Field",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Schema::Schema",

		CanonicalName: "Schema",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Loaded",

		CanonicalName: "Loaded",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Modified",

		CanonicalName: "Modified",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Store",

		CanonicalName: "Store",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Inner",

		CanonicalName: "Inner",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Pending",

		CanonicalName: "Pending",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Persistence::Store::Source",

		CanonicalName: "Source",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Memory::Memory_Status",

		CanonicalName: "Memory_Status",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification",

		CanonicalName: "ChildSpecification",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Log_Record::Log_Stream",

		CanonicalName: "Log_Stream",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Log_Record::Log_Record",

		CanonicalName: "Log_Record",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Probe",

		CanonicalName: "Readiness_Probe",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Failure",

		CanonicalName: "Readiness_Failure",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Policy",

		CanonicalName: "Restart_Policy",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Refusal",

		CanonicalName: "Restart_Refusal",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Decision",

		CanonicalName: "Restart_Decision",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Restart_Policy::Restart_Begin",

		CanonicalName: "Restart_Begin",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Start_Error",

		CanonicalName: "Start_Error",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Handle",

		CanonicalName: "Handle",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Attempt_Control",

		CanonicalName: "Attempt_Control",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Runtime::Supervisor_Inner",

		CanonicalName: "Supervisor_Inner",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_Event::Event_Sink",

		CanonicalName: "Event_Sink",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event",

		CanonicalName: "Supervisor_Event",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Phase",

		CanonicalName: "Phase",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Readiness_State",

		CanonicalName: "Readiness_State",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Exit_Facts",

		CanonicalName: "Exit_Facts",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Supervisor_Snapshot",

		CanonicalName: "Supervisor_Snapshot",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Stop_Effect",

		CanonicalName: "Stop_Effect",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Supervisor::Supervisor_State::Supervisor_State",

		CanonicalName: "Supervisor_State",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Usage",

		CanonicalName: "Usage",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Job_Basic_Accounting_Information",

		CanonicalName: "Job_Basic_Accounting_Information",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Usage::Process_Memory_Counter",

		CanonicalName: "Process_Memory_Counter",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Policy",

		CanonicalName: "Policy",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Expected",

		CanonicalName: "Expected",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Observed",

		CanonicalName: "Observed",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Verdict",

		CanonicalName: "Verdict",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Sweep_Candidate",

		CanonicalName: "Sweep_Candidate",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Sweep_Report",

		CanonicalName: "Sweep_Report",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Lease",

		CanonicalName: "Lease",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Job_Basic_Limit_Information",

		CanonicalName: "Job_Basic_Limit_Information",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Job_IO_Counters",

		CanonicalName: "Job_IO_Counters",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Job_Extended_Limit_Information",

		CanonicalName: "Job_Extended_Limit_Information",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::File_Time",

		CanonicalName: "File_Time",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Unicode_String",

		CanonicalName: "Unicode_String",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Process::Process_Entry",

		CanonicalName: "Process_Entry",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Platform::Retry_Lock::Policy",

		CanonicalName: "Policy",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Predicate::Evaluation::Enum",

		CanonicalName: "PredicateEvaluationEnum",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Predicate::Enum",

		CanonicalName: "HostedPredicateEnum",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Capture::Capture",

		CanonicalName: "Capture",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Child::Child",

		CanonicalName: "Child",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Error::Error",

		CanonicalName: "Error",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Output::Output",

		CanonicalName: "Output",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Run::Stop",

		CanonicalName: "Stop",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Run::Abort_On_Drop",

		CanonicalName: "Abort_On_Drop",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Specification::Specification",

		CanonicalName: "Specification",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Status::Status",

		CanonicalName: "Status",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Stdin::Stdin",

		CanonicalName: "Stdin",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Process::Terminate::Guard",

		CanonicalName: "Guard",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Provenance::Emit::Comment",

		CanonicalName: "Comment",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Provenance::Emit::Generator",

		CanonicalName: "Generator",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Provenance::Parse::Banner",

		CanonicalName: "Banner",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Regex::Compile::Options::Struct",

		CanonicalName: "CompileOptionsRow",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Broker::Broker",

		CanonicalName: "Broker",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Entry::Entry",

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
		ID: "Hosted::Registration::Key::Key",

		CanonicalName: "Key",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Key_Kind::Key_Kind",

		CanonicalName: "Key_Kind",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Refusal::Refusal",

		CanonicalName: "Refusal",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Registration::Refusal_Kind::Refusal_Kind",

		CanonicalName: "Refusal_Kind",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::AffinePacking::AffinePacking",

		CanonicalName: "AffinePacking",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::AssociativeCombine::AssociativeCombine",

		CanonicalName: "AssociativeCombine",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::BitSwizzle::BitSwizzle",

		CanonicalName: "BitSwizzle",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Collision::Collision",

		CanonicalName: "Collision",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::CollisionPolicy::CollisionPolicy",

		CanonicalName: "CollisionPolicy",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Combine::Combine",

		CanonicalName: "Combine",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::CommutativeCombine::CommutativeCombine",

		CanonicalName: "CommutativeCombine",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::ComponentProduct",

		CanonicalName: "ComponentProduct",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::ComponentProduct::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Compose::Compose",

		CanonicalName: "Compose",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Compose::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Compose::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::ContiguousModulo::ContiguousModulo",

		CanonicalName: "ContiguousModulo",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::DenseView::DenseView",

		CanonicalName: "DenseView",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::EntryDescriptor::EntryDescriptor",

		CanonicalName: "EntryDescriptor",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::FoldOrder::FoldOrder",

		CanonicalName: "FoldOrder",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::FullRankAffine::FullRankAffine",

		CanonicalName: "FullRankAffine",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Grouped::Grouped",

		CanonicalName: "Grouped",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::KeepKey::KeepKey",

		CanonicalName: "KeepKey",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Key::Key",

		CanonicalName: "Key",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Layout::Layout",

		CanonicalName: "Layout",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::LiftKeyMap",

		CanonicalName: "LiftKeyMap",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::SourceValue",

		CanonicalName: "SourceValue",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::LiftKeyMap::OutputValue",

		CanonicalName: "OutputValue",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::MapKey::MapKey",

		CanonicalName: "MapKey",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::MapKey::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::MapKey::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::MonotoneAffine::MonotoneAffine",

		CanonicalName: "MonotoneAffine",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Parallel::DenseKey::DenseKey",

		CanonicalName: "DenseKey",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Parallel::ScatterSparse::NeverCombine",

		CanonicalName: "NeverCombine",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Parallel::Pool",

		CanonicalName: "Pool",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Parallel::Pool#2",

		CanonicalName: "Pool",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Permute::Permute",

		CanonicalName: "Permute",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Project::Project",

		CanonicalName: "Project",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Project::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Project::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::ProjectError::ProjectError",

		CanonicalName: "ProjectError",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Refusal::Refusal",

		CanonicalName: "Refusal",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::RefusalReason::RefusalReason",

		CanonicalName: "RefusalReason",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::RemapDescriptor::RemapDescriptor",

		CanonicalName: "RemapDescriptor",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::RemapError::RemapError",

		CanonicalName: "RemapError",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::RepairHint::RepairHint",

		CanonicalName: "RepairHint",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Scanned::Scanned",

		CanonicalName: "Scanned",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::StructuralInjectivity::StructuralInjectivity",

		CanonicalName: "StructuralInjectivity",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::StructuralProof::StructuralProof",

		CanonicalName: "StructuralProof",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Truncate::Truncate",

		CanonicalName: "Truncate",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Truncate::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Truncate::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Verified::Verified",

		CanonicalName: "Verified",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Widen::Widen",

		CanonicalName: "Widen",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Widen::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::Widen::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::WidenBy::WidenBy",

		CanonicalName: "WidenBy",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::WidenBy::SourceKey",

		CanonicalName: "SourceKey",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::WidenBy::SourceValue",

		CanonicalName: "SourceValue",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::WidenBy::DestinationKey",

		CanonicalName: "DestinationKey",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Remap::WidenBy::OutputValue",

		CanonicalName: "OutputValue",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::File_Record",

		CanonicalName: "File_Record",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::Directory_Record",

		CanonicalName: "Directory_Record",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::Parsed_Record",

		CanonicalName: "Parsed_Record",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::State",

		CanonicalName: "State",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::Collect_Report",

		CanonicalName: "Collect_Report",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Cache::Verdict",

		CanonicalName: "Verdict",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Metrics::Counters",

		CanonicalName: "Counters",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Metrics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Options::Struct",

		CanonicalName: "ScanOptionsRow",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Scan::Tree::Directory_Payload",

		CanonicalName: "Directory_Payload",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::SessionScope::Stale_Generation",

		CanonicalName: "Stale_Generation",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::SessionScope::State",

		CanonicalName: "State",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::SessionScope::SessionScope",

		CanonicalName: "SessionScope",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Policy",

		CanonicalName: "Policy",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Verdict",

		CanonicalName: "Verdict",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Evaluation",

		CanonicalName: "Evaluation",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Sample",

		CanonicalName: "Sample",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Evaluation_Row",

		CanonicalName: "Evaluation_Row",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Budget::Report",

		CanonicalName: "Report",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Output",

		CanonicalName: "Output",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Marker",

		CanonicalName: "Marker",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Identity",

		CanonicalName: "Identity",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Output_State",

		CanonicalName: "Output_State",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Probe",

		CanonicalName: "Probe",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Output_Class",

		CanonicalName: "Output_Class",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache::Verified_Output",

		CanonicalName: "Verified_Output",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Cache_Status",

		CanonicalName: "Cache_Status",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Why_Rebuilt",

		CanonicalName: "Why_Rebuilt",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Detail",

		CanonicalName: "Detail",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Measured",

		CanonicalName: "Measured",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Record",

		CanonicalName: "Record",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::StageRecordContainer",

		CanonicalName: "StageRecordContainer",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::StageRecordNotice",

		CanonicalName: "StageRecordNotice",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Stage::Sink",

		CanonicalName: "Sink",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Template::Mode::Enum",

		CanonicalName: "TemplateModeEnum",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Text::Builder::Struct",

		CanonicalName: "TextBuilderRow",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Clock::Clock",

		CanonicalName: "Clock",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Manual_Clock::Manual_Clock",

		CanonicalName: "Manual_Clock",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Manual_Clock::State",

		CanonicalName: "State",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Reason",

		CanonicalName: "Reason",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Cleanup_Slot",

		CanonicalName: "Cleanup_Slot",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::State",

		CanonicalName: "State",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Inner",

		CanonicalName: "Inner",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Scope",

		CanonicalName: "Scope",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Scope::Cleanup_Guard",

		CanonicalName: "Cleanup_Guard",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::Sleep::Outcome",

		CanonicalName: "Outcome",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Time::System_Clock::System_Clock",

		CanonicalName: "System_Clock",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Adapter::Adapter",

		CanonicalName: "Adapter",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Event::Event",

		CanonicalName: "Event",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Kind::Kind",

		CanonicalName: "Kind",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Session::Session",

		CanonicalName: "Session",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Submit_Outcome::Submit_Outcome",

		CanonicalName: "Submit_Outcome",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Watch::Tick_Outcome::Tick_Outcome",

		CanonicalName: "Tick_Outcome",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Workspace::Declaration",

		CanonicalName: "Declaration",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Cache::Sample",

		CanonicalName: "Sample",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Cache::Held",

		CanonicalName: "Held",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Cache::Script_Row",

		CanonicalName: "Script_Row",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::Value",

		CanonicalName: "Value",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::TextInput",

		CanonicalName: "TextInput",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::TextDomain",

		CanonicalName: "TextDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::UpperInput",

		CanonicalName: "UpperInput",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::UpperDomain",

		CanonicalName: "UpperDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::LoopDomain",

		CanonicalName: "LoopDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::Recorder",

		CanonicalName: "Recorder",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::Refusing",

		CanonicalName: "Refusing",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::CachedInput",

		CanonicalName: "CachedInput",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::CachedDomain",

		CanonicalName: "CachedDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::ZeroIdentityDomain",

		CanonicalName: "ZeroIdentityDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::OverrideIdentityDomain",

		CanonicalName: "OverrideIdentityDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::OpaqueDomain",

		CanonicalName: "OpaqueDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::ConditionalInput",

		CanonicalName: "ConditionalInput",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Derivation::ConditionalDomain",

		CanonicalName: "ConditionalDomain",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Domain",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::ExecutionSizing::Mark",

		CanonicalName: "Mark",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::FactScan::Payload",

		CanonicalName: "Payload",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Remap::AddCount",

		CanonicalName: "AddCount",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Remap::AddFloat",

		CanonicalName: "AddFloat",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Transformation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Remap::JoinText",

		CanonicalName: "JoinText",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::Remap::CountedCombine",

		CanonicalName: "CountedCombine",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Transformation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Test::StageCache::Environment_Restore",

		CanonicalName: "Environment_Restore",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Input::Struct",

		CanonicalName: "BuildInfoInputRow",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Model::Struct",

		CanonicalName: "BuildInfoModelRow",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Canonical::sealed::Sealed",

		CanonicalName: "Sealed",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Canonical::Value",

		CanonicalName: "Value",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Configuration::Struct",

		CanonicalName: "IdentityConfigurationRow",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Coverage::Wire::Struct",

		CanonicalName: "CoverageWire",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Coverage::Enum",

		CanonicalName: "IdentityCoverageEnum",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Digest::Type",

		CanonicalName: "IdentityDigest",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Domain::Name::Type::Type",

		CanonicalName: "DomainNameType",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Domain::Question::Enum",

		CanonicalName: "DomainQuestion",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Error::Enum",

		CanonicalName: "IdentityErrorEnum",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Evidence::Struct",

		CanonicalName: "IdentityEvidence",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Class::Enum",

		CanonicalName: "InventoryClass",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Environment::Struct",

		CanonicalName: "InventoryEnvironment",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Tests::Fixture",

		CanonicalName: "Fixture",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Struct",

		CanonicalName: "IdentityInventory",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Struct",

		CanonicalName: "IdentityIdentity",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Profile::Enum",

		CanonicalName: "IdentityProfile",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Render::Address::Struct",

		CanonicalName: "RenderAddress",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Render::Projection::Enum",

		CanonicalName: "RenderProjection",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Schema::Type",

		CanonicalName: "IdentitySchema",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Schema_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Entry::Struct",

		CanonicalName: "SnapshotEntryRow",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Tree::Struct",

		CanonicalName: "SnapshotTree",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Struct",

		CanonicalName: "IdentitySnapshotRow",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Algebra::Algebra",

		CanonicalName: "Algebra",

		OldPath: P356,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Carried::Struct",

		CanonicalName: "KernelCarried",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Coalgebra::Coalgebra",

		CanonicalName: "Coalgebra",

		OldPath: P358,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Fix::Error::Enum",

		CanonicalName: "FixErrorEnum",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::For::Struct",

		CanonicalName: "KernelFor",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Group::Struct",

		CanonicalName: "KernelGroup",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Identity::Digest::Type",

		CanonicalName: "IdentityDigest",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Lens::Struct",

		CanonicalName: "KernelLens",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Optional::Enum",

		CanonicalName: "KernelOptional",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Position::Struct",

		CanonicalName: "KernelPosition",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Recursor::Recursor",

		CanonicalName: "Recursor",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Refusal::Kind::Enum",

		CanonicalName: "RefusalKindEnum",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Refusal::Struct",

		CanonicalName: "KernelRefusal",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Shape::Enum",

		CanonicalName: "KernelShapeEnum",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Test::Support::Algebra::Arity::Struct",

		CanonicalName: "AlgebraArity",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Test::Support::Algebra::Count::Struct",

		CanonicalName: "AlgebraCount",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Test::Support::Lens::Person::Struct",

		CanonicalName: "LensPerson",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Test::Support::Recursor::Double::Struct",

		CanonicalName: "RecursorDouble",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Kernel::Test::Support::Recursor::Refuse::Struct",

		CanonicalName: "RecursorRefuse",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::BlockBody::Struct",

		CanonicalName: "CarrierBlockBody",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::BlockRow",

		CanonicalName: "BlockRow",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::DeclarationBody::Struct",

		CanonicalName: "CarrierDeclarationBody",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::DeclarationRow",

		CanonicalName: "DeclarationRow",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::TableBody::Struct",

		CanonicalName: "CarrierTableBody",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Carrier::TableRow",

		CanonicalName: "TableRow",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Block::Body::Enum",

		CanonicalName: "BlockBodyEnumType",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Block::Declaration::Struct",

		CanonicalName: "BlockDeclaration",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Block::Step::Struct",

		CanonicalName: "BlockStepRow",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Block::Struct",

		CanonicalName: "DeclareBlock",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Cursor::Struct",

		CanonicalName: "DeclareCursor",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Folder::Struct",

		CanonicalName: "DeclareFolder",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Declare::Index::Struct",

		CanonicalName: "DeclareIndex",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Delimiter::Enum",

		CanonicalName: "TokenDelimiter",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Kind::Enum",

		CanonicalName: "TokenKindEnum",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Token::Leaf::Struct",

		CanonicalName: "TokenLeaf",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Tree::Group::Struct",

		CanonicalName: "TreeGroup",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Lexeme::Piece::Enum",

		CanonicalName: "LexemePiece",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Pipeline::Expand::Step::Struct",

		CanonicalName: "ExpandStepRow",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Pipeline::Table::Atom::Struct",

		CanonicalName: "TableAtom",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Pipeline::Table::Shape::Struct",

		CanonicalName: "TableShapeRow",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::Pipeline::Table::Struct",

		CanonicalName: "PipelineTable",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Activation::Struct",

		CanonicalName: "ActivationActivation",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Cue::Struct",

		CanonicalName: "ActivationCue",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Guard::Struct",

		CanonicalName: "ActivationGuard",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Invocation::Struct",

		CanonicalName: "ActivationInvocation",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Machine::Enum",

		CanonicalName: "ActivationMachine",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Outcome::Enum",

		CanonicalName: "ActivationOutcomeEnum",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Reason::Enum",

		CanonicalName: "ActivationReason",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::Receipt::Struct",

		CanonicalName: "ActivationReceipt",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Activation::State::Enum",

		CanonicalName: "ActivationStateEnum",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ContextBody::Struct",

		CanonicalName: "OperationalContextRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["OperationalContextRow", "ContextKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ContextRow",

		CanonicalName: "OperationalContextRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["OperationalContextRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ActivationBody::Struct",

		CanonicalName: "CarrierActivationBody",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ActivationRow",

		CanonicalName: "ActivationRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::InvocationBody::Struct",

		CanonicalName: "CarrierInvocationBody",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::InvocationRow",

		CanonicalName: "InvocationRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ReceiptBody::Struct",

		CanonicalName: "CarrierReceiptBody",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ReceiptRow",

		CanonicalName: "ReceiptRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::CueBody::Struct",

		CanonicalName: "CarrierCueBody",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::CueRow",

		CanonicalName: "CueRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::GuardBody::Struct",

		CanonicalName: "CarrierGuardBody",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::GuardRow",

		CanonicalName: "GuardRow",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Context::Restore::Struct",

		CanonicalName: "ContextRestore",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Context::Type::Struct",

		CanonicalName: "OperationalContextRow",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionBody::Struct",

		CanonicalName: "CarrierProjectionBody",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionRow",

		CanonicalName: "ProjectionRow",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanBody::Struct",

		CanonicalName: "RenderPlanRow",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderPlanRow", "ProjectionPlanKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanRow",

		CanonicalName: "RenderPlanRow",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderPlanRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnBody::Struct",

		CanonicalName: "RenderColumn",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderColumn", "ProjectionColumnKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnRow",

		CanonicalName: "RenderColumn",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderColumn"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::RenderCellBody::Struct",

		CanonicalName: "RenderCell",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RenderCell", "RenderCellKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::RenderCellRow",

		CanonicalName: "RenderCell",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RenderCell"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Cell::Enum",

		CanonicalName: "RenderCell",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Column::Struct",

		CanonicalName: "RenderColumn",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Plan::Struct",

		CanonicalName: "RenderPlanRow",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Test::File::Scratch::Struct",

		CanonicalName: "FileScratch",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Capture::Null::Struct",

		CanonicalName: "CaptureNull",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Capture::Ring::Struct",

		CanonicalName: "CaptureRing",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Capture::Trait::Trait",

		CanonicalName: "PulseCapture",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::SpanBody::Struct",

		CanonicalName: "PulseSpan",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["PulseSpan", "SpanKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::SpanRow",

		CanonicalName: "PulseSpan",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["PulseSpan"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::EntryBody::Struct",

		CanonicalName: "Row",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::EntryRow",

		CanonicalName: "Row",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::WatchBody::Struct",

		CanonicalName: "RecordWatch",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["RecordWatch", "WatchKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::WatchRow",

		CanonicalName: "RecordWatch",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["RecordWatch"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingBody::Struct",

		CanonicalName: "CaptureRing",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["CaptureRing", "CaptureRingKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingRow",

		CanonicalName: "CaptureRing",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["CaptureRing"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Record::Entry::Struct",

		CanonicalName: "Row",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Container",

		Dependencies: &["Row", "RecordKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Record::Watch::Struct",

		CanonicalName: "RecordWatch",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Span::Struct",

		CanonicalName: "PulseSpan",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactive::Carrier::ScheduleBody::Struct",

		CanonicalName: "CarrierScheduleBody",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactive::Carrier::ScheduleRow",

		CanonicalName: "ScheduleRow",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Actor::Outbox::Outbox",

		CanonicalName: "Outbox",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Actor::Proactor::Proactor",

		CanonicalName: "Proactor",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Actor::ProactorHandle::ProactorHandle",

		CanonicalName: "ProactorHandle",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Actor::Reactor::Reactor",

		CanonicalName: "Reactor",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Actor::ReactorHandle::ReactorHandle",

		CanonicalName: "ReactorHandle",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::BytePort::BytePort",

		CanonicalName: "BytePort",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::BytePort::BytePortReceiver",

		CanonicalName: "BytePortReceiver",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::BytePort::ByteSendError",

		CanonicalName: "ByteSendError",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::BytePort::ByteTrySendError",

		CanonicalName: "ByteTrySendError",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::ByteRing::ByteRing",

		CanonicalName: "ByteRing",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Capability::Capability",

		CanonicalName: "Capability",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::CapabilitySet::CapabilitySet",

		CanonicalName: "CapabilitySet",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Coverage::Coverage",

		CanonicalName: "Coverage",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Fallback::Fallback",

		CanonicalName: "Fallback",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Requirement::Requirement",

		CanonicalName: "Requirement",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Resolution::Resolution",

		CanonicalName: "Resolution",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::Route::Route",

		CanonicalName: "Route",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Codec::CodecError::CodecError",

		CanonicalName: "CodecError",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Codec::Shape::Shape",

		CanonicalName: "Shape",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Certificate::Certificate",

		CanonicalName: "Certificate",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::CertificateKind::CertificateContainer",

		CanonicalName: "CertificateContainer",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::CertificateKind::CertificateNotice",

		CanonicalName: "CertificateNotice",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Check::Check",

		CanonicalName: "Check",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::OracleKind::OracleKind",

		CanonicalName: "OracleKind",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Report::Aggregate",

		CanonicalName: "Aggregate",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Aggregate",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Report::Report",

		CanonicalName: "Report",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Suite::Suite",

		CanonicalName: "Suite",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::Verdict::Verdict",

		CanonicalName: "Verdict",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Classification::Classification",

		CanonicalName: "Classification",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Confidence::Confidence",

		CanonicalName: "Confidence",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlan::CoveragePlan",

		CanonicalName: "CoveragePlan",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoverageReport::CoverageReport",

		CanonicalName: "CoverageReport",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Decision::Decision",

		CanonicalName: "Decision",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Flags::Flags",

		CanonicalName: "Flags",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapEntry::GapEntry",

		CanonicalName: "GapEntry",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapCounts",

		CanonicalName: "GapCounts",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapState",

		CanonicalName: "GapState",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapRing::GapRing",

		CanonicalName: "GapRing",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::RouteCounts::RouteCounts",

		CanonicalName: "RouteCounts",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::Rule::Rule",

		CanonicalName: "Rule",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::RuleKind::RuleKind",

		CanonicalName: "RuleKind",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::CancelToken::CancelToken",

		CanonicalName: "CancelToken",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::CancelToken::CancelGuard",

		CanonicalName: "CancelGuard",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Command::JobFuture",

		CanonicalName: "JobFuture",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Command::JobFactory",

		CanonicalName: "JobFactory",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Command::ActorSlot",

		CanonicalName: "ActorSlot",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Command::Command",

		CanonicalName: "Command",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Counters::Counters",

		CanonicalName: "Counters",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Event::RejectReason",

		CanonicalName: "RejectReason",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Event::Event",

		CanonicalName: "Event",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Flight::Flight",

		CanonicalName: "Flight",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Forward::Forward",

		CanonicalName: "Forward",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Forward::Completion",

		CanonicalName: "Completion",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Forward::Event",

		CanonicalName: "Event",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Handle::HandleInner",

		CanonicalName: "HandleInner",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobError::JobError",

		CanonicalName: "JobError",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Options::Options",

		CanonicalName: "Options",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Record::Record",

		CanonicalName: "Record",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::RecordCause::RecordCause",

		CanonicalName: "RecordCause",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::RecordKind::RecordKind",

		CanonicalName: "RecordKind",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Session::Session",

		CanonicalName: "Session",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Session::Command",

		CanonicalName: "Command",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Session::Event",

		CanonicalName: "Event",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Latest::Latest",

		CanonicalName: "Latest",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::AttemptPolicy::AttemptPolicy",

		CanonicalName: "AttemptPolicy",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Completion::Completion",

		CanonicalName: "Completion",

		OldPath: P469,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::CompletionStatus::CompletionStatus",

		CanonicalName: "CompletionStatus",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Inner::Inner",

		CanonicalName: "Inner",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Metrics::Metrics",

		CanonicalName: "Metrics",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::MetricsSnapshot::MetricsSnapshot",

		CanonicalName: "MetricsSnapshot",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationError::OperationError",

		CanonicalName: "OperationError",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationHandle::OperationHandle",

		CanonicalName: "OperationHandle",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Operations::Operations",

		CanonicalName: "Operations",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Pending::Pending",

		CanonicalName: "Pending",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Registry::Registry",

		CanonicalName: "Registry",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::Step::Step",

		CanonicalName: "Step",

		OldPath: P480,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::SubmitError::SubmitError",

		CanonicalName: "SubmitError",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Port::Port",

		CanonicalName: "Port",

		OldPath: P482,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::RequestSlab::RequestKey",

		CanonicalName: "RequestKey",

		OldPath: P483,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::RequestSlab::RequestSlab",

		CanonicalName: "RequestSlab",

		OldPath: P483,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Ring::Ring",

		CanonicalName: "Ring",

		OldPath: P484,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Candidate::Candidate",

		CanonicalName: "Candidate",

		OldPath: P485,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Contract::Contract",

		CanonicalName: "Contract",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Decision::Decision",

		CanonicalName: "Decision",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Endpoint::Endpoint",

		CanonicalName: "Endpoint",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::EndpointStats::EndpointStats",

		CanonicalName: "EndpointStats",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Fidelity::Fidelity",

		CanonicalName: "Fidelity",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Health::Health",

		CanonicalName: "Health",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Kind::Kind",

		CanonicalName: "Kind",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Ledger::State",

		CanonicalName: "State",

		OldPath: P493,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Ledger::Ledger",

		CanonicalName: "Ledger",

		OldPath: P493,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Observation::Observation",

		CanonicalName: "Observation",

		OldPath: P494,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationReport::ObservationReport",

		CanonicalName: "ObservationReport",

		OldPath: P495,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P496,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::PlanReport::PlanReport",

		CanonicalName: "PlanReport",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P498,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ResultKind::ResultKind",

		CanonicalName: "ResultKind",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Route::Route",

		CanonicalName: "Route",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::Router::Router",

		CanonicalName: "Router",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P502,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::DescriptorKind::DescriptorContainer",

		CanonicalName: "DescriptorContainer",

		OldPath: P503,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::DescriptorKind::DescriptorNotice",

		CanonicalName: "DescriptorNotice",

		OldPath: P503,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Mechanism::Mechanism",

		CanonicalName: "Mechanism",

		OldPath: P504,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Param::Param",

		CanonicalName: "Param",

		OldPath: P505,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Plane::Plane",

		CanonicalName: "Plane",

		OldPath: P506,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::ReturnKind::ReturnKind",

		CanonicalName: "ReturnKind",

		OldPath: P507,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Schema::Schema",

		CanonicalName: "Schema",

		OldPath: P508,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::SchemaSummary::SchemaSummary",

		CanonicalName: "SchemaSummary",

		OldPath: P509,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Signature::Parse::Step",

		CanonicalName: "Step",

		OldPath: P510,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Schema::Signature::Signature",

		CanonicalName: "Signature",

		OldPath: P511,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Scratch::Scratch",

		CanonicalName: "Scratch",

		OldPath: P512,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::ChildExit::ChildExit",

		CanonicalName: "ChildExit",

		OldPath: P513,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::ChildID::ChildID",

		CanonicalName: "ChildID",

		OldPath: P514,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::ChildOutcome::ChildOutcome",

		CanonicalName: "ChildOutcome",

		OldPath: P515,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::RestartPolicy::RestartPolicy",

		CanonicalName: "RestartPolicy",

		OldPath: P516,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::Factory",

		CanonicalName: "Factory",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::ChildRecord",

		CanonicalName: "ChildRecord",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Supervisor::Supervisor",

		CanonicalName: "Supervisor",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Command",

		CanonicalName: "Command",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Event",

		CanonicalName: "Event",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Counter",

		CanonicalName: "Counter",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::BatchCommand",

		CanonicalName: "BatchCommand",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::BatchEvent",

		CanonicalName: "BatchEvent",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Batcher",

		CanonicalName: "Batcher",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Actor_Orders_Replies_And_Batches::Sink",

		CanonicalName: "Sink",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::API_Surface::Grouped_Leading::Echo",

		CanonicalName: "Echo",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::API_Surface::Split::Echo",

		CanonicalName: "Echo",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Severance",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::BestEffort_Degrades_Predictably::TestError",

		CanonicalName: "TestError",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::TransientOnly",

		CanonicalName: "TransientOnly",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::IOBestEffort",

		CanonicalName: "IOBestEffort",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Metrics_And_Retries::FixedOnly",

		CanonicalName: "FixedOnly",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Delivered",

		CanonicalName: "Delivered",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Harness",

		CanonicalName: "Harness",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Forward",

		CanonicalName: "Forward",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Completion",

		CanonicalName: "Completion",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Operation_Support::Event",

		CanonicalName: "Event",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Completion",

		CanonicalName: "Completion",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Event",

		CanonicalName: "Event",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Proactor_Orders_And_Batches::Collector",

		CanonicalName: "Collector",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Ring_Helpers_And_Properties::Lcg",

		CanonicalName: "Lcg",

		OldPath: P524,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::Echo",

		CanonicalName: "Echo",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::Forward",

		CanonicalName: "Forward",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Test::Round::Supervisor_Supervises_Children::DropMarker",

		CanonicalName: "DropMarker",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Carrier::CellBody::Struct",

		CanonicalName: "CarrierCellBody",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Carrier::CellRow",

		CanonicalName: "CellRow",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Query::Row::Keyed_Row::Trait",

		CanonicalName: "RowKeyed_Row",

		OldPath: P527,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Query::Row::Link_Row::Trait",

		CanonicalName: "RowLink_Row",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Query::Row::Path_Row::Trait",

		CanonicalName: "RowPath_Row",

		OldPath: P529,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Reflow::Row::Trait",

		CanonicalName: "ReflowRowTrait",

		OldPath: P530,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Test::Query::Support::KeyedItem::Struct",

		CanonicalName: "SupportKeyedItem",

		OldPath: P531,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Test::Query::Support::LinkItem::Struct",

		CanonicalName: "SupportLinkItem",

		OldPath: P532,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Test::Query::Support::PathItem::Struct",

		CanonicalName: "SupportPathItem",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::Test::Reflow::Support::Record::Struct",

		CanonicalName: "SupportRecordRow",

		OldPath: P534,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Check::Diagnostic::Struct",

		CanonicalName: "CheckDiagnostic",

		OldPath: P535,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Emit::Cell_Token::Trait",

		CanonicalName: "EmitCell_Token",

		OldPath: P536,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Input",

		CanonicalName: "Input",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Flag",

		CanonicalName: "Flag",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Output",

		CanonicalName: "Output",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Source_Info",

		CanonicalName: "Source_Info",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::Counts",

		CanonicalName: "Counts",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Derivation::PlatformFreeze",

		CanonicalName: "PlatformFreeze",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Source::Export",

		CanonicalName: "Export",

		OldPath: P538,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Flag",

		CanonicalName: "Flag",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Token",

		CanonicalName: "Token",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Values::Parser",

		CanonicalName: "Parser",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Generation::Artifact::Kind::Trait",

		CanonicalName: "ArtifactKindTrait",

		OldPath: P540,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Generation::Artifact::Machine::Struct",

		CanonicalName: "ArtifactMachine",

		OldPath: P541,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Generation::Effect::Apply::Outcome::Struct",

		CanonicalName: "ApplyOutcomeRow",

		OldPath: P542,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Generation::Effect::Apply::Stage::Trait",

		CanonicalName: "ApplyStageTrait",

		OldPath: P543,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Generation::Effect::Enum",

		CanonicalName: "GenerationEffect",

		OldPath: P544,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Manifest::Report",

		CanonicalName: "Report",

		OldPath: P545,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Record::Envelope",

		CanonicalName: "Envelope",

		OldPath: P546,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Struct",

		CanonicalName: "FactScanSession",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Inner",

		CanonicalName: "Inner",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Session::Pending",

		CanonicalName: "Pending",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Enum::Enum",

		CanonicalName: "FactScanShard",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Migrate::Tally",

		CanonicalName: "Tally",

		OldPath: P549,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Cache::FactScan::Shard::Session::Struct",

		CanonicalName: "ShardSessionRow",

		OldPath: P550,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Contract::Schema::Hole::Struct",

		CanonicalName: "SchemaHole",

		OldPath: P551,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Contract::Schema::Member",

		CanonicalName: "Member",

		OldPath: P552,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Contract::Service::Resolution",

		CanonicalName: "Resolution",

		OldPath: P553,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Codec::Column_View",

		CanonicalName: "Column_View",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Codec::Value_View",

		CanonicalName: "Value_View",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Codec::View",

		CanonicalName: "View",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Collect::Outcome",

		CanonicalName: "Outcome",

		OldPath: P555,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Column::Type",

		CanonicalName: "DerivedColumn",

		OldPath: P556,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Decision::Reason",

		CanonicalName: "Reason",

		OldPath: P557,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Decision::Struct",

		CanonicalName: "CompactDecisionRow",

		OldPath: P557,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Metrics::Struct",

		CanonicalName: "CompactMetricsRow",

		OldPath: P558,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Metrics::State",

		CanonicalName: "State",

		OldPath: P558,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Outcome::Struct",

		CanonicalName: "CompactOutcomeRow",

		OldPath: P559,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Policy::Struct",

		CanonicalName: "CompactPolicy",

		OldPath: P560,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Compact::Usage::Struct",

		CanonicalName: "CompactUsage",

		OldPath: P561,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Kind::Enum",

		CanonicalName: "DerivedKindEnum",

		OldPath: P562,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Kind::Subject",

		CanonicalName: "Subject",

		OldPath: P562,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Migration::Step::Type",

		CanonicalName: "MigrationStepType",

		OldPath: P563,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Publish::Kind_Write",

		CanonicalName: "Kind_Write",

		OldPath: P564,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Read::Snapshot::Type",

		CanonicalName: "ReadSnapshotType",

		OldPath: P565,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Repair::Outcome",

		CanonicalName: "Outcome",

		OldPath: P566,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Row::Type",

		CanonicalName: "DerivedRowType",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Row::Body::Struct",

		CanonicalName: "RowBodyRow",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Row::DerivedSubject",

		CanonicalName: "DerivedSubject",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Row::DerivedContainer",

		CanonicalName: "DerivedContainer",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Schema::Column::Type",

		CanonicalName: "SchemaColumnType",

		OldPath: P568,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Schema::Declaration::Type",

		CanonicalName: "SchemaDeclaration",

		OldPath: P569,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Schema::Shape::Enum",

		CanonicalName: "SchemaShapeEnum",

		OldPath: P570,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::Value::Enum",

		CanonicalName: "DerivedValueEnum",

		OldPath: P571,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Derived::View::Type",

		CanonicalName: "DerivedViewType",

		OldPath: P572,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Flow::Fanout::Change::Struct",

		CanonicalName: "FanoutChangeRow",

		OldPath: P573,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Flow::Fanout::Type",

		CanonicalName: "FlowFanout",

		OldPath: P574,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Flow::Rail::Touch",

		CanonicalName: "Touch",

		OldPath: P575,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Flow::Reducer::External::Type",

		CanonicalName: "ReducerExternal",

		OldPath: P576,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Flow::Stream::Step",

		CanonicalName: "Step",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Codec::Cursor",

		CanonicalName: "Cursor",

		OldPath: P578,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Discard::Counter::Struct",

		CanonicalName: "DiscardCounter",

		OldPath: P579,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Discard::Reason::Struct",

		CanonicalName: "DiscardReasonRow",

		OldPath: P580,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Discard::Scan::Struct",

		CanonicalName: "DiscardScan",

		OldPath: P581,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Row_Diff::Plan",

		CanonicalName: "Plan",

		OldPath: P582,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Row_Diff::Outcome",

		CanonicalName: "Outcome",

		OldPath: P582,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Type",

		CanonicalName: "FamilySnapshotType",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Source",

		CanonicalName: "Source",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Read_State",

		CanonicalName: "Read_State",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Family::Snapshot::Read_Scope",

		CanonicalName: "Read_Scope",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Replay::State::Struct",

		CanonicalName: "ReplayStateRow",

		OldPath: P584,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Snapshot::Emit::Struct",

		CanonicalName: "SnapshotEmit",

		OldPath: P585,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Snapshot::Type",

		CanonicalName: "FoundationSnapshotType",

		OldPath: P586,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Foundation::Spec::Spec",

		CanonicalName: "Spec",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::Join::Surface_S2",

		CanonicalName: "Surface_S2",

		OldPath: P588,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::Query::Database::Store::Struct",

		CanonicalName: "DatabaseStoreRow",

		OldPath: P589,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::Query::Database::Trait::Trait",

		CanonicalName: "QueryDatabase",

		OldPath: P590,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::Query::Table::Struct",

		CanonicalName: "QueryTable",

		OldPath: P591,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::S2::Address::Reflow::Outcome",

		CanonicalName: "Outcome",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Inventory::Surface::Census_Row",

		CanonicalName: "Census_Row",

		OldPath: P593,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Knowledge::Carrier::Project::Outcome",

		CanonicalName: "Outcome",

		OldPath: P594,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Knowledge::Tree::Acc",

		CanonicalName: "Acc",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Lifecycle::Delta::Change",

		CanonicalName: "Change",

		OldPath: P596,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Lifecycle::Derived::Value",

		CanonicalName: "Value",

		OldPath: P597,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Lifecycle::State::Step::Struct",

		CanonicalName: "StateStepRow",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Lifecycle::Transition::Derive::Row",

		CanonicalName: "Row",

		OldPath: P599,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Projection::Column::Index",

		CanonicalName: "Index",

		OldPath: P600,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Projection::Listener::Delta::Struct",

		CanonicalName: "ListenerDelta",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Projection::Listener::Update",

		CanonicalName: "Update",

		OldPath: P602,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Projection::View::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P604,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Junction::Board::Struct",

		CanonicalName: "JunctionBoard",

		OldPath: P606,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Junction::Junction::Struct",

		CanonicalName: "JunctionJunction",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Junction::Producer::Trait",

		CanonicalName: "JunctionProducer",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Junction::State::Enum",

		CanonicalName: "JunctionStateEnum",

		OldPath: P609,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Poll::Need::Struct",

		CanonicalName: "PollNeed",

		OldPath: P610,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Poll::Readiness::Struct",

		CanonicalName: "PollReadiness",

		OldPath: P611,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Runtime::Publish::Published::Struct",

		CanonicalName: "PublishPublished",

		OldPath: P612,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Shard::Enum::Enum",

		CanonicalName: "StoreShardEnum",

		OldPath: P613,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Shard::Manifest::Struct",

		CanonicalName: "ShardManifest",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Shard::Verify::Mismatch",

		CanonicalName: "Mismatch",

		OldPath: P615,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::Contribution::Fact",

		CanonicalName: "Fact",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionMenu",

		CanonicalName: "ExtensionMenu",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionKeybinding",

		CanonicalName: "ExtensionKeybinding",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionConfigurationDefault",

		CanonicalName: "ExtensionConfigurationDefault",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionConfiguration",

		CanonicalName: "ExtensionConfiguration",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionView",

		CanonicalName: "ExtensionView",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionViewContainer",

		CanonicalName: "ExtensionViewContainer",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionLanguage",

		CanonicalName: "ExtensionLanguage",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionGrammar",

		CanonicalName: "ExtensionGrammar",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionTheme",

		CanonicalName: "ExtensionTheme",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::ContributionExtension::ExtensionSection",

		CanonicalName: "ExtensionSection",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::FactScan::FactScanMatch",

		CanonicalName: "FactScanMatch",

		OldPath: P618,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::FactSnapshot::FactSnapshotTable",

		CanonicalName: "FactSnapshotTable",

		OldPath: P619,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeProtocol::Fact",

		CanonicalName: "Fact",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam",

		CanonicalName: "VSCodeProtocolParam",

		OldPath: P621,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeSchema::Fact",

		CanonicalName: "Fact",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaAPI::VSCodeSchemaAPIParam",

		CanonicalName: "VSCodeSchemaAPIParam",

		OldPath: P623,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaInterface::VSCodeSchemaField",

		CanonicalName: "VSCodeSchemaField",

		OldPath: P624,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeSchemaMethod::VSCodeSchemaParam",

		CanonicalName: "VSCodeSchemaParam",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeType::VSCodeTypeMember",

		CanonicalName: "VSCodeTypeMember",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Upstream::VSCodeType::VSCodeTypeHole",

		CanonicalName: "VSCodeTypeHole",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Workflow::Claim::Type",

		CanonicalName: "WorkflowClaim",

		OldPath: P627,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Statement_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Test::Discard::ack_with_answers_null_for_a_non_string_error_type::Other",

		CanonicalName: "Other",

		OldPath: P628,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Test::Support::Runtime::Junction::Realize::Struct",

		CanonicalName: "JunctionRealize",

		OldPath: P629,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Test::Support::Runtime::Junction::Silent::Struct",

		CanonicalName: "JunctionSilent",

		OldPath: P630,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Test::Support::Shared::Fixture::Struct",

		CanonicalName: "SharedFixture",

		OldPath: P631,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Blank::Scan::Struct",

		CanonicalName: "BlankScan",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Blank::State::Struct",

		CanonicalName: "BlankStateRow",

		OldPath: P633,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Blank::TypeScript::Info::Struct",

		CanonicalName: "TypeScriptInfo",

		OldPath: P634,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Keys::Collect::Script_Collector::Struct",

		CanonicalName: "CollectScript_Collector",

		OldPath: P635,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Keys::Entry::Struct",

		CanonicalName: "KeysEntryRow",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Style::Keys::Object_Literal::Struct",

		CanonicalName: "KeysObject_Literal",

		OldPath: P637,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Carrier::SummaryBody::Struct",

		CanonicalName: "SyntacticSummaryRow",

		OldPath: P638,

		NewPath: Some(P641),

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["SyntacticSummaryRow", "SummaryKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Carrier::SummaryRow",

		CanonicalName: "SyntacticSummaryRow",

		OldPath: P638,

		NewPath: Some(P641),

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Removed_CarrierBody",

		Dependencies: &["SyntacticSummaryRow", "SummaryKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Fault::Enum",

		CanonicalName: "SyntacticFaultEnum",

		OldPath: P639,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Item::Struct",

		CanonicalName: "SummaryItemRow",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Type::Struct",

		CanonicalName: "SyntacticSummaryRow",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Text::Patch::Edit::Struct",

		CanonicalName: "PatchEdit",

		OldPath: P642,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Text::Patch::Refusal::Enum",

		CanonicalName: "PatchRefusal",

		OldPath: P643,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Bind::Binder",

		CanonicalName: "Binder",

		OldPath: P644,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Emit::Fault::Enum",

		CanonicalName: "EmitFaultEnum",

		OldPath: P645,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Contract::Commit::Struct",

		CanonicalName: "ContractCommit",

		OldPath: P646,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Contract::State::Enum",

		CanonicalName: "ContractStateEnum",

		OldPath: P647,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Machine::Struct",

		CanonicalName: "TypeScriptMachine",

		OldPath: P648,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::Struct",

		CanonicalName: "DeclareDeclaration",

		OldPath: P649,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::Struct",

		CanonicalName: "DeclareImport",

		OldPath: P650,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::Struct",

		CanonicalName: "DeclareImport_Decl",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Kind::Enum",

		CanonicalName: "DeclareKindEnum",

		OldPath: P652,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::Struct",

		CanonicalName: "DeclarePatch",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::Struct",

		CanonicalName: "DeclareType_Decl",

		OldPath: P654,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::Struct",

		CanonicalName: "DeclareType_Member",

		OldPath: P655,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Section::Enum",

		CanonicalName: "ModuleSection",

		OldPath: P656,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Struct",

		CanonicalName: "ModelModule",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::Struct",

		CanonicalName: "ModelSourceRow",

		OldPath: P658,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Type::Enum",

		CanonicalName: "TypeScriptModelEnum",

		OldPath: P659,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Value::Enum",

		CanonicalName: "ModelValueEnum",

		OldPath: P660,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::Body",

		CanonicalName: "Body",

		OldPath: P661,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::Struct",

		CanonicalName: "ParseDiagnostic",

		OldPath: P661,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Call::Argument::Collector",

		CanonicalName: "Collector",

		OldPath: P662,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Edits::Struct",

		CanonicalName: "RewriteEdits",

		OldPath: P663,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Fault::Enum",

		CanonicalName: "RewriteFaultEnum",

		OldPath: P664,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Import_Call::Collector",

		CanonicalName: "Collector",

		OldPath: P665,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Import_Specifier::Collector",

		CanonicalName: "Collector",

		OldPath: P666,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Rewrite::Module::Source::Collector",

		CanonicalName: "Collector",

		OldPath: P667,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Capture::Struct",

		CanonicalName: "ValidateCapture",

		OldPath: P668,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::Body",

		CanonicalName: "Body",

		OldPath: P669,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::Struct",

		CanonicalName: "ValidateDiagnosticRow",

		OldPath: P669,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::Body",

		CanonicalName: "Body",

		OldPath: P670,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::Struct",

		CanonicalName: "ValidateReportRow",

		OldPath: P670,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Beta",

		CanonicalName: "Beta",

		OldPath: P671,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Gamma",

		CanonicalName: "Gamma",

		OldPath: P671,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Library::Parse::rust_file_summarises_items_and_imports::Delta",

		CanonicalName: "Delta",

		OldPath: P671,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Library::TypeScript::ast_rewrite_pass_uses_span_edits::Collector",

		CanonicalName: "Collector",

		OldPath: P672,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::Library::TypeScript::facade_reexports_preserve_upstream_types::Counter",

		CanonicalName: "Counter",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Descriptor::Key_Mode::Enum",

		CanonicalName: "DescriptorKey_Mode",

		OldPath: P674,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Descriptor::Struct",

		CanonicalName: "RecordDescriptor",

		OldPath: P675,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Storage::Open::Access::Write_Db::Struct",

		CanonicalName: "AccessWrite_Db",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Test::JSON::Support::Failing::Struct",

		CanonicalName: "SupportFailing",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Test::Row::Support::Item::Struct",

		CanonicalName: "SupportItemRow",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Environment::Guard",

		CanonicalName: "Guard",

		OldPath: P679,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Environment::Cache_Guard",

		CanonicalName: "Cache_Guard",

		OldPath: P679,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Scratch::Temp::Guard",

		CanonicalName: "Guard",

		OldPath: P680,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Stage::Capture::Guard::Guard",

		CanonicalName: "Guard",

		OldPath: P681,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::FindingContainer",

		CanonicalName: "FindingContainer",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::FindingNotice",

		CanonicalName: "FindingNotice",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::CertificateContainer",

		CanonicalName: "CertificateContainer",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::CertificateNotice",

		CanonicalName: "CertificateNotice",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::IdentityContainer",

		CanonicalName: "IdentityContainer",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::IdentityNotice",

		CanonicalName: "IdentityNotice",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ChannelSubject",

		CanonicalName: "ChannelSubject",

		OldPath: P682,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FacetKind",

		CanonicalName: "FacetKind",

		OldPath: P682,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ContainerKind",

		CanonicalName: "ContainerKind",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::UniverseSubject",

		CanonicalName: "UniverseSubject",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::LawSubject",

		CanonicalName: "LawSubject",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ConnectorSubject",

		CanonicalName: "ConnectorSubject",

		OldPath: P685,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::ProjectionSubject",

		CanonicalName: "ProjectionSubject",

		OldPath: P685,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityKind",

		CanonicalName: "FunctionalityKind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FunctionalityRegistryKind",

		CanonicalName: "FunctionalityRegistryKind",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Carrier::FrameworkDescriptorKind",

		CanonicalName: "FrameworkDescriptorKind",

		OldPath: P687,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Evidential::RecordKind",

		CanonicalName: "RecordKind",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Context::Type::ContextKind",

		CanonicalName: "ContextKind",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::ActivationKind",

		CanonicalName: "ActivationKind",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::InvocationKind",

		CanonicalName: "InvocationKind",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::ReceiptKind",

		CanonicalName: "ReceiptKind",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::CueKind",

		CanonicalName: "CueKind",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::GuardKind",

		CanonicalName: "GuardKind",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Vocabulary::Node::NodeKind",

		CanonicalName: "NodeKind",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connection::ConnectionKind",

		CanonicalName: "ConnectionKind",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Cell::CellKind",

		CanonicalName: "CellKind",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Port::PortKind",

		CanonicalName: "PortKind",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Attribute::AttributeKind",

		CanonicalName: "AttributeKind",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Compositional::Graph::Structure::Connective::ConnectiveKind",

		CanonicalName: "ConnectiveKind",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::RequirementKind",

		CanonicalName: "RequirementKind",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::ProjectionKind",

		CanonicalName: "ProjectionKind",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Plan::ProjectionPlanKind",

		CanonicalName: "ProjectionPlanKind",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Column::ProjectionColumnKind",

		CanonicalName: "ProjectionColumnKind",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Cell::RenderCellKind",

		CanonicalName: "RenderCellKind",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Span::SpanKind",

		CanonicalName: "SpanKind",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Record::Watch::WatchKind",

		CanonicalName: "WatchKind",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Capture::Ring::CaptureRingKind",

		CanonicalName: "CaptureRingKind",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactive::ScheduleKind",

		CanonicalName: "ScheduleKind",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Spatial::CellKind",

		CanonicalName: "CellKind",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::MaterialKind",

		CanonicalName: "MaterialKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::CoordinateKind",

		CanonicalName: "CoordinateKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::ProposalKind",

		CanonicalName: "ProposalKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composite::AtlasNodeKind",

		CanonicalName: "AtlasNodeKind",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Type::SummaryKind",

		CanonicalName: "SummaryKind",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Item::SummaryItemKind",

		CanonicalName: "SummaryItemKind",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::SourceKind",

		CanonicalName: "SourceKind",

		OldPath: P658,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::ModuleKind",

		CanonicalName: "ModuleKind",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::DeclarationKind",

		CanonicalName: "DeclarationKind",

		OldPath: P649,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::TypeDeclKind",

		CanonicalName: "TypeDeclKind",

		OldPath: P654,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::TypeMemberKind",

		CanonicalName: "TypeMemberKind",

		OldPath: P655,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::PatchKind",

		CanonicalName: "PatchKind",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::ImportKind",

		CanonicalName: "ImportKind",

		OldPath: P650,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::ImportDeclKind",

		CanonicalName: "ImportDeclKind",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Parse::Diagnostic::DiagnosticKind",

		CanonicalName: "DiagnosticKind",

		OldPath: P661,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Diagnostic::DiagnosticKind",

		CanonicalName: "DiagnosticKind",

		OldPath: P669,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Validate::Report::ReportKind",

		CanonicalName: "ReportKind",

		OldPath: P670,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Options::OptionsKind",

		CanonicalName: "OptionsKind",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::FailureKind",

		CanonicalName: "FailureKind",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Declaration::DeclarationKind",

		CanonicalName: "DeclarationKind",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::TelemetrySpanKind",

		CanonicalName: "TelemetrySpanKind",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::TelemetryEventKind",

		CanonicalName: "TelemetryEventKind",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Console::TelemetryMetricKind",

		CanonicalName: "TelemetryMetricKind",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::BlockKind",

		CanonicalName: "BlockKind",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::DeclarationKind",

		CanonicalName: "DeclarationKind",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lexical::TableKind",

		CanonicalName: "TableKind",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::EntryKind",

		CanonicalName: "RecordKind",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Schema",

		Dependencies: &["RecordKind", "Row"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Item::Body",

		CanonicalName: "Body",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Summary::Type::Body",

		CanonicalName: "Body",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Declaration::Body",

		CanonicalName: "Body",

		OldPath: P649,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import::Body",

		CanonicalName: "Body",

		OldPath: P650,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Import_Decl::Body",

		CanonicalName: "Body",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Patch::Body",

		CanonicalName: "Body",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Decl::Body",

		CanonicalName: "Body",

		OldPath: P654,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Declare::Type_Member::Body",

		CanonicalName: "Body",

		OldPath: P655,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Module::Body",

		CanonicalName: "Body",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::TypeScript::Model::Source::Body",

		CanonicalName: "Body",

		OldPath: P658,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Context::Type::Body",

		CanonicalName: "Body",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Capture::Ring::Body",

		CanonicalName: "Body",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Record::Watch::Body",

		CanonicalName: "Body",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Span::Body",

		CanonicalName: "Body",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Requirement::Declaration::Spec::Row",

		CanonicalName: "RequirementRow",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["RequirementKind", "Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Declaration::Body",

		CanonicalName: "Body",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Plan::Body",

		CanonicalName: "Body",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Column::Body",

		CanonicalName: "Body",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Cell::Body",

		CanonicalName: "Body",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Constructive::Carrier::RequirementKind",

		CanonicalName: "RequirementKind",

		OldPath: P688,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Carrier::OptionsKind",

		CanonicalName: "OptionsKind",

		OldPath: P689,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Mapped_CanonicalAlias_Schema",

		Dependencies: &["OptionsKind"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Eliminate::Contract::Options::Body",

		CanonicalName: "Body",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Carrier::DeclarationKind",

		CanonicalName: "DeclarationKind",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Test::Support::Defaults::Struct",

		CanonicalName: "Struct",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Test::Support::Flags::Struct",

		CanonicalName: "Struct",

		OldPath: P693,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::Class",

		CanonicalName: "Class",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::External_Row",

		CanonicalName: "External_Row",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Environment::Vocabulary::Derived_Row",

		CanonicalName: "Derived_Row",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Dependency::Lock_Package",

		CanonicalName: "Lock_Package",

		OldPath: P695,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Operational::Carrier::ContextKind",

		CanonicalName: "ContextKind",

		OldPath: P696,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionPlanKind",

		CanonicalName: "ProjectionPlanKind",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::ProjectionColumnKind",

		CanonicalName: "ProjectionColumnKind",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Carrier::RenderCellKind",

		CanonicalName: "RenderCellKind",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Projective::Render::Cell::Struct",

		CanonicalName: "Struct",

		OldPath: P698,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::SpanKind",

		CanonicalName: "SpanKind",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::WatchKind",

		CanonicalName: "WatchKind",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Pulse::Carrier::CaptureRingKind",

		CanonicalName: "CaptureRingKind",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rail::Descriptor::Ability",

		CanonicalName: "Ability",

		OldPath: P700,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Rail::Descriptor::Guard",

		CanonicalName: "Guard",

		OldPath: P700,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Store::Build::Freeze::Platform::Target::Target",

		CanonicalName: "Target",

		OldPath: P701,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Beta",

		CanonicalName: "Beta",

		OldPath: P702,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Gamma",

		CanonicalName: "Gamma",

		OldPath: P702,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Test::Library::Parse::rust_file_summarises_items_and_imports::Delta",

		CanonicalName: "Delta",

		OldPath: P702,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Test::Library::TypeScript::ast_rewrite_pass_uses_span_edits::Collector",

		CanonicalName: "Collector",

		OldPath: P703,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Syntactic::Test::Library::TypeScript::facade_reexports_preserve_upstream_types::Counter",

		CanonicalName: "Counter",

		OldPath: P704,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Operator::Enum",

		CanonicalName: "Enum",

		OldPath: P705,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Term",

		CanonicalName: "Term",

		OldPath: P705,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Query::Filter::Predicate::Type",

		CanonicalName: "Type",

		OldPath: P705,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Codec::Value::Enum",

		CanonicalName: "Enum",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Codec::Slot",

		CanonicalName: "Slot",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Codec::Row",

		CanonicalName: "Row",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Codec::Cursor",

		CanonicalName: "Cursor",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Descriptor::Ontology::Inputs",

		CanonicalName: "Inputs",

		OldPath: P707,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Tabular::Record::Descriptor::Hooks",

		CanonicalName: "Hooks",

		OldPath: P708,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Stage::Capture::RecordKind",

		CanonicalName: "RecordKind",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "TestSupport::Stage::Capture::RecordRow",

		CanonicalName: "RecordRow",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Test::Support::Defaults::SupportDefaults",

		CanonicalName: "SupportDefaults",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Factory::Test::Support::Flags::SupportFlags",

		CanonicalName: "SupportFlags",

		OldPath: P693,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobRecordKind",

		CanonicalName: "JobRecordKind",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobRecordContainer",

		CanonicalName: "JobRecordContainer",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobRecordNotice",

		CanonicalName: "JobRecordNotice",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobSnapshotKind",

		CanonicalName: "JobSnapshotKind",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobSnapshotContainer",

		CanonicalName: "JobSnapshotContainer",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobSnapshotNotice",

		CanonicalName: "JobSnapshotNotice",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobEventKind",

		CanonicalName: "JobEventKind",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobEventContainer",

		CanonicalName: "JobEventContainer",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Job::JobEventNotice",

		CanonicalName: "JobEventNotice",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionKind",

		CanonicalName: "OperationCompletionKind",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionContainer",

		CanonicalName: "OperationCompletionContainer",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationCompletionNotice",

		CanonicalName: "OperationCompletionNotice",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotKind",

		CanonicalName: "OperationMetricsSnapshotKind",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotContainer",

		CanonicalName: "OperationMetricsSnapshotContainer",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Operation::OperationMetricsSnapshotNotice",

		CanonicalName: "OperationMetricsSnapshotNotice",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapEntryKind",

		CanonicalName: "GapEntryKind",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapEntryContainer",

		CanonicalName: "GapEntryContainer",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::GapEntryNotice",

		CanonicalName: "GapEntryNotice",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportKind",

		CanonicalName: "CoverageReportKind",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportContainer",

		CanonicalName: "CoverageReportContainer",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoverageReportNotice",

		CanonicalName: "CoverageReportNotice",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanKind",

		CanonicalName: "CoveragePlanKind",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanContainer",

		CanonicalName: "CoveragePlanContainer",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Coverage::CoveragePlanNotice",

		CanonicalName: "CoveragePlanNotice",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::RequirementKind",

		CanonicalName: "RequirementKind",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::RequirementContainer",

		CanonicalName: "RequirementContainer",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::RequirementNotice",

		CanonicalName: "RequirementNotice",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::ResolutionKind",

		CanonicalName: "ResolutionKind",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::ResolutionContainer",

		CanonicalName: "ResolutionContainer",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::ResolutionNotice",

		CanonicalName: "ResolutionNotice",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::PlanKind",

		CanonicalName: "PlanKind",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::PlanContainer",

		CanonicalName: "PlanContainer",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Capability::PlanNotice",

		CanonicalName: "PlanNotice",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::CheckKind",

		CanonicalName: "CheckKind",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::CheckContainer",

		CanonicalName: "CheckContainer",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::CheckNotice",

		CanonicalName: "CheckNotice",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::SuiteKind",

		CanonicalName: "SuiteKind",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::SuiteContainer",

		CanonicalName: "SuiteContainer",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::SuiteNotice",

		CanonicalName: "SuiteNotice",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::ReportKind",

		CanonicalName: "ReportKind",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::ReportContainer",

		CanonicalName: "ReportContainer",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Conformance::ReportNotice",

		CanonicalName: "ReportNotice",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::PlanReportKind",

		CanonicalName: "PlanReportKind",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::PlanReportContainer",

		CanonicalName: "PlanReportContainer",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::PlanReportNotice",

		CanonicalName: "PlanReportNotice",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationKind",

		CanonicalName: "ObservationKind",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationContainer",

		CanonicalName: "ObservationContainer",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationNotice",

		CanonicalName: "ObservationNotice",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationReportKind",

		CanonicalName: "ObservationReportKind",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationReportContainer",

		CanonicalName: "ObservationReportContainer",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Reactor::Routing::ObservationReportNotice",

		CanonicalName: "ObservationReportNotice",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Evidence::EvidenceKind",

		CanonicalName: "EvidenceKind",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Evidence::EvidenceContainer",

		CanonicalName: "EvidenceContainer",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Evidence::EvidenceNotice",

		CanonicalName: "EvidenceNotice",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::SnapshotKind",

		CanonicalName: "SnapshotKind",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::SnapshotNotice",

		CanonicalName: "SnapshotNotice",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryKind",

		CanonicalName: "EntryKind",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryContainer",

		CanonicalName: "EntryContainer",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Entry::EntryNotice",

		CanonicalName: "EntryNotice",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeKind",

		CanonicalName: "TreeKind",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeContainer",

		CanonicalName: "TreeContainer",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Snapshot::Tree::TreeNotice",

		CanonicalName: "TreeNotice",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::InventoryKind",

		CanonicalName: "InventoryKind",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::InventoryContainer",

		CanonicalName: "InventoryContainer",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::InventoryNotice",

		CanonicalName: "InventoryNotice",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentKind",

		CanonicalName: "EnvironmentKind",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentContainer",

		CanonicalName: "EnvironmentContainer",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Inventory::Environment::EnvironmentNotice",

		CanonicalName: "EnvironmentNotice",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Profile::ProfileKind",

		CanonicalName: "ProfileKind",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Profile::ProfileContainer",

		CanonicalName: "ProfileContainer",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Profile::ProfileNotice",

		CanonicalName: "ProfileNotice",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Schema::SchemaKind",

		CanonicalName: "SchemaKind",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Schema::SchemaContainer",

		CanonicalName: "SchemaContainer",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Schema::SchemaNotice",

		CanonicalName: "SchemaNotice",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Coverage::CoverageKind",

		CanonicalName: "CoverageKind",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Coverage::CoverageContainer",

		CanonicalName: "CoverageContainer",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Coverage::CoverageNotice",

		CanonicalName: "CoverageNotice",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Digest::DigestKind",

		CanonicalName: "DigestKind",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Digest::DigestContainer",

		CanonicalName: "DigestContainer",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Digest::DigestNotice",

		CanonicalName: "DigestNotice",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Configuration::ConfigurationKind",

		CanonicalName: "ConfigurationKind",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Configuration::ConfigurationContainer",

		CanonicalName: "ConfigurationContainer",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Configuration::ConfigurationNotice",

		CanonicalName: "ConfigurationNotice",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoKind",

		CanonicalName: "BuildInfoKind",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoContainer",

		CanonicalName: "BuildInfoContainer",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Model::BuildInfoNotice",

		CanonicalName: "BuildInfoNotice",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputKind",

		CanonicalName: "BuildInfoInputKind",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputContainer",

		CanonicalName: "BuildInfoInputContainer",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::BuildInfo::Input::BuildInfoInputNotice",

		CanonicalName: "BuildInfoInputNotice",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressKind",

		CanonicalName: "RenderAddressKind",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressContainer",

		CanonicalName: "RenderAddressContainer",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Render::Address::RenderAddressNotice",

		CanonicalName: "RenderAddressNotice",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameKind",

		CanonicalName: "DomainNameKind",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameContainer",

		CanonicalName: "DomainNameContainer",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Identity::Domain::Name::Type::DomainNameNotice",

		CanonicalName: "DomainNameNotice",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::DigestRowKind",

		CanonicalName: "DigestRowKind",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::DigestRowContainer",

		CanonicalName: "DigestRowContainer",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::DigestRowNotice",

		CanonicalName: "DigestRowNotice",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::StageKind",

		CanonicalName: "StageKind",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::StageContainer",

		CanonicalName: "StageContainer",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::StageNotice",

		CanonicalName: "StageNotice",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::InvariantKind",

		CanonicalName: "InvariantKind",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::InvariantContainer",

		CanonicalName: "InvariantContainer",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::InvariantNotice",

		CanonicalName: "InvariantNotice",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::ProblemKind",

		CanonicalName: "ProblemKind",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::ProblemContainer",

		CanonicalName: "ProblemContainer",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Certificate::ProblemNotice",

		CanonicalName: "ProblemNotice",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::AuditKind",

		CanonicalName: "AuditKind",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::AuditContainer",

		CanonicalName: "AuditContainer",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::AuditNotice",

		CanonicalName: "AuditNotice",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::OutcomeKind",

		CanonicalName: "OutcomeKind",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::OutcomeContainer",

		CanonicalName: "OutcomeContainer",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::OutcomeNotice",

		CanonicalName: "OutcomeNotice",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsKind",

		CanonicalName: "ManifestFactsKind",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsContainer",

		CanonicalName: "ManifestFactsContainer",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Authorization::ManifestFactsNotice",

		CanonicalName: "ManifestFactsNotice",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::DependencyKind",

		CanonicalName: "DependencyKind",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::DependencyContainer",

		CanonicalName: "DependencyContainer",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::DependencyNotice",

		CanonicalName: "DependencyNotice",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::ArtifactKind",

		CanonicalName: "ArtifactKind",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::ArtifactContainer",

		CanonicalName: "ArtifactContainer",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::ArtifactNotice",

		CanonicalName: "ArtifactNotice",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::EmittedKind",

		CanonicalName: "EmittedKind",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::EmittedContainer",

		CanonicalName: "EmittedContainer",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Derivation::EmittedNotice",

		CanonicalName: "EmittedNotice",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationKind",

		CanonicalName: "CorrelationKind",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationContainer",

		CanonicalName: "CorrelationContainer",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::CorrelationNotice",

		CanonicalName: "CorrelationNotice",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotKind",

		CanonicalName: "SnapshotKind",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotContainer",

		CanonicalName: "SnapshotContainer",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Hosted::Diagnostic::SnapshotNotice",

		CanonicalName: "SnapshotNotice",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
