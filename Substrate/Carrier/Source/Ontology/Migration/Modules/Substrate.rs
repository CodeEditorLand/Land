//! # Carrier::Ontology::Migration::Modules::Substrate: Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates) module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by Substrate
//!   (Hosted/Reactor/Store/Tabular/Fact and other Substrates); each row records
//!   the file path, its inline module names and the shared namespace
//!   classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Substrate/Composite/Source/Carrier.rs";

const P1: &str =
	"Substrate/Composite/Source/Foundation/Coordinate/Coordinate.rs";

const P2: &str = "Substrate/Composite/Source/Foundation/Coordinate.rs";

const P3: &str = "Substrate/Composite/Source/Foundation/Delta/Delta.rs";

const P4: &str = "Substrate/Composite/Source/Foundation/Delta.rs";

const P5: &str = "Substrate/Composite/Source/Foundation/Native/Contract.rs";

const P6: &str =
	"Substrate/Composite/Source/Foundation/Native/Double/Empty_Environment.rs";

const P7: &str =
	"Substrate/Composite/Source/Foundation/Native/Double/Fixed_Clock.rs";

const P8: &str = "Substrate/Composite/Source/Foundation/Native/Double.rs";

const P9: &str = "Substrate/Composite/Source/Foundation/Native.rs";

const P10: &str = "Substrate/Composite/Source/Foundation/Seal.rs";

const P11: &str = "Substrate/Composite/Source/Foundation.rs";

const P12: &str = "Substrate/Composite/Source/Library.rs";

const P13: &str = "Substrate/Composite/Source/Material/Assembly.rs";

const P14: &str = "Substrate/Composite/Source/Material/Material.rs";

const P15: &str = "Substrate/Composite/Source/Material/Provider/Empty.rs";

const P16: &str = "Substrate/Composite/Source/Material/Provider/Provider.rs";

const P17: &str =
	"Substrate/Composite/Source/Material/Provider/Qualification.rs";

const P18: &str = "Substrate/Composite/Source/Material/Provider.rs";

const P19: &str = "Substrate/Composite/Source/Material.rs";

const P20: &str = "Substrate/Composite/Source/Structure/Atlas/Atlas.rs";

const P21: &str = "Substrate/Composite/Source/Structure/Atlas/Node.rs";

const P22: &str = "Substrate/Composite/Source/Structure/Atlas.rs";

const P23: &str = "Substrate/Composite/Source/Structure/Level/Level.rs";

const P24: &str = "Substrate/Composite/Source/Structure/Level.rs";

const P25: &str = "Substrate/Composite/Source/Structure/Proposal/Proposal.rs";

const P26: &str = "Substrate/Composite/Source/Structure/Proposal.rs";

const P27: &str = "Substrate/Composite/Source/Structure.rs";

const P28: &str = "Substrate/Composite/Source/Vocabulary/Catalogue/Division.rs";

const P29: &str = "Substrate/Composite/Source/Vocabulary/Catalogue/Lookup.rs";

const P30: &str = "Substrate/Composite/Source/Vocabulary/Catalogue.rs";

const P31: &str = "Substrate/Composite/Source/Vocabulary/Dialect/Dialect.rs";

const P32: &str = "Substrate/Composite/Source/Vocabulary/Dialect.rs";

const P33: &str = "Substrate/Composite/Source/Vocabulary/Export/Export.rs";

const P34: &str = "Substrate/Composite/Source/Vocabulary/Export.rs";

const P35: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/All.rs";

const P36: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/Any.rs";

const P37: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Compose/Not.rs";

const P38: &str = "Substrate/Composite/Source/Vocabulary/Predicate/Compose.rs";

const P39: &str = "Substrate/Composite/Source/Vocabulary/Predicate/Contract.rs";

const P40: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Contains.rs";

const P41: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Equals.rs";

const P42: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Prefix.rs";

const P43: &str =
	"Substrate/Composite/Source/Vocabulary/Predicate/Match/Suffix.rs";

const P44: &str = "Substrate/Composite/Source/Vocabulary/Predicate/Match.rs";

const P45: &str = "Substrate/Composite/Source/Vocabulary/Predicate.rs";

const P46: &str = "Substrate/Composite/Source/Vocabulary/Version/Version.rs";

const P47: &str = "Substrate/Composite/Source/Vocabulary/Version.rs";

const P48: &str = "Substrate/Composite/Source/Vocabulary.rs";

const P49: &str = "Substrate/Composite/Test/Atlas/Support.rs";

const P50: &str = "Substrate/Composite/Test/Atlas.rs";

const P51: &str = "Substrate/Composite/Test/Catalogue/Catalogue.rs";

const P52: &str = "Substrate/Composite/Test/Catalogue/Coordinate.rs";

const P53: &str = "Substrate/Composite/Test/Catalogue/Material.rs";

const P54: &str = "Substrate/Composite/Test/Catalogue/Vocabulary.rs";

const P55: &str = "Substrate/Composite/Test/Catalogue.rs";

const P56: &str = "Substrate/Composite/Test/Closure.rs";

const P57: &str = "Substrate/Composite/Test/Dialect/Support.rs";

const P58: &str = "Substrate/Composite/Test/Dialect.rs";

const P59: &str = "Substrate/Composite/Test/Export/Support.rs";

const P60: &str = "Substrate/Composite/Test/Export.rs";

const P61: &str = "Substrate/Composite/Test/Proposal/Support.rs";

const P62: &str = "Substrate/Composite/Test/Proposal.rs";

const P63: &str = "Substrate/Composite/Test/Provider.rs";

const P64: &str = "Substrate/Composite/Test/Round/Provider.rs";

const P65: &str = "Substrate/Composite/Test/Round/Round.rs";

const P66: &str = "Substrate/Composite/Test/Round.rs";

const P67: &str = "Substrate/Composite/Test/Version.rs";

const P68: &str = "Substrate/Compositional/Source/Build/Build.rs";

const P69: &str = "Substrate/Compositional/Source/Build.rs";

const P70: &str = "Substrate/Compositional/Source/Carrier.rs";

const P71: &str = "Substrate/Compositional/Source/Cfg/Capability.rs";

const P72: &str = "Substrate/Compositional/Source/Cfg/Cfg.rs";

const P73: &str = "Substrate/Compositional/Source/Cfg.rs";

const P74: &str = "Substrate/Compositional/Source/Environment/Emit.rs";

const P75: &str = "Substrate/Compositional/Source/Environment/Manifest.rs";

const P76: &str = "Substrate/Compositional/Source/Environment/Parse.rs";

const P77: &str =
	"Substrate/Compositional/Source/Environment/Prewarm/Prewarm_Rows.rs";

const P78: &str = "Substrate/Compositional/Source/Environment/Prewarm.rs";

const P79: &str = "Substrate/Compositional/Source/Environment/Resolve.rs";

const P80: &str = "Substrate/Compositional/Source/Environment/Root.rs";

const P81: &str = "Substrate/Compositional/Source/Environment.rs";

const P82: &str = "Substrate/Compositional/Source/Graph/Fold.rs";

const P83: &str = "Substrate/Compositional/Source/Graph/Macro/Assembly.rs";

const P84: &str = "Substrate/Compositional/Source/Graph/Macro/Contract.rs";

const P85: &str = "Substrate/Compositional/Source/Graph/Macro/Error.rs";

const P86: &str = "Substrate/Compositional/Source/Graph/Macro/Flow.rs";

const P87: &str = "Substrate/Compositional/Source/Graph/Macro.rs";

const P88: &str = "Substrate/Compositional/Source/Graph/Structure/Attribute.rs";

const P89: &str = "Substrate/Compositional/Source/Graph/Structure/Cell.rs";

const P90: &str =
	"Substrate/Compositional/Source/Graph/Structure/Connection.rs";

const P91: &str =
	"Substrate/Compositional/Source/Graph/Structure/Connective.rs";

const P92: &str =
	"Substrate/Compositional/Source/Graph/Structure/Fold_Error.rs";

const P93: &str = "Substrate/Compositional/Source/Graph/Structure/Port.rs";

const P94: &str = "Substrate/Compositional/Source/Graph/Structure.rs";

const P95: &str = "Substrate/Compositional/Source/Graph/Vocabulary/Edge.rs";

const P96: &str = "Substrate/Compositional/Source/Graph/Vocabulary/Node.rs";

const P97: &str =
	"Substrate/Compositional/Source/Graph/Vocabulary/Port_Direction.rs";

const P98: &str =
	"Substrate/Compositional/Source/Graph/Vocabulary/Port_Kind.rs";

const P99: &str = "Substrate/Compositional/Source/Graph/Vocabulary.rs";

const P100: &str = "Substrate/Compositional/Source/Graph.rs";

const P101: &str = "Substrate/Compositional/Source/Library.rs";

const P102: &str = "Substrate/Compositional/Source/Test.rs";

const P103: &str = "Substrate/Connective/Test/Activation.rs";

const P104: &str = "Substrate/Connective/Test/Build/Emit.rs";

const P105: &str = "Substrate/Connective/Test/Build/Parse.rs";

const P106: &str = "Substrate/Connective/Test/Build.rs";

const P107: &str = "Substrate/Connective/Test/Cfg/Capability.rs";

const P108: &str = "Substrate/Connective/Test/Cfg/Flags.rs";

const P109: &str = "Substrate/Connective/Test/Cfg/Parse.rs";

const P110: &str = "Substrate/Connective/Test/Cfg.rs";

const P111: &str = "Substrate/Connective/Test/Environment/Support.rs";

const P112: &str = "Substrate/Connective/Test/Environment.rs";

const P118: &str = "Substrate/Connective/Test/Regime.rs";

const P119: &str = "Substrate/Connective/Test/Round/Assembly.rs";

const P120: &str = "Substrate/Connective/Test/Round/Cell.rs";

const P121: &str = "Substrate/Connective/Test/Round/Graph.rs";

const P122: &str = "Substrate/Connective/Test/Round/Records.rs";

const P123: &str = "Substrate/Connective/Test/Round.rs";

const P124: &str = "Substrate/Console/Source/Carrier.rs";

const P125: &str = "Substrate/Console/Source/DevLog/Filter.rs";

const P126: &str = "Substrate/Console/Source/DevLog/Path.rs";

const P127: &str = "Substrate/Console/Source/DevLog/State/Cache.rs";

const P128: &str = "Substrate/Console/Source/DevLog/State.rs";

const P129: &str = "Substrate/Console/Source/DevLog/Write.rs";

const P130: &str = "Substrate/Console/Source/DevLog.rs";

const P131: &str = "Substrate/Console/Source/Library.rs";

const P132: &str = "Substrate/Console/Source/Telemetry/Control/Config.rs";

const P133: &str = "Substrate/Console/Source/Telemetry/Control/Metrics.rs";

const P134: &str = "Substrate/Console/Source/Telemetry/Control/Switch.rs";

const P135: &str = "Substrate/Console/Source/Telemetry/Control.rs";

const P136: &str = "Substrate/Console/Source/Telemetry/Emit/Events.rs";

const P137: &str = "Substrate/Console/Source/Telemetry/Emit/Metrics.rs";

const P138: &str = "Substrate/Console/Source/Telemetry/Emit/Traces.rs";

const P139: &str = "Substrate/Console/Source/Telemetry/Emit.rs";

const P140: &str = "Substrate/Console/Source/Telemetry/Runtime/Diagnostics.rs";

const P141: &str =
	"Substrate/Console/Source/Telemetry/Runtime/Identity/Clock.rs";

const P142: &str = "Substrate/Console/Source/Telemetry/Runtime/Identity.rs";

const P143: &str = "Substrate/Console/Source/Telemetry/Runtime/Session.rs";

const P144: &str = "Substrate/Console/Source/Telemetry/Runtime/Transport.rs";

const P145: &str = "Substrate/Console/Source/Telemetry/Runtime.rs";

const P146: &str = "Substrate/Console/Source/Telemetry/State/Control.rs";

const P147: &str = "Substrate/Console/Source/Telemetry/State/Counters.rs";

const P148: &str = "Substrate/Console/Source/Telemetry/State/Session.rs";

const P149: &str = "Substrate/Console/Source/Telemetry/State.rs";

const P150: &str = "Substrate/Console/Source/Telemetry.rs";

const P151: &str = "Substrate/Console/Source/Test/Support.rs";

const P152: &str = "Substrate/Console/Source/Test.rs";

const P153: &str = "Substrate/Constructive/Source/Carrier.rs";

const P154: &str = "Substrate/Constructive/Source/Emit/Cfg.rs";

const P155: &str = "Substrate/Constructive/Source/Emit/Settle.rs";

const P156: &str = "Substrate/Constructive/Source/Emit/Verify.rs";

const P157: &str = "Substrate/Constructive/Source/Emit.rs";

const P158: &str = "Substrate/Constructive/Source/Library.rs";

const P159: &str = "Substrate/Constructive/Source/Registry/Contract.rs";

const P160: &str =
	"Substrate/Constructive/Source/Registry/Fixpoint/Expanded.rs";

const P161: &str =
	"Substrate/Constructive/Source/Registry/Fixpoint/Fold/Fold_Registry.rs";

const P162: &str = "Substrate/Constructive/Source/Registry/Fixpoint/Fold.rs";

const P163: &str = "Substrate/Constructive/Source/Registry/Fixpoint/Settle.rs";

const P164: &str =
	"Substrate/Constructive/Source/Registry/Fixpoint/Settlement.rs";

const P165: &str = "Substrate/Constructive/Source/Registry/Fixpoint.rs";

const P166: &str = "Substrate/Constructive/Source/Registry/Macro.rs";

const P167: &str = "Substrate/Constructive/Source/Registry/Output.rs";

const P168: &str = "Substrate/Constructive/Source/Registry.rs";

const P169: &str = "Substrate/Constructive/Source/Requirement/Binary.rs";

const P170: &str =
	"Substrate/Constructive/Source/Requirement/Declaration/Table.rs";

const P171: &str =
	"Substrate/Constructive/Source/Requirement/Declaration/Validate.rs";

const P172: &str = "Substrate/Constructive/Source/Requirement/Declaration.rs";

const P175: &str =
	"Substrate/Constructive/Source/Requirement/Requirements_Test/Models.rs";

const P176: &str =
	"Substrate/Constructive/Source/Requirement/Requirements_Test/Repository.rs";

const P177: &str =
	"Substrate/Constructive/Source/Requirement/Requirements_Test/Store.rs";

const P178: &str =
	"Substrate/Constructive/Source/Requirement/Requirements_Test/Support.rs";

const P179: &str =
	"Substrate/Constructive/Source/Requirement/Requirements_Test.rs";

const P180: &str = "Substrate/Constructive/Source/Requirement.rs";

const P181: &str = "Substrate/Constructive/Test/Binary/Support/Fixture.rs";

const P182: &str = "Substrate/Constructive/Test/Binary/Support.rs";

const P183: &str = "Substrate/Constructive/Test/Binary.rs";

const P184: &str = "Substrate/Constructive/Test/CfgGate/Support/Source.rs";

const P185: &str = "Substrate/Constructive/Test/CfgGate/Support/Walk.rs";

const P186: &str = "Substrate/Constructive/Test/CfgGate/Support.rs";

const P187: &str = "Substrate/Constructive/Test/CfgGate.rs";

const P188: &str = "Substrate/Constructive/Test/Registry/Support.rs";

const P189: &str = "Substrate/Constructive/Test/Registry.rs";

const P190: &str = "Substrate/Constructive/Test/Static/Support.rs";

const P191: &str = "Substrate/Constructive/Test/Static.rs";

const P192: &str = "Substrate/Eliminate/Source/Carrier.rs";

const P193: &str = "Substrate/Eliminate/Source/Contract/Language.rs";

const P194: &str = "Substrate/Eliminate/Source/Contract/Options.rs";

const P195: &str = "Substrate/Eliminate/Source/Contract.rs";

const P196: &str = "Substrate/Eliminate/Source/Fallback.rs";

const P197: &str = "Substrate/Eliminate/Source/Library.rs";

const P198: &str = "Substrate/Eliminate/Source/Stage/Emit/Batch.rs";

const P199: &str = "Substrate/Eliminate/Source/Stage/Emit/Cache.rs";

const P200: &str = "Substrate/Eliminate/Source/Stage/Emit/Form.rs";

const P201: &str = "Substrate/Eliminate/Source/Stage/Emit.rs";

const P202: &str = "Substrate/Eliminate/Source/Stage/Source.rs";

const P203: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/Counter.rs";

const P204: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Analysis/Scan.rs";

const P205: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Analysis.rs";

const P206: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Binding.rs";

const P207: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Edit.rs";

const P208: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Entry.rs";

const P209: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Function.rs";

const P210: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Support.rs";

const P211: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Bindings.rs";

const P212: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Exports.rs";

const P213: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/FreeNames.rs";

const P214: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Functions/Call.rs";

const P215: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Tests/Functions/Expressions.rs";

const P216: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Functions/Kept.rs";

const P217: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Functions.rs";

const P218: &str =
	"Substrate/Eliminate/Source/Stage/TypeScript/Tests/Support.rs";

const P219: &str = "Substrate/Eliminate/Source/Stage/TypeScript/Tests.rs";

const P220: &str = "Substrate/Eliminate/Source/Stage/TypeScript.rs";

const P221: &str = "Substrate/Eliminate/Source/Stage.rs";

const P222: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Count/ExprCounter.rs";

const P223: &str = "Substrate/Eliminate/Source/Transform/Analyze/Count.rs";

const P224: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live/Before/BeforeIdentifiers.rs";

const P225: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Live/Before.rs";

const P226: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live/Collect/FreeIdentifierCollector.rs";

const P227: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Live/Collect.rs";

const P228: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Live/Move/MoveDetector.rs";

const P229: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live/Move.rs";

const P230: &str = "Substrate/Eliminate/Source/Transform/Analyze/Live.rs";

const P231: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/FreeNames.rs";

const P232: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/MentionCheck.rs";

const P233: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Check/QuietCheck.rs";

const P234: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Check.rs";

const P235: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/EffectDetector.rs";

const P236: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/NodeCounter.rs";

const P237: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure/UnsafeDetector.rs";

const P238: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Measure.rs";

const P239: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Support.rs";

const P240: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Tests/Count.rs";

const P241: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Tests/Liveness.rs";

const P242: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Tests/Safety.rs";

const P243: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Safe/Tests/Support.rs";

const P244: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe/Tests.rs";

const P245: &str = "Substrate/Eliminate/Source/Transform/Analyze/Safe.rs";

const P246: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Await/AwaitCheck.rs";

const P247: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Await/AwaitFinder.rs";

const P248: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Await.rs";

const P249: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Effect/Before.rs";

const P250: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Effect/Effects.rs";

const P251: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Effect.rs";

const P252: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Splice/Support/Value.rs";

const P253: &str =
	"Substrate/Eliminate/Source/Transform/Analyze/Splice/Support.rs";

const P254: &str = "Substrate/Eliminate/Source/Transform/Analyze/Splice.rs";

const P255: &str = "Substrate/Eliminate/Source/Transform/Analyze.rs";

const P256: &str = "Substrate/Eliminate/Source/Transform/Apply/Preserve.rs";

const P257: &str =
	"Substrate/Eliminate/Source/Transform/Apply/PreservePass/Locator.rs";

const P258: &str =
	"Substrate/Eliminate/Source/Transform/Apply/PreservePass/Struct.rs";

const P259: &str = "Substrate/Eliminate/Source/Transform/Apply/PreservePass.rs";

const P260: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Replacer.rs";

const P261: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Struct.rs";

const P262: &str =
	"Substrate/Eliminate/Source/Transform/Apply/Rewrite/Substitutor.rs";

const P263: &str = "Substrate/Eliminate/Source/Transform/Apply/Rewrite.rs";

const P264: &str = "Substrate/Eliminate/Source/Transform/Apply.rs";

const P265: &str = "Substrate/Eliminate/Source/Transform/Decide/Collect.rs";

const P266: &str = "Substrate/Eliminate/Source/Transform/Decide/Eligible.rs";

const P267: &str = "Substrate/Eliminate/Source/Transform/Decide.rs";

const P268: &str = "Substrate/Eliminate/Source/Transform/Locate/Edit.rs";

const P269: &str =
	"Substrate/Eliminate/Source/Transform/Locate/Find/Struct_Finder.rs";

const P270: &str = "Substrate/Eliminate/Source/Transform/Locate/Find.rs";

const P271: &str = "Substrate/Eliminate/Source/Transform/Locate/Span.rs";

const P272: &str = "Substrate/Eliminate/Source/Transform/Locate.rs";

const P273: &str = "Substrate/Eliminate/Source/Transform/Test/Inlined/Basic.rs";

const P274: &str = "Substrate/Eliminate/Source/Transform/Test/Inlined/Clone.rs";

const P275: &str =
	"Substrate/Eliminate/Source/Transform/Test/Inlined/Container.rs";

const P276: &str = "Substrate/Eliminate/Source/Transform/Test/Inlined/Field.rs";

const P277: &str = "Substrate/Eliminate/Source/Transform/Test/Inlined/Loop.rs";

const P278: &str = "Substrate/Eliminate/Source/Transform/Test/Inlined.rs";

const P279: &str = "Substrate/Eliminate/Source/Transform/Test/Kept.rs";

const P280: &str = "Substrate/Eliminate/Source/Transform/Test/Special.rs";

const P281: &str = "Substrate/Eliminate/Source/Transform/Test/Support.rs";

const P282: &str = "Substrate/Eliminate/Source/Transform/Test.rs";

const P283: &str = "Substrate/Eliminate/Source/Transform.rs";

const P284: &str = "Substrate/Eliminate/Test/Integration/BinaryParens.rs";

const P285: &str = "Substrate/Eliminate/Test/Integration/Chaining/Chain.rs";

const P286: &str =
	"Substrate/Eliminate/Test/Integration/Chaining/ClosureCaptureKept.rs";

const P287: &str =
	"Substrate/Eliminate/Test/Integration/Chaining/MtimeChain.rs";

const P288: &str = "Substrate/Eliminate/Test/Integration/Chaining.rs";

const P289: &str =
	"Substrate/Eliminate/Test/Integration/Control/MatchScrutinee.rs";

const P290: &str =
	"Substrate/Eliminate/Test/Integration/Control/TypeAnnotation.rs";

const P291: &str = "Substrate/Eliminate/Test/Integration/Control.rs";

const P292: &str = "Substrate/Eliminate/Test/Integration/Kept/MultiUseKept.rs";

const P293: &str = "Substrate/Eliminate/Test/Integration/Kept.rs";

const P294: &str =
	"Substrate/Eliminate/Test/Integration/Literal/BorrowInline.rs";

const P295: &str = "Substrate/Eliminate/Test/Integration/Literal/CastExpr.rs";

const P296: &str =
	"Substrate/Eliminate/Test/Integration/Literal/StructLiteral.rs";

const P297: &str = "Substrate/Eliminate/Test/Integration/Literal.rs";

const P298: &str =
	"Substrate/Eliminate/Test/Integration/Support/CompileSupport/ScratchDir.rs";

const P299: &str =
	"Substrate/Eliminate/Test/Integration/Support/CompileSupport.rs";

const P300: &str =
	"Substrate/Eliminate/Test/Integration/Support/TransformSupport.rs";

const P301: &str = "Substrate/Eliminate/Test/Integration/Support.rs";

const P302: &str = "Substrate/Eliminate/Test/Integration.rs";

const P303: &str = "Substrate/Eliminate/Test/Syntactic/Inlined/Basic.rs";

const P304: &str = "Substrate/Eliminate/Test/Syntactic/Inlined/Expressions.rs";

const P305: &str = "Substrate/Eliminate/Test/Syntactic/Inlined.rs";

const P306: &str = "Substrate/Eliminate/Test/Syntactic/Kept.rs";

const P307: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Await.rs";

const P308: &str =
	"Substrate/Eliminate/Test/Syntactic/Mountain/Binding/Argument.rs";

const P309: &str =
	"Substrate/Eliminate/Test/Syntactic/Mountain/Binding/Scope.rs";

const P310: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Binding.rs";

const P311: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Cast.rs";

const P312: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Field.rs";

const P313: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Macro.rs";

const P314: &str = "Substrate/Eliminate/Test/Syntactic/Mountain/Operand.rs";

const P315: &str = "Substrate/Eliminate/Test/Syntactic/Mountain.rs";

const P316: &str = "Substrate/Eliminate/Test/Syntactic/Special.rs";

const P317: &str = "Substrate/Eliminate/Test/Syntactic/Support.rs";

const P318: &str = "Substrate/Eliminate/Test/Syntactic.rs";

const P319: &str = "Substrate/Evidential/Source/Field.rs";

const P320: &str = "Substrate/Evidential/Source/Library.rs";

const P321: &str = "Substrate/Evidential/Source/Message.rs";

const P322: &str = "Substrate/Evidential/Source/Record/Row.rs";

const P323: &str = "Substrate/Evidential/Source/Record/Word.rs";

const P324: &str = "Substrate/Evidential/Source/Record.rs";

const P325: &str = "Substrate/Evidential/Test/Round.rs";

const P326: &str = "Substrate/Fact/Source/Library.rs";

const P327: &str = "Substrate/Factory/Lexeme/Source/Compile.rs";

const P328: &str = "Substrate/Factory/Lexeme/Source/Library.rs";

const P329: &str = "Substrate/Factory/Lexeme/Source/Local/Request.rs";

const P330: &str = "Substrate/Factory/Lexeme/Source/Local.rs";

const P331: &str = "Substrate/Factory/Lexeme/Source/Test/Local.rs";

const P332: &str = "Substrate/Factory/Lexeme/Source/Test/Pipe.rs";

const P333: &str = "Substrate/Factory/Lexeme/Source/Test/Refusal.rs";

const P334: &str = "Substrate/Factory/Lexeme/Source/Test/Robustness.rs";

const P335: &str = "Substrate/Factory/Lexeme/Source/Test/Shape.rs";

const P336: &str = "Substrate/Factory/Lexeme/Source/Test/Support/Rng.rs";

const P337: &str = "Substrate/Factory/Lexeme/Source/Test/Support.rs";

const P338: &str = "Substrate/Factory/Lexeme/Source/Test/Table.rs";

const P339: &str = "Substrate/Factory/Lexeme/Source/Test.rs";

const P340: &str = "Substrate/Factory/Source/Build.rs";

const P341: &str = "Substrate/Factory/Source/Carrier.rs";

const P342: &str = "Substrate/Factory/Source/Declaration.rs";

const P343: &str = "Substrate/Factory/Source/Expand/Bind.rs";

const P344: &str = "Substrate/Factory/Source/Expand.rs";

const P345: &str = "Substrate/Factory/Source/Global.rs";

const P346: &str = "Substrate/Factory/Source/Library.rs";

const P347: &str = "Substrate/Factory/Source/Local.rs";

const P348: &str = "Substrate/Factory/Source/Provider/Empty.rs";

const P349: &str = "Substrate/Factory/Source/Provider.rs";

const P350: &str = "Substrate/Factory/Source/Report/Manifest.rs";

const P351: &str = "Substrate/Factory/Source/Report/Record.rs";

const P352: &str = "Substrate/Factory/Source/Report.rs";

const P353: &str = "Substrate/Factory/Source/Tree.rs";

const P354: &str = "Substrate/Factory/Test/Expand/Entry.rs";

const P355: &str = "Substrate/Factory/Test/Expand/Global.rs";

const P356: &str = "Substrate/Factory/Test/Expand/Provider.rs";

const P357: &str = "Substrate/Factory/Test/Expand/Report.rs";

const P358: &str = "Substrate/Factory/Test/Expand/Tree.rs";

const P359: &str = "Substrate/Factory/Test/Expand.rs";

const P360: &str = "Substrate/Factory/Test/Library/Build.rs";

const P361: &str = "Substrate/Factory/Test/Library/Declaration.rs";

const P362: &str = "Substrate/Factory/Test/Library/Local.rs";

const P363: &str = "Substrate/Factory/Test/Library/Pipe.rs";

const P364: &str = "Substrate/Factory/Test/Library/Provider.rs";

const P365: &str = "Substrate/Factory/Test/Library/Reference.rs";

const P366: &str = "Substrate/Factory/Test/Library/Refusal.rs";

const P367: &str = "Substrate/Factory/Test/Library/Report.rs";

const P368: &str = "Substrate/Factory/Test/Library/Shape.rs";

const P369: &str = "Substrate/Factory/Test/Library.rs";

const P370: &str = "Substrate/Factory/Test/Support/Defaults.rs";

const P371: &str = "Substrate/Factory/Test/Support/Flags.rs";

const P372: &str = "Substrate/Factory/Test/Support.rs";

const P373: &str = "Substrate/Hosted/Source/Authorization.rs";

const P374: &str = "Substrate/Hosted/Source/Backoff.rs";

const P375: &str = "Substrate/Hosted/Source/Boundary.rs";

const P376: &str = "Substrate/Hosted/Source/Cache/Bounded.rs";

const P377: &str = "Substrate/Hosted/Source/Cache/Metadata.rs";

const P378: &str = "Substrate/Hosted/Source/Cache/Object.rs";

const P379: &str = "Substrate/Hosted/Source/Cache.rs";

const P380: &str = "Substrate/Hosted/Source/Certificate.rs";

const P381: &str = "Substrate/Hosted/Source/Code.rs";

const P382: &str = "Substrate/Hosted/Source/Coverage/Error.rs";

const P383: &str = "Substrate/Hosted/Source/Coverage.rs";

const P384: &str = "Substrate/Hosted/Source/Debounce.rs";

const P385: &str = "Substrate/Hosted/Source/Derivation/Drift.rs";

const P386: &str = "Substrate/Hosted/Source/Derivation.rs";

const P387: &str = "Substrate/Hosted/Source/Diagnostic/Log.rs";

const P388: &str = "Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs";

const P389: &str = "Substrate/Hosted/Source/Diagnostic.rs";

const P390: &str = "Substrate/Hosted/Source/Dictionary/Error.rs";

const P391: &str = "Substrate/Hosted/Source/Dictionary.rs";

const P392: &str = "Substrate/Hosted/Source/Digest/Fnv64.rs";

const P393: &str = "Substrate/Hosted/Source/Digest.rs";

const P394: &str = "Substrate/Hosted/Source/Environment/Toolchain.rs";

const P395: &str = "Substrate/Hosted/Source/Environment.rs";

const P396: &str = "Substrate/Hosted/Source/ErrorTaxonomy.rs";

const P397: &str = "Substrate/Hosted/Source/Escape/HTML.rs";

const P398: &str = "Substrate/Hosted/Source/Escape.rs";

const P399: &str = "Substrate/Hosted/Source/Execution/BestEffort.rs";

const P400: &str = "Substrate/Hosted/Source/Execution/Recovery.rs";

const P401: &str = "Substrate/Hosted/Source/Execution/Topology.rs";

const P402: &str = "Substrate/Hosted/Source/Execution/Worker.rs";

const P403: &str = "Substrate/Hosted/Source/Execution.rs";

const P404: &str = "Substrate/Hosted/Source/ExtensionCompatibility.rs";

const P405: &str = "Substrate/Hosted/Source/ExtensionManifest.rs";

const P406: &str = "Substrate/Hosted/Source/ExtHostRPC.rs";

const P407: &str = "Substrate/Hosted/Source/FactScan/Configuration.rs";

const P408: &str = "Substrate/Hosted/Source/FactScan/Digest.rs";

const P409: &str = "Substrate/Hosted/Source/FactScan/Lock.rs";

const P410: &str = "Substrate/Hosted/Source/FactScan/Metrics.rs";

const P411: &str = "Substrate/Hosted/Source/FactScan.rs";

const P412: &str = "Substrate/Hosted/Source/FactSnapshot.rs";

const P413: &str = "Substrate/Hosted/Source/File/Canonical.rs";

const P414: &str = "Substrate/Hosted/Source/File/Port.rs";

const P415: &str = "Substrate/Hosted/Source/File/Reads.rs";

const P416: &str = "Substrate/Hosted/Source/File/Writes.rs";

const P417: &str = "Substrate/Hosted/Source/File.rs";

const P418: &str = "Substrate/Hosted/Source/Glob.rs";

const P419: &str = "Substrate/Hosted/Source/Hex/Decode.rs";

const P420: &str = "Substrate/Hosted/Source/Hex.rs";

const P421: &str = "Substrate/Hosted/Source/HTML/Elements.rs";

const P422: &str = "Substrate/Hosted/Source/HTML/Escaping.rs";

const P423: &str = "Substrate/Hosted/Source/HTML.rs";

const P424: &str = "Substrate/Hosted/Source/JSON/Field.rs";

const P425: &str = "Substrate/Hosted/Source/JSON.rs";

const P426: &str = "Substrate/Hosted/Source/Library.rs";

const P427: &str = "Substrate/Hosted/Source/Line.rs";

const P428: &str = "Substrate/Hosted/Source/Map/Error.rs";

const P429: &str = "Substrate/Hosted/Source/Map.rs";

const P430: &str = "Substrate/Hosted/Source/Markdown/Block.rs";

const P431: &str = "Substrate/Hosted/Source/Markdown/Inline.rs";

const P432: &str = "Substrate/Hosted/Source/Markdown/Table/Format/Markup.rs";

const P433: &str = "Substrate/Hosted/Source/Markdown/Table/Format/Parse.rs";

const P434: &str = "Substrate/Hosted/Source/Markdown/Table/Format/Pipe.rs";

const P435: &str = "Substrate/Hosted/Source/Markdown/Table/Format/Text.rs";

const P436: &str = "Substrate/Hosted/Source/Markdown/Table/Format.rs";

const P437: &str = "Substrate/Hosted/Source/Markdown/Table/Table.rs";

const P438: &str = "Substrate/Hosted/Source/Markdown/Table.rs";

const P439: &str = "Substrate/Hosted/Source/Markdown.rs";

const P440: &str = "Substrate/Hosted/Source/MIME/FromExtension.rs";

const P441: &str = "Substrate/Hosted/Source/MIME.rs";

const P442: &str = "Substrate/Hosted/Source/Object.rs";

const P443: &str = "Substrate/Hosted/Source/Persistence.rs";

const P444: &str = "Substrate/Hosted/Source/Platform/Memory.rs";

const P445: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Log_Record.rs";

const P446: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Readiness_Probe.rs";

const P447: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Supervisor_State.rs";

const P448: &str = "Substrate/Hosted/Source/Platform/Process/Supervisor.rs";

const P449: &str = "Substrate/Hosted/Source/Platform/Process/Usage.rs";

const P450: &str = "Substrate/Hosted/Source/Platform/Process.rs";

const P451: &str = "Substrate/Hosted/Source/Platform.rs";

const P452: &str = "Substrate/Hosted/Source/Poison.rs";

const P453: &str = "Substrate/Hosted/Source/Predicate.rs";

const P454: &str = "Substrate/Hosted/Source/Process.rs";

const P455: &str = "Substrate/Hosted/Source/Provenance/Emit.rs";

const P456: &str = "Substrate/Hosted/Source/Provenance/Hash.rs";

const P457: &str = "Substrate/Hosted/Source/Provenance/Line.rs";

const P458: &str = "Substrate/Hosted/Source/Provenance/Markdown.rs";

const P459: &str = "Substrate/Hosted/Source/Provenance.rs";

const P460: &str = "Substrate/Hosted/Source/Regex/Compile.rs";

const P461: &str = "Substrate/Hosted/Source/Regex.rs";

const P462: &str = "Substrate/Hosted/Source/Registration.rs";

const P463: &str = "Substrate/Hosted/Source/Remap/Parallel.rs";

const P464: &str = "Substrate/Hosted/Source/Remap.rs";

const P465: &str = "Substrate/Hosted/Source/Scan.rs";

const P466: &str = "Substrate/Hosted/Source/SessionScope.rs";

const P467: &str = "Substrate/Hosted/Source/SourceFamily/Family.rs";

const P468: &str = "Substrate/Hosted/Source/SourceFamily.rs";

const P469: &str = "Substrate/Hosted/Source/Stage/Budget.rs";

const P470: &str = "Substrate/Hosted/Source/Stage/Cache.rs";

const P471: &str = "Substrate/Hosted/Source/Stage.rs";

const P472: &str = "Substrate/Hosted/Source/Stdio.rs";

const P473: &str = "Substrate/Hosted/Source/Template.rs";

const P474: &str = "Substrate/Hosted/Source/Text/Builder.rs";

const P475: &str = "Substrate/Hosted/Source/Text.rs";

const P476: &str = "Substrate/Hosted/Source/Time.rs";

const P477: &str = "Substrate/Hosted/Source/URL/PercentEncode.rs";

const P478: &str = "Substrate/Hosted/Source/URL.rs";

const P479: &str = "Substrate/Hosted/Source/Walk.rs";

const P480: &str = "Substrate/Hosted/Source/Watch.rs";

const P481: &str = "Substrate/Hosted/Test/Behavior/Code.rs";

const P482: &str = "Substrate/Hosted/Test/Behavior/ExtHostRPC.rs";

const P483: &str = "Substrate/Hosted/Test/Behavior/File.rs";

const P484: &str = "Substrate/Hosted/Test/Behavior/Markdown.rs";

const P485: &str = "Substrate/Hosted/Test/Behavior/Platform.rs";

const P486: &str = "Substrate/Hosted/Test/Behavior/Stdio.rs";

const P487: &str = "Substrate/Hosted/Test/Behavior/Text.rs";

const P488: &str = "Substrate/Hosted/Test/Behavior/Time.rs";

const P489: &str = "Substrate/Hosted/Test/Behavior/URL.rs";

const P490: &str = "Substrate/Hosted/Test/Behavior/Workspace.rs";

const P491: &str = "Substrate/Hosted/Test/Behavior.rs";

const P492: &str = "Substrate/Hosted/Test/Coverage.rs";

const P493: &str = "Substrate/Hosted/Test/ErrorTaxonomy.rs";

const P494: &str = "Substrate/Hosted/Test/JSON.rs";

const P495: &str = "Substrate/Hosted/Test/Markdown/Block.rs";

const P496: &str = "Substrate/Hosted/Test/Markdown/Table.rs";

const P497: &str = "Substrate/Hosted/Test/Markdown.rs";

const P498: &str = "Substrate/Hosted/Test/Policy.rs";

const P499: &str = "Substrate/Hosted/Test/Scan.rs";

const P500: &str = "Substrate/Hosted/Test/Support.rs";

const P501: &str = "Substrate/Hosted/Test/Walk.rs";

const P502: &str = "Substrate/Identity/Source/BuildInfo/Render.rs";

const P503: &str = "Substrate/Identity/Source/BuildInfo.rs";

const P504: &str = "Substrate/Identity/Source/Canonical.rs";

const P505: &str = "Substrate/Identity/Source/Configuration/Read.rs";

const P506: &str = "Substrate/Identity/Source/Configuration.rs";

const P507: &str = "Substrate/Identity/Source/Coverage.rs";

const P508: &str = "Substrate/Identity/Source/Digest.rs";

const P509: &str = "Substrate/Identity/Source/Domain/Name/Type.rs";

const P510: &str = "Substrate/Identity/Source/Domain/Name.rs";

const P511: &str = "Substrate/Identity/Source/Domain.rs";

const P512: &str = "Substrate/Identity/Source/Emit.rs";

const P513: &str = "Substrate/Identity/Source/Error.rs";

const P514: &str = "Substrate/Identity/Source/Fingerprint.rs";

const P515: &str = "Substrate/Identity/Source/Inventory.rs";

const P516: &str = "Substrate/Identity/Source/Library.rs";

const P517: &str = "Substrate/Identity/Source/Profile/Encoding.rs";

const P518: &str = "Substrate/Identity/Source/Profile.rs";

const P519: &str = "Substrate/Identity/Source/Render.rs";

const P520: &str = "Substrate/Identity/Source/Schema.rs";

const P521: &str = "Substrate/Identity/Source/Seal.rs";

const P522: &str = "Substrate/Identity/Source/Snapshot/Tree.rs";

const P523: &str = "Substrate/Identity/Source/Snapshot.rs";

const P524: &str = "Substrate/Kernel/Source/Carried.rs";

const P525: &str = "Substrate/Kernel/Source/Fix.rs";

const P526: &str = "Substrate/Kernel/Source/For.rs";

const P527: &str = "Substrate/Kernel/Source/Group.rs";

const P530: &str = "Substrate/Kernel/Source/Identity.rs";

const P531: &str = "Substrate/Kernel/Source/Lens.rs";

const P532: &str = "Substrate/Kernel/Source/Library.rs";

const P533: &str = "Substrate/Kernel/Source/Optional.rs";

const P534: &str = "Substrate/Kernel/Source/Position.rs";

const P535: &str = "Substrate/Kernel/Source/Refusal/Kind.rs";

const P536: &str = "Substrate/Kernel/Source/Refusal.rs";

const P537: &str = "Substrate/Kernel/Source/Shape.rs";

const P538: &str = "Substrate/Kernel/Test/Algebra.rs";

const P539: &str = "Substrate/Kernel/Test/Carried.rs";

const P540: &str = "Substrate/Kernel/Test/Fix.rs";

const P541: &str = "Substrate/Kernel/Test/For.rs";

const P542: &str = "Substrate/Kernel/Test/Group.rs";

const P543: &str = "Substrate/Kernel/Test/Identity.rs";

const P544: &str = "Substrate/Kernel/Test/Lens.rs";

const P545: &str = "Substrate/Kernel/Test/Optional.rs";

const P546: &str = "Substrate/Kernel/Test/Position.rs";

const P547: &str = "Substrate/Kernel/Test/Recursor.rs";

const P548: &str = "Substrate/Kernel/Test/Refusal.rs";

const P549: &str = "Substrate/Kernel/Test/Shape.rs";

const P550: &str = "Substrate/Kernel/Test/Support/Algebra/Arity.rs";

const P551: &str = "Substrate/Kernel/Test/Support/Algebra/Count.rs";

const P552: &str = "Substrate/Kernel/Test/Support/Algebra.rs";

const P553: &str = "Substrate/Kernel/Test/Support/Lens.rs";

const P554: &str = "Substrate/Kernel/Test/Support/Recursor/Double.rs";

const P555: &str = "Substrate/Kernel/Test/Support/Recursor/Refuse.rs";

const P556: &str = "Substrate/Kernel/Test/Support/Recursor.rs";

const P557: &str = "Substrate/Kernel/Test/Support.rs";

const P558: &str = "Substrate/Lexical/Source/Carrier.rs";

const P559: &str = "Substrate/Lexical/Source/Declare/Block.rs";

const P560: &str = "Substrate/Lexical/Source/Declare/Cursor.rs";

const P561: &str = "Substrate/Lexical/Source/Declare/Folder.rs";

const P562: &str = "Substrate/Lexical/Source/Declare/Index.rs";

const P563: &str = "Substrate/Lexical/Source/Declare.rs";

const P564: &str = "Substrate/Lexical/Source/Lexeme/Piece/Convert.rs";

const P565: &str = "Substrate/Lexical/Source/Lexeme/Piece/Text.rs";

const P566: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token/Delimiter.rs";

const P567: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token/Leaf.rs";

const P568: &str = "Substrate/Lexical/Source/Lexeme/Piece/Token.rs";

const P569: &str = "Substrate/Lexical/Source/Lexeme/Piece/Tree.rs";

const P570: &str = "Substrate/Lexical/Source/Lexeme/Piece.rs";

const P571: &str = "Substrate/Lexical/Source/Lexeme/Render.rs";

const P572: &str = "Substrate/Lexical/Source/Lexeme/Token.rs";

const P573: &str = "Substrate/Lexical/Source/Lexeme.rs";

const P574: &str = "Substrate/Lexical/Source/Library.rs";

const P575: &str = "Substrate/Lexical/Source/Pipeline/Compile.rs";

const P576: &str = "Substrate/Lexical/Source/Pipeline/Expand.rs";

const P577: &str = "Substrate/Lexical/Source/Pipeline/Table.rs";

const P578: &str = "Substrate/Lexical/Source/Pipeline.rs";

const P579: &str = "Substrate/Lexical/Source/Test/Support.rs";

const P580: &str = "Substrate/Lexical/Source/Test.rs";

const P581: &str = "Substrate/Lexical/Test/Block/Support.rs";

const P582: &str = "Substrate/Lexical/Test/Block.rs";

const P583: &str = "Substrate/Lexical/Test/Folder/Lookup.rs";

const P584: &str = "Substrate/Lexical/Test/Folder/Support.rs";

const P585: &str = "Substrate/Lexical/Test/Folder/Template.rs";

const P586: &str = "Substrate/Lexical/Test/Folder.rs";

const P587: &str = "Substrate/Lexical/Test/Piece/Support.rs";

const P588: &str = "Substrate/Lexical/Test/Piece.rs";

const P589: &str = "Substrate/Lexical/Test/Table/Support.rs";

const P590: &str = "Substrate/Lexical/Test/Table.rs";

const P591: &str = "Substrate/Lexical/Test/Token.rs";

const P592: &str = "Substrate/Operational/Source/Activation/Activation.rs";

const P593: &str = "Substrate/Operational/Source/Activation/Cue.rs";

const P594: &str = "Substrate/Operational/Source/Activation/Guard.rs";

const P595: &str = "Substrate/Operational/Source/Activation/Invocation.rs";

const P596: &str = "Substrate/Operational/Source/Activation/Lifecycle.rs";

const P597: &str = "Substrate/Operational/Source/Activation/Machine.rs";

const P598: &str = "Substrate/Operational/Source/Activation/Outcome.rs";

const P599: &str = "Substrate/Operational/Source/Activation/Reason.rs";

const P600: &str = "Substrate/Operational/Source/Activation/Receipt.rs";

const P601: &str = "Substrate/Operational/Source/Activation/Receipts.rs";

const P602: &str = "Substrate/Operational/Source/Activation/State.rs";

const P603: &str = "Substrate/Operational/Source/Activation.rs";

const P604: &str = "Substrate/Operational/Source/Carrier.rs";

const P605: &str = "Substrate/Operational/Source/Context/Restore.rs";

const P606: &str = "Substrate/Operational/Source/Context/Support.rs";

const P607: &str = "Substrate/Operational/Source/Context/Type.rs";

const P608: &str = "Substrate/Operational/Source/Context.rs";

const P609: &str = "Substrate/Operational/Source/Library.rs";

const P610: &str = "Substrate/Operational/Source/Migration.rs";

const P611: &str = "Substrate/Operational/Source/Reduce.rs";

const P612: &str = "Substrate/Operational/Source/Seal.rs";

const P613: &str = "Substrate/Operational/Test/Context.rs";

const P614: &str = "Substrate/Operational/Test/Reduce.rs";

const P615: &str = "Substrate/Projective/Source/Carrier.rs";

const P616: &str = "Substrate/Projective/Source/File.rs";

const P617: &str = "Substrate/Projective/Source/Library.rs";

const P620: &str = "Substrate/Projective/Source/Render/Text.rs";

const P621: &str = "Substrate/Projective/Source/Render.rs";

const P622: &str = "Substrate/Projective/Test/File/Scratch.rs";

const P623: &str = "Substrate/Projective/Test/File.rs";

const P624: &str = "Substrate/Projective/Test/Render/Support.rs";

const P625: &str = "Substrate/Projective/Test/Render.rs";

const P626: &str = "Substrate/Pulse/Source/Capture/Null.rs";

const P627: &str = "Substrate/Pulse/Source/Capture/Ring.rs";

const P628: &str = "Substrate/Pulse/Source/Capture.rs";

const P629: &str = "Substrate/Pulse/Source/Carrier.rs";

const P630: &str = "Substrate/Pulse/Source/Library.rs";

const P631: &str = "Substrate/Pulse/Source/Plane.rs";

const P632: &str = "Substrate/Pulse/Source/Record/Entry.rs";

const P633: &str = "Substrate/Pulse/Source/Record/Watch.rs";

const P634: &str = "Substrate/Pulse/Source/Record.rs";

const P635: &str = "Substrate/Pulse/Source/Span.rs";

const P636: &str = "Substrate/Pulse/Test/Round.rs";

const P637: &str = "Substrate/Rail/Source/Library.rs";

const P638: &str = "Substrate/Rail/Source/Tests.rs";

const P639: &str = "Substrate/Reactive/Source/Calendar/Civil.rs";

const P640: &str = "Substrate/Reactive/Source/Calendar/Convert.rs";

const P641: &str = "Substrate/Reactive/Source/Calendar.rs";

const P642: &str = "Substrate/Reactive/Source/Carrier.rs";

const P643: &str = "Substrate/Reactive/Source/Due.rs";

const P644: &str = "Substrate/Reactive/Source/Library.rs";

const P645: &str = "Substrate/Reactive/Source/Schedule.rs";

const P646: &str = "Substrate/Reactive/Test/Schedule.rs";

const P647: &str = "Substrate/Reactor/Source/Actor/Outbox.rs";

const P648: &str = "Substrate/Reactor/Source/Actor/ReactorHandle.rs";

const P649: &str = "Substrate/Reactor/Source/Actor.rs";

const P650: &str = "Substrate/Reactor/Source/BytePort.rs";

const P651: &str = "Substrate/Reactor/Source/ByteRing.rs";

const P652: &str = "Substrate/Reactor/Source/Capability/Capability.rs";

const P653: &str = "Substrate/Reactor/Source/Capability/CapabilitySet.rs";

const P654: &str = "Substrate/Reactor/Source/Capability/Coverage.rs";

const P655: &str = "Substrate/Reactor/Source/Capability/Plan.rs";

const P656: &str = "Substrate/Reactor/Source/Capability/Requirement.rs";

const P657: &str = "Substrate/Reactor/Source/Capability/Route.rs";

const P658: &str = "Substrate/Reactor/Source/Capability.rs";

const P659: &str = "Substrate/Reactor/Source/Codec/Shape.rs";

const P660: &str = "Substrate/Reactor/Source/Codec.rs";

const P661: &str = "Substrate/Reactor/Source/Conformance.rs";

const P662: &str = "Substrate/Reactor/Source/Coverage/GapRing.rs";

const P663: &str = "Substrate/Reactor/Source/Coverage.rs";

const P664: &str = "Substrate/Reactor/Source/Job/CancelToken.rs";

const P665: &str = "Substrate/Reactor/Source/Job.rs";

const P666: &str = "Substrate/Reactor/Source/Latest.rs";

const P667: &str = "Substrate/Reactor/Source/Library.rs";

const P668: &str = "Substrate/Reactor/Source/Operation/Lock.rs";

const P669: &str = "Substrate/Reactor/Source/Operation/OperationHandle.rs";

const P670: &str = "Substrate/Reactor/Source/Operation/Operations.rs";

const P671: &str = "Substrate/Reactor/Source/Operation.rs";

const P672: &str = "Substrate/Reactor/Source/Port.rs";

const P673: &str = "Substrate/Reactor/Source/RequestSlab.rs";

const P674: &str = "Substrate/Reactor/Source/Ring.rs";

const P675: &str = "Substrate/Reactor/Source/Routing/Ledger.rs";

const P676: &str = "Substrate/Reactor/Source/Routing.rs";

const P677: &str = "Substrate/Reactor/Source/Schema/Signature.rs";

const P678: &str = "Substrate/Reactor/Source/Schema.rs";

const P679: &str = "Substrate/Reactor/Source/Scratch.rs";

const P680: &str = "Substrate/Reactor/Source/Supervisor.rs";

const P681: &str = "Substrate/Reactor/Test/Round/API_Surface.rs";

const P682: &str = "Substrate/Reactor/Test/Round.rs";

const P683: &str = "Substrate/Spatial/Source/Carrier.rs";

const P684: &str = "Substrate/Spatial/Source/Cell/Address.rs";

const P685: &str = "Substrate/Spatial/Source/Cell/Embed.rs";

const P686: &str = "Substrate/Spatial/Source/Cell/Region.rs";

const P687: &str = "Substrate/Spatial/Source/Cell/Tree.rs";

const P688: &str = "Substrate/Spatial/Source/Cell.rs";

const P689: &str = "Substrate/Spatial/Source/Library.rs";

const P690: &str = "Substrate/Spatial/Source/Path.rs";

const P691: &str = "Substrate/Spatial/Source/Query/Filter.rs";

const P692: &str = "Substrate/Spatial/Source/Query/Row.rs";

const P693: &str = "Substrate/Spatial/Source/Query.rs";

const P694: &str = "Substrate/Spatial/Source/Reflow.rs";

const P695: &str = "Substrate/Spatial/Test/Cell/Address.rs";

const P696: &str = "Substrate/Spatial/Test/Cell/Support.rs";

const P697: &str = "Substrate/Spatial/Test/Cell/Tree.rs";

const P698: &str = "Substrate/Spatial/Test/Cell.rs";

const P699: &str = "Substrate/Spatial/Test/Path.rs";

const P700: &str = "Substrate/Spatial/Test/Query/Support/KeyedItem.rs";

const P701: &str = "Substrate/Spatial/Test/Query/Support/LinkItem.rs";

const P702: &str = "Substrate/Spatial/Test/Query/Support/PathItem.rs";

const P703: &str = "Substrate/Spatial/Test/Query/Support.rs";

const P704: &str = "Substrate/Spatial/Test/Query.rs";

const P705: &str = "Substrate/Spatial/Test/Reflow/Support/Record.rs";

const P706: &str = "Substrate/Spatial/Test/Reflow/Support.rs";

const P707: &str = "Substrate/Spatial/Test/Reflow.rs";

const P708: &str = "Substrate/Store/Source/Build/Check/Diagnostic.rs";

const P709: &str = "Substrate/Store/Source/Build/Check/Run/Boundary.rs";

const P710: &str = "Substrate/Store/Source/Build/Check/Run/Consumer.rs";

const P711: &str = "Substrate/Store/Source/Build/Check/Run/Evidence/Corpus.rs";

const P712: &str = "Substrate/Store/Source/Build/Check/Run/Evidence/Mining.rs";

const P713: &str = "Substrate/Store/Source/Build/Check/Run/Evidence.rs";

const P714: &str = "Substrate/Store/Source/Build/Check/Run/Family/Reducers.rs";

const P715: &str = "Substrate/Store/Source/Build/Check/Run/Family/Schema.rs";

const P716: &str = "Substrate/Store/Source/Build/Check/Run/Family.rs";

const P717: &str = "Substrate/Store/Source/Build/Check/Run/Key.rs";

const P718: &str =
	"Substrate/Store/Source/Build/Check/Run/Model/Projections.rs";

const P719: &str = "Substrate/Store/Source/Build/Check/Run/Model/Sources.rs";

const P720: &str = "Substrate/Store/Source/Build/Check/Run/Model.rs";

const P721: &str = "Substrate/Store/Source/Build/Check/Run/Procedure.rs";

const P722: &str = "Substrate/Store/Source/Build/Check/Run.rs";

const P723: &str = "Substrate/Store/Source/Build/Check.rs";

const P724: &str = "Substrate/Store/Source/Build/Emit/Cell_Token.rs";

const P725: &str = "Substrate/Store/Source/Build/Emit/Command_Registry.rs";

const P726: &str = "Substrate/Store/Source/Build/Emit.rs";

const P727: &str = "Substrate/Store/Source/Build/Freeze/Platform.rs";

const P728: &str = "Substrate/Store/Source/Build/Freeze.rs";

const P729: &str =
	"Substrate/Store/Source/Build/Generation/Artifact/Machine.rs";

const P730: &str = "Substrate/Store/Source/Build/Generation/Artifact.rs";

const P731: &str = "Substrate/Store/Source/Build/Generation/Effect/Apply.rs";

const P732: &str = "Substrate/Store/Source/Build/Generation/Effect.rs";

const P733: &str = "Substrate/Store/Source/Build/Generation.rs";

const P734: &str = "Substrate/Store/Source/Build/Lock.rs";

const P735: &str = "Substrate/Store/Source/Build/Manifest.rs";

const P736: &str = "Substrate/Store/Source/Build/Migration.rs";

const P737: &str = "Substrate/Store/Source/Build/Model.rs";

const P738: &str =
	"Substrate/Store/Source/Build/Projector/Render/Inventory/Catalog.rs";

const P739: &str =
	"Substrate/Store/Source/Build/Projector/Render/Inventory/Surface.rs";

const P740: &str = "Substrate/Store/Source/Build/Projector/Render/Inventory.rs";

const P741: &str = "Substrate/Store/Source/Build/Projector/Render/Lifecycle.rs";

const P742: &str =
	"Substrate/Store/Source/Build/Projector/Render/Projection/Contract.rs";

const P743: &str =
	"Substrate/Store/Source/Build/Projector/Render/Projection/Recipe.rs";

const P744: &str =
	"Substrate/Store/Source/Build/Projector/Render/Projection.rs";

const P745: &str = "Substrate/Store/Source/Build/Projector/Render.rs";

const P746: &str = "Substrate/Store/Source/Build/Projector.rs";

const P747: &str = "Substrate/Store/Source/Build.rs";

const P748: &str = "Substrate/Store/Source/Cache/FactScan/Shard.rs";

const P749: &str = "Substrate/Store/Source/Cache/FactScan.rs";

const P750: &str = "Substrate/Store/Source/Cache.rs";

const P751: &str = "Substrate/Store/Source/Contract/Capability.rs";

const P752: &str = "Substrate/Store/Source/Contract/Channel.rs";

const P753: &str = "Substrate/Store/Source/Contract/Composition.rs";

const P754: &str = "Substrate/Store/Source/Contract/Constraint.rs";

const P755: &str = "Substrate/Store/Source/Contract/Feature.rs";

const P756: &str = "Substrate/Store/Source/Contract/Model.rs";

const P757: &str = "Substrate/Store/Source/Contract/Schema.rs";

const P758: &str = "Substrate/Store/Source/Contract/Selection.rs";

const P759: &str = "Substrate/Store/Source/Contract/Service.rs";

const P760: &str = "Substrate/Store/Source/Contract/Surface.rs";

const P761: &str = "Substrate/Store/Source/Contract.rs";

const P762: &str = "Substrate/Store/Source/Derived/Compact.rs";

const P763: &str = "Substrate/Store/Source/Derived/Migration.rs";

const P764: &str = "Substrate/Store/Source/Derived/Read.rs";

const P765: &str = "Substrate/Store/Source/Derived/Row.rs";

const P766: &str = "Substrate/Store/Source/Derived/Schema.rs";

const P767: &str = "Substrate/Store/Source/Derived.rs";

const P768: &str = "Substrate/Store/Source/Flow/Cascade/Run.rs";

const P769: &str = "Substrate/Store/Source/Flow/Cascade.rs";

const P770: &str = "Substrate/Store/Source/Flow/Connection.rs";

const P771: &str = "Substrate/Store/Source/Flow/Fanout.rs";

const P772: &str = "Substrate/Store/Source/Flow/Hook.rs";

const P773: &str = "Substrate/Store/Source/Flow/Rail.rs";

const P774: &str = "Substrate/Store/Source/Flow/Reducer/Run/Derive/Graph.rs";

const P775: &str = "Substrate/Store/Source/Flow/Reducer/Run/Derive/View.rs";

const P776: &str = "Substrate/Store/Source/Flow/Reducer/Run/Derive.rs";

const P777: &str = "Substrate/Store/Source/Flow/Reducer/Run/Reduce.rs";

const P778: &str = "Substrate/Store/Source/Flow/Reducer/Run/Seal.rs";

const P779: &str = "Substrate/Store/Source/Flow/Reducer/Run.rs";

const P780: &str = "Substrate/Store/Source/Flow/Reducer.rs";

const P781: &str = "Substrate/Store/Source/Flow/Reducers.rs";

const P782: &str = "Substrate/Store/Source/Flow/Reduction.rs";

const P783: &str = "Substrate/Store/Source/Flow/Round.rs";

const P784: &str = "Substrate/Store/Source/Flow/Schedule.rs";

const P785: &str = "Substrate/Store/Source/Flow/Stream.rs";

const P786: &str = "Substrate/Store/Source/Flow/Triggers.rs";

const P787: &str = "Substrate/Store/Source/Flow.rs";

const P788: &str = "Substrate/Store/Source/Foundation/Contracts.rs";

const P789: &str = "Substrate/Store/Source/Foundation/Discard/Acks.rs";

const P790: &str = "Substrate/Store/Source/Foundation/Discard/Counter.rs";

const P791: &str = "Substrate/Store/Source/Foundation/Discard/Reason.rs";

const P792: &str = "Substrate/Store/Source/Foundation/Discard/Scanning.rs";

const P793: &str = "Substrate/Store/Source/Foundation/Discard.rs";

const P794: &str = "Substrate/Store/Source/Foundation/Error.rs";

const P795: &str = "Substrate/Store/Source/Foundation/Eval/Kind.rs";

const P796: &str = "Substrate/Store/Source/Foundation/Eval/Value.rs";

const P797: &str = "Substrate/Store/Source/Foundation/Eval.rs";

const P798: &str = "Substrate/Store/Source/Foundation/Family.rs";

const P799: &str = "Substrate/Store/Source/Foundation/Reference.rs";

const P800: &str = "Substrate/Store/Source/Foundation/Replay.rs";

const P801: &str = "Substrate/Store/Source/Foundation/Snapshot.rs";

const P802: &str = "Substrate/Store/Source/Foundation/Spec.rs";

const P803: &str = "Substrate/Store/Source/Foundation/State.rs";

const P804: &str = "Substrate/Store/Source/Foundation/Vocabulary.rs";

const P805: &str = "Substrate/Store/Source/Foundation.rs";

const P806: &str = "Substrate/Store/Source/Interface/Adapter.rs";

const P807: &str = "Substrate/Store/Source/Interface/Dialect.rs";

const P808: &str = "Substrate/Store/Source/Interface/Exchange.rs";

const P809: &str = "Substrate/Store/Source/Interface/Export.rs";

const P810: &str =
	"Substrate/Store/Source/Interface/Host/Declaration/Contract.rs";

const P811: &str =
	"Substrate/Store/Source/Interface/Host/Declaration/Template.rs";

const P812: &str = "Substrate/Store/Source/Interface/Host/Declaration.rs";

const P813: &str =
	"Substrate/Store/Source/Interface/Host/Dispersion/Override.rs";

const P814: &str =
	"Substrate/Store/Source/Interface/Host/Dispersion/Provider.rs";

const P815: &str =
	"Substrate/Store/Source/Interface/Host/Dispersion/Substitution.rs";

const P816: &str = "Substrate/Store/Source/Interface/Host/Dispersion.rs";

const P817: &str = "Substrate/Store/Source/Interface/Host.rs";

const P818: &str = "Substrate/Store/Source/Interface/Proposal.rs";

const P819: &str = "Substrate/Store/Source/Interface/Reading.rs";

const P820: &str = "Substrate/Store/Source/Interface.rs";

const P821: &str = "Substrate/Store/Source/Inventory/Addresses.rs";

const P822: &str = "Substrate/Store/Source/Inventory/Join.rs";

const P823: &str = "Substrate/Store/Source/Inventory/Mechanism.rs";

const P824: &str = "Substrate/Store/Source/Inventory/Provider.rs";

const P825: &str = "Substrate/Store/Source/Inventory/Query/Artefact.rs";

const P826: &str = "Substrate/Store/Source/Inventory/Query/Database/Store.rs";

const P827: &str = "Substrate/Store/Source/Inventory/Query/Database.rs";

const P828: &str = "Substrate/Store/Source/Inventory/Query.rs";

const P829: &str = "Substrate/Store/Source/Inventory/S2/Address/Gate.rs";

const P830: &str =
	"Substrate/Store/Source/Inventory/S2/Address/Query/Filters.rs";

const P831: &str = "Substrate/Store/Source/Inventory/S2/Address/Query/Rows.rs";

const P832: &str = "Substrate/Store/Source/Inventory/S2/Address/Query.rs";

const P833: &str = "Substrate/Store/Source/Inventory/S2/Address/Reflow.rs";

const P834: &str = "Substrate/Store/Source/Inventory/S2/Address.rs";

const P835: &str = "Substrate/Store/Source/Inventory/S2/Family/Cell.rs";

const P836: &str = "Substrate/Store/Source/Inventory/S2/Family/Flow.rs";

const P837: &str = "Substrate/Store/Source/Inventory/S2/Family/Invocation.rs";

const P838: &str = "Substrate/Store/Source/Inventory/S2/Family/Link.rs";

const P839: &str = "Substrate/Store/Source/Inventory/S2/Family/Policy.rs";

const P840: &str = "Substrate/Store/Source/Inventory/S2/Family/Sequence.rs";

const P841: &str = "Substrate/Store/Source/Inventory/S2/Family/Shape.rs";

const P842: &str = "Substrate/Store/Source/Inventory/S2/Family.rs";

const P843: &str = "Substrate/Store/Source/Inventory/S2.rs";

const P844: &str = "Substrate/Store/Source/Inventory/Surface.rs";

const P845: &str = "Substrate/Store/Source/Inventory/Surfaces.rs";

const P846: &str = "Substrate/Store/Source/Inventory.rs";

const P847: &str = "Substrate/Store/Source/Knowledge/Candidate.rs";

const P848: &str = "Substrate/Store/Source/Knowledge/Carrier.rs";

const P849: &str = "Substrate/Store/Source/Knowledge/Change.rs";

const P850: &str = "Substrate/Store/Source/Knowledge/Concept.rs";

const P851: &str = "Substrate/Store/Source/Knowledge/Evidence.rs";

const P852: &str = "Substrate/Store/Source/Knowledge/ProducedBy.rs";

const P853: &str = "Substrate/Store/Source/Knowledge/Provenance.rs";

const P854: &str = "Substrate/Store/Source/Knowledge/Session.rs";

const P855: &str = "Substrate/Store/Source/Knowledge/Tree.rs";

const P856: &str = "Substrate/Store/Source/Knowledge/Turn.rs";

const P857: &str = "Substrate/Store/Source/Knowledge.rs";

const P858: &str = "Substrate/Store/Source/Library.rs";

const P859: &str = "Substrate/Store/Source/Lifecycle/ControlFlow.rs";

const P860: &str = "Substrate/Store/Source/Lifecycle/Derivation.rs";

const P861: &str = "Substrate/Store/Source/Lifecycle/Derived.rs";

const P862: &str = "Substrate/Store/Source/Lifecycle/Dynamics.rs";

const P863: &str = "Substrate/Store/Source/Lifecycle/FlowProjection.rs";

const P864: &str = "Substrate/Store/Source/Lifecycle/Machine.rs";

const P865: &str = "Substrate/Store/Source/Lifecycle/Position.rs";

const P866: &str = "Substrate/Store/Source/Lifecycle/State.rs";

const P867: &str = "Substrate/Store/Source/Lifecycle/Terminal.rs";

const P868: &str = "Substrate/Store/Source/Lifecycle/Transition/Derive.rs";

const P869: &str = "Substrate/Store/Source/Lifecycle/Transition.rs";

const P870: &str = "Substrate/Store/Source/Lifecycle.rs";

const P871: &str = "Substrate/Store/Source/Projection/Column.rs";

const P872: &str = "Substrate/Store/Source/Projection/Consumer.rs";

const P873: &str = "Substrate/Store/Source/Projection/Filter.rs";

const P874: &str = "Substrate/Store/Source/Projection/Index.rs";

const P875: &str = "Substrate/Store/Source/Projection/Listener.rs";

const P876: &str = "Substrate/Store/Source/Projection/Model.rs";

const P877: &str = "Substrate/Store/Source/Projection/Reactive.rs";

const P878: &str = "Substrate/Store/Source/Projection/Requirement.rs";

const P879: &str = "Substrate/Store/Source/Projection/Rule/Apply.rs";

const P880: &str = "Substrate/Store/Source/Projection/Rule.rs";

const P881: &str = "Substrate/Store/Source/Projection/Subscription.rs";

const P882: &str = "Substrate/Store/Source/Projection/View.rs";

const P883: &str = "Substrate/Store/Source/Projection.rs";

const P884: &str = "Substrate/Store/Source/Runtime/Ask.rs";

const P885: &str = "Substrate/Store/Source/Runtime/CLI/Run/Action/Inspect.rs";

const P886: &str = "Substrate/Store/Source/Runtime/CLI/Run/Action/Mutate.rs";

const P887: &str = "Substrate/Store/Source/Runtime/CLI/Run/Action.rs";

const P888: &str =
	"Substrate/Store/Source/Runtime/CLI/Run/Inspect/Observations.rs";

const P889: &str = "Substrate/Store/Source/Runtime/CLI/Run/Inspect/Records.rs";

const P890: &str = "Substrate/Store/Source/Runtime/CLI/Run/Inspect.rs";

const P891: &str =
	"Substrate/Store/Source/Runtime/CLI/Run/Lifecycle/Mutation.rs";

const P892: &str =
	"Substrate/Store/Source/Runtime/CLI/Run/Lifecycle/Support.rs";

const P893: &str = "Substrate/Store/Source/Runtime/CLI/Run/Lifecycle.rs";

const P894: &str = "Substrate/Store/Source/Runtime/CLI/Run/Query/Evaluation.rs";

const P895: &str = "Substrate/Store/Source/Runtime/CLI/Run/Query/Records.rs";

const P896: &str = "Substrate/Store/Source/Runtime/CLI/Run/Query.rs";

const P897: &str = "Substrate/Store/Source/Runtime/CLI/Run/Table/Catalogue.rs";

const P898: &str =
	"Substrate/Store/Source/Runtime/CLI/Run/Table/Derivations.rs";

const P899: &str = "Substrate/Store/Source/Runtime/CLI/Run/Table.rs";

const P900: &str = "Substrate/Store/Source/Runtime/CLI/Run.rs";

const P901: &str = "Substrate/Store/Source/Runtime/CLI.rs";

const P902: &str = "Substrate/Store/Source/Runtime/Env.rs";

const P903: &str = "Substrate/Store/Source/Runtime/Junction/Junction.rs";

const P904: &str = "Substrate/Store/Source/Runtime/Junction/State.rs";

const P905: &str = "Substrate/Store/Source/Runtime/Junction.rs";

const P906: &str = "Substrate/Store/Source/Runtime/Poll.rs";

const P907: &str = "Substrate/Store/Source/Runtime/Publish.rs";

const P908: &str = "Substrate/Store/Source/Runtime/Require.rs";

const P909: &str = "Substrate/Store/Source/Runtime.rs";

const P910: &str = "Substrate/Store/Source/Shard/Manifest.rs";

const P911: &str = "Substrate/Store/Source/Shard/Publish.rs";

const P912: &str = "Substrate/Store/Source/Shard/Seal.rs";

const P913: &str = "Substrate/Store/Source/Shard.rs";

const P914: &str = "Substrate/Store/Source/Upstream.rs";

const P915: &str = "Substrate/Store/Source/URIValue_Test.rs";

const P916: &str = "Substrate/Store/Source/Workflow/Claim.rs";

const P917: &str = "Substrate/Store/Source/Workflow/Execution.rs";

const P918: &str = "Substrate/Store/Source/Workflow/Port.rs";

const P919: &str = "Substrate/Store/Source/Workflow/Procedure/Handlers.rs";

const P920: &str = "Substrate/Store/Source/Workflow/Procedure/Planning.rs";

const P921: &str = "Substrate/Store/Source/Workflow/Procedure.rs";

const P922: &str = "Substrate/Store/Source/Workflow/Structure.rs";

const P923: &str = "Substrate/Store/Source/Workflow/Workaround.rs";

const P924: &str = "Substrate/Store/Source/Workflow.rs";

const P925: &str = "Substrate/Store/Test/Boundary.rs";

const P926: &str = "Substrate/Store/Test/Cache.rs";

const P927: &str = "Substrate/Store/Test/Cascade/Run.rs";

const P928: &str = "Substrate/Store/Test/Cascade.rs";

const P929: &str = "Substrate/Store/Test/Channel.rs";

const P930: &str = "Substrate/Store/Test/Column.rs";

const P931: &str = "Substrate/Store/Test/Commitlog.rs";

const P932: &str = "Substrate/Store/Test/Concept.rs";

const P933: &str = "Substrate/Store/Test/Connection.rs";

const P934: &str = "Substrate/Store/Test/Constraint.rs";

const P935: &str = "Substrate/Store/Test/Consumer.rs";

const P936: &str = "Substrate/Store/Test/Container.rs";

const P937: &str = "Substrate/Store/Test/Context.rs";

const P938: &str = "Substrate/Store/Test/ControlFlow.rs";

const P939: &str = "Substrate/Store/Test/Derived.rs";

const P940: &str = "Substrate/Store/Test/DialectFamily.rs";

const P941: &str = "Substrate/Store/Test/Discard.rs";

const P942: &str = "Substrate/Store/Test/Emit.rs";

const P943: &str = "Substrate/Store/Test/ErrorProbe.rs";

const P944: &str = "Substrate/Store/Test/Event.rs";

const P945: &str = "Substrate/Store/Test/Export.rs";

const P946: &str = "Substrate/Store/Test/ExportDialectCheck.rs";

const P947: &str = "Substrate/Store/Test/ExportFamily.rs";

const P948: &str = "Substrate/Store/Test/Fanout.rs";

const P949: &str = "Substrate/Store/Test/Filter.rs";

const P950: &str = "Substrate/Store/Test/Freeze.rs";

const P951: &str = "Substrate/Store/Test/Hook.rs";

const P952: &str = "Substrate/Store/Test/Host/Host.rs";

const P953: &str = "Substrate/Store/Test/Host/HostOverride.rs";

const P954: &str = "Substrate/Store/Test/Host/HostProvider.rs";

const P955: &str = "Substrate/Store/Test/Host/HostTemplate.rs";

const P956: &str = "Substrate/Store/Test/Index.rs";

const P957: &str = "Substrate/Store/Test/IPCDispatch.rs";

const P958: &str = "Substrate/Store/Test/Join.rs";

const P959: &str = "Substrate/Store/Test/Junction.rs";

const P960: &str = "Substrate/Store/Test/Listener.rs";

const P961: &str = "Substrate/Store/Test/Machine/Advance.rs";

const P962: &str = "Substrate/Store/Test/Machine/States.rs";

const P963: &str = "Substrate/Store/Test/Machine.rs";

const P964: &str = "Substrate/Store/Test/Model.rs";

const P965: &str = "Substrate/Store/Test/ProducedBy.rs";

const P966: &str = "Substrate/Store/Test/Provider.rs";

const P967: &str = "Substrate/Store/Test/Query/Support.rs";

const P968: &str = "Substrate/Store/Test/Query.rs";

const P969: &str = "Substrate/Store/Test/RecurseFamily.rs";

const P970: &str = "Substrate/Store/Test/Round/Advance.rs";

const P971: &str = "Substrate/Store/Test/Round.rs";

const P972: &str = "Substrate/Store/Test/Rule/Apply.rs";

const P973: &str = "Substrate/Store/Test/Rule.rs";

const P974: &str = "Substrate/Store/Test/S2/S2Cell.rs";

const P975: &str = "Substrate/Store/Test/S2/S2Gate.rs";

const P976: &str = "Substrate/Store/Test/S2/S2Policy.rs";

const P977: &str = "Substrate/Store/Test/S2/S2Query.rs";

const P978: &str = "Substrate/Store/Test/S2/S2Reflow.rs";

const P979: &str = "Substrate/Store/Test/S2/S2Stores.rs";

const P980: &str = "Substrate/Store/Test/Schedule.rs";

const P981: &str = "Substrate/Store/Test/Seal.rs";

const P982: &str = "Substrate/Store/Test/Selection.rs";

const P983: &str = "Substrate/Store/Test/State/Apply.rs";

const P984: &str = "Substrate/Store/Test/State/Replay.rs";

const P985: &str = "Substrate/Store/Test/State.rs";

const P986: &str = "Substrate/Store/Test/Static.rs";

const P987: &str = "Substrate/Store/Test/Stream.rs";

const P988: &str = "Substrate/Store/Test/Support/Build/Emit.rs";

const P989: &str = "Substrate/Store/Test/Support/Build/Freeze.rs";

const P990: &str = "Substrate/Store/Test/Support/Build.rs";

const P991: &str = "Substrate/Store/Test/Support/Contract/Channel.rs";

const P992: &str = "Substrate/Store/Test/Support/Contract/Selection.rs";

const P993: &str = "Substrate/Store/Test/Support/Contract.rs";

const P994: &str = "Substrate/Store/Test/Support/Flow/Cascade.rs";

const P995: &str = "Substrate/Store/Test/Support/Flow/Commitlog.rs";

const P996: &str = "Substrate/Store/Test/Support/Flow/Connection.rs";

const P997: &str = "Substrate/Store/Test/Support/Flow/Hook.rs";

const P998: &str = "Substrate/Store/Test/Support/Flow/Schedule.rs";

const P999: &str = "Substrate/Store/Test/Support/Flow.rs";

const P1000: &str = "Substrate/Store/Test/Support/Foundation/Event.rs";

const P1001: &str = "Substrate/Store/Test/Support/Foundation.rs";

const P1002: &str = "Substrate/Store/Test/Support/Interface/Boundary.rs";

const P1003: &str = "Substrate/Store/Test/Support/Interface/DialectFamily.rs";

const P1004: &str = "Substrate/Store/Test/Support/Interface/Export.rs";

const P1005: &str =
	"Substrate/Store/Test/Support/Interface/ExportDialectCheck.rs";

const P1006: &str = "Substrate/Store/Test/Support/Interface/ExportFamily.rs";

const P1007: &str = "Substrate/Store/Test/Support/Interface/Host.rs";

const P1008: &str = "Substrate/Store/Test/Support/Interface/HostOverride.rs";

const P1009: &str = "Substrate/Store/Test/Support/Interface/HostProvider.rs";

const P1010: &str = "Substrate/Store/Test/Support/Interface/RecurseFamily.rs";

const P1011: &str = "Substrate/Store/Test/Support/Interface.rs";

const P1012: &str = "Substrate/Store/Test/Support/Inventory/Provider.rs";

const P1013: &str = "Substrate/Store/Test/Support/Inventory/S2Query.rs";

const P1014: &str = "Substrate/Store/Test/Support/Inventory/S2Reflow.rs";

const P1015: &str = "Substrate/Store/Test/Support/Inventory/Surface.rs";

const P1016: &str = "Substrate/Store/Test/Support/Inventory.rs";

const P1017: &str = "Substrate/Store/Test/Support/Lifecycle/Machine.rs";

const P1018: &str = "Substrate/Store/Test/Support/Lifecycle/State.rs";

const P1019: &str = "Substrate/Store/Test/Support/Lifecycle/Terminal.rs";

const P1020: &str = "Substrate/Store/Test/Support/Lifecycle/Transition.rs";

const P1021: &str = "Substrate/Store/Test/Support/Lifecycle.rs";

const P1022: &str = "Substrate/Store/Test/Support/Projection/Column.rs";

const P1023: &str = "Substrate/Store/Test/Support/Projection/Consumer.rs";

const P1024: &str = "Substrate/Store/Test/Support/Projection/Index.rs";

const P1025: &str = "Substrate/Store/Test/Support/Projection/Listener.rs";

const P1026: &str = "Substrate/Store/Test/Support/Projection/Rule.rs";

const P1027: &str = "Substrate/Store/Test/Support/Projection/View.rs";

const P1028: &str = "Substrate/Store/Test/Support/Projection.rs";

const P1029: &str = "Substrate/Store/Test/Support/Runtime/Junction/Realize.rs";

const P1030: &str = "Substrate/Store/Test/Support/Runtime/Junction/Silent.rs";

const P1031: &str = "Substrate/Store/Test/Support/Runtime/Junction.rs";

const P1032: &str = "Substrate/Store/Test/Support/Runtime.rs";

const P1033: &str = "Substrate/Store/Test/Support/Shared/Fixture.rs";

const P1034: &str = "Substrate/Store/Test/Support/Shared.rs";

const P1035: &str = "Substrate/Store/Test/Support/Workflow/Witness.rs";

const P1036: &str = "Substrate/Store/Test/Support/Workflow/Workaround.rs";

const P1037: &str = "Substrate/Store/Test/Support/Workflow.rs";

const P1038: &str = "Substrate/Store/Test/Support.rs";

const P1039: &str = "Substrate/Store/Test/Surface.rs";

const P1040: &str = "Substrate/Store/Test/Terminal.rs";

const P1041: &str = "Substrate/Store/Test/Transition.rs";

const P1042: &str = "Substrate/Store/Test/View.rs";

const P1043: &str = "Substrate/Store/Test/Witness.rs";

const P1044: &str = "Substrate/Store/Test/Workaround.rs";

const P1045: &str = "Substrate/Style/Source/Blank/TypeScript/Tests.rs";

const P1046: &str = "Substrate/Style/Source/Blank/TypeScript.rs";

const P1047: &str = "Substrate/Style/Source/Blank.rs";

const P1048: &str = "Substrate/Style/Source/Keys/Collect/Script_Collector.rs";

const P1049: &str = "Substrate/Style/Source/Keys/Collect.rs";

const P1050: &str = "Substrate/Style/Source/Keys/Rule.rs";

const P1051: &str = "Substrate/Style/Source/Keys/Sort.rs";

const P1052: &str = "Substrate/Style/Source/Keys/Tests.rs";

const P1053: &str = "Substrate/Style/Source/Keys.rs";

const P1054: &str = "Substrate/Style/Source/Library.rs";

const P1056: &str = "Substrate/Syntactic/Source/Fault.rs";

const P1057: &str = "Substrate/Syntactic/Source/Library.rs";

const P1058: &str = "Substrate/Syntactic/Source/Rust.rs";

const P1059: &str = "Substrate/Syntactic/Source/Summary/Type.rs";

const P1060: &str = "Substrate/Syntactic/Source/Summary.rs";

const P1061: &str = "Substrate/Syntactic/Source/Text/Patch.rs";

const P1062: &str = "Substrate/Syntactic/Source/Text.rs";

const P1063: &str = "Substrate/Syntactic/Source/TypeScript/Emit/Fault.rs";

const P1064: &str = "Substrate/Syntactic/Source/TypeScript/Emit/Program.rs";

const P1065: &str = "Substrate/Syntactic/Source/TypeScript/Emit/String.rs";

const P1066: &str = "Substrate/Syntactic/Source/TypeScript/Emit.rs";

const P1067: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Apply.rs";

const P1068: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Build.rs";

const P1069: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Contract.rs";

const P1070: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Convert.rs";

const P1071: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Entry.rs";

const P1072: &str =
	"Substrate/Syntactic/Source/TypeScript/Machine/Impl/Analysis.rs";

const P1073: &str =
	"Substrate/Syntactic/Source/TypeScript/Machine/Impl/Emission.rs";

const P1074: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Impl.rs";

const P1075: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Read.rs";

const P1076: &str = "Substrate/Syntactic/Source/TypeScript/Machine/Render.rs";

const P1077: &str = "Substrate/Syntactic/Source/TypeScript/Machine.rs";

const P1078: &str =
	"Substrate/Syntactic/Source/TypeScript/Model/Declare/Kind.rs";

const P1079: &str = "Substrate/Syntactic/Source/TypeScript/Model/Declare.rs";

const P1080: &str = "Substrate/Syntactic/Source/TypeScript/Model/Module.rs";

const P1081: &str = "Substrate/Syntactic/Source/TypeScript/Model/Source.rs";

const P1082: &str = "Substrate/Syntactic/Source/TypeScript/Model/Value.rs";

const P1083: &str = "Substrate/Syntactic/Source/TypeScript/Model.rs";

const P1084: &str = "Substrate/Syntactic/Source/TypeScript/Oxc.rs";

const P1085: &str = "Substrate/Syntactic/Source/TypeScript/Parse.rs";

const P1086: &str = "Substrate/Syntactic/Source/TypeScript/Read.rs";

const P1087: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite/Call.rs";

const P1088: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite/Fault.rs";

const P1089: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite/Module.rs";

const P1090: &str = "Substrate/Syntactic/Source/TypeScript/Rewrite.rs";

const P1091: &str = "Substrate/Syntactic/Source/TypeScript/SourceType.rs";

const P1092: &str = "Substrate/Syntactic/Source/TypeScript/Validate/Capture.rs";

const P1093: &str = "Substrate/Syntactic/Source/TypeScript/Validate/Support.rs";

const P1094: &str = "Substrate/Syntactic/Source/TypeScript/Validate.rs";

const P1095: &str = "Substrate/Syntactic/Source/TypeScript.rs";

const P1096: &str = "Substrate/Syntactic/Test/Library/Parse/rust_file_summarises_items_and_imports.rs";

const P1097: &str = "Substrate/Syntactic/Test/Library/Parse.rs";

const P1098: &str = "Substrate/Syntactic/Test/Library/Support.rs";

const P1099: &str = "Substrate/Syntactic/Test/Library/TypeScript.rs";

const P1100: &str = "Substrate/Syntactic/Test/Library.rs";

const P1101: &str = "Substrate/Syntactic/Test/Machine.rs";

const P1102: &str = "Substrate/Syntactic/Test/Summary.rs";

const P1103: &str = "Substrate/Tabular/Source/Library.rs";

const P1104: &str = "Substrate/Tabular/Source/Query/Filter.rs";

const P1105: &str = "Substrate/Tabular/Source/Query/Select.rs";

const P1106: &str = "Substrate/Tabular/Source/Query.rs";

const P1107: &str = "Substrate/Tabular/Source/Record/Descriptor.rs";

const P1108: &str = "Substrate/Tabular/Source/Record/JSON/Decode.rs";

const P1109: &str = "Substrate/Tabular/Source/Record/JSON/Encode.rs";

const P1110: &str = "Substrate/Tabular/Source/Record/JSON/Field.rs";

const P1111: &str = "Substrate/Tabular/Source/Record/JSON.rs";

const P1112: &str = "Substrate/Tabular/Source/Record.rs";

const P1113: &str = "Substrate/Tabular/Source/Storage/Address.rs";

const P1114: &str = "Substrate/Tabular/Source/Storage/Open/Access/Write_Db.rs";

const P1115: &str = "Substrate/Tabular/Source/Storage/Open/Access.rs";

const P1116: &str = "Substrate/Tabular/Source/Storage/Open/Lock.rs";

const P1117: &str = "Substrate/Tabular/Source/Storage/Open.rs";

const P1118: &str = "Substrate/Tabular/Source/Storage/Row.rs";

const P1119: &str = "Substrate/Tabular/Source/Storage/Table/Cache.rs";

const P1120: &str =
	"Substrate/Tabular/Source/Storage/Table/Contract/Capability.rs";

const P1121: &str =
	"Substrate/Tabular/Source/Storage/Table/Contract/Command.rs";

const P1122: &str = "Substrate/Tabular/Source/Storage/Table/Contract/Fact.rs";

const P1123: &str =
	"Substrate/Tabular/Source/Storage/Table/Contract/Service.rs";

const P1124: &str = "Substrate/Tabular/Source/Storage/Table/Contract.rs";

const P1125: &str = "Substrate/Tabular/Source/Storage/Table/Derived.rs";

const P1126: &str =
	"Substrate/Tabular/Source/Storage/Table/Foundation/Identity.rs";

const P1127: &str =
	"Substrate/Tabular/Source/Storage/Table/Foundation/Runtime.rs";

const P1128: &str =
	"Substrate/Tabular/Source/Storage/Table/Foundation/Store.rs";

const P1129: &str = "Substrate/Tabular/Source/Storage/Table/Foundation.rs";

const P1130: &str = "Substrate/Tabular/Source/Storage/Table/Host/Adapter.rs";

const P1131: &str = "Substrate/Tabular/Source/Storage/Table/Host/Surface.rs";

const P1132: &str = "Substrate/Tabular/Source/Storage/Table/Host.rs";

const P1133: &str = "Substrate/Tabular/Source/Storage/Table/Knowledge.rs";

const P1134: &str = "Substrate/Tabular/Source/Storage/Table/Model/Boundary.rs";

const P1135: &str = "Substrate/Tabular/Source/Storage/Table/Model/Policy.rs";

const P1136: &str = "Substrate/Tabular/Source/Storage/Table/Model/Schema.rs";

const P1137: &str = "Substrate/Tabular/Source/Storage/Table/Model/State.rs";

const P1138: &str = "Substrate/Tabular/Source/Storage/Table/Model.rs";

const P1139: &str = "Substrate/Tabular/Source/Storage/Table/S2/Cell.rs";

const P1140: &str = "Substrate/Tabular/Source/Storage/Table/S2/Flow.rs";

const P1141: &str = "Substrate/Tabular/Source/Storage/Table/S2.rs";

const P1142: &str = "Substrate/Tabular/Source/Storage/Table/Structure/Fault.rs";

const P1143: &str = "Substrate/Tabular/Source/Storage/Table/Structure/Flow.rs";

const P1144: &str =
	"Substrate/Tabular/Source/Storage/Table/Structure/Record.rs";

const P1145: &str = "Substrate/Tabular/Source/Storage/Table/Structure.rs";

const P1146: &str = "Substrate/Tabular/Source/Storage/Table/Upstream.rs";

const P1147: &str = "Substrate/Tabular/Source/Storage/Table.rs";

const P1148: &str = "Substrate/Tabular/Source/Storage.rs";

const P1149: &str = "Substrate/Tabular/Source/Template.rs";

const P1150: &str = "Substrate/Tabular/Test/Address/Support.rs";

const P1151: &str = "Substrate/Tabular/Test/Address.rs";

const P1152: &str = "Substrate/Tabular/Test/Descriptor/Support.rs";

const P1153: &str = "Substrate/Tabular/Test/Descriptor.rs";

const P1154: &str = "Substrate/Tabular/Test/Filter.rs";

const P1155: &str = "Substrate/Tabular/Test/JSON/Support/Failing.rs";

const P1156: &str = "Substrate/Tabular/Test/JSON/Support.rs";

const P1157: &str = "Substrate/Tabular/Test/JSON.rs";

const P1158: &str = "Substrate/Tabular/Test/Open/Support.rs";

const P1159: &str = "Substrate/Tabular/Test/Open.rs";

const P1160: &str = "Substrate/Tabular/Test/Row/Support.rs";

const P1161: &str = "Substrate/Tabular/Test/Row.rs";

const P1162: &str = "Substrate/Tabular/Test/Select/Support.rs";

const P1163: &str = "Substrate/Tabular/Test/Select.rs";

const P1164: &str = "Substrate/Tabular/Test/Table.rs";

const P1165: &str = "Substrate/TestSupport/Source/Environment.rs";

const P1166: &str = "Substrate/TestSupport/Source/Library.rs";

const P1167: &str = "Substrate/TestSupport/Source/RoundTrip.rs";

const P1168: &str = "Substrate/TestSupport/Source/Scratch.rs";

const P1169: &str = "Substrate/TestSupport/Source/Stage/Capture.rs";

const P1170: &str = "Substrate/TestSupport/Source/Stage.rs";

const P1171: &str = "Substrate/TestSupport/Source/Wire.rs";

const P1172: &str = "Substrate/Hosted/Source/Execution/Handle.rs";

const P1173: &str = "Substrate/Hosted/Source/Execution/Spawn.rs";

const P1174: &str = "Substrate/Hosted/Source/Identity.rs";

const P1175: &str =
	"Substrate/Hosted/Source/Platform/Process/Supervisor/Runtime.rs";

const P1176: &str = "Substrate/Tabular/Source/Query/Filter/Predicate.rs";

const P1177: &str = "Substrate/Tabular/Source/Record/Codec.rs";

const P1178: &str = "Substrate/Tabular/Test/Codec.rs";

const P1179: &str = "Substrate/Factory/Source/Global/Compile/Source.rs";

const P1180: &str = "Substrate/Factory/Source/Build/Expand.rs";

const P1181: &str = "Substrate/Factory/Source/Build/WithProvider.rs";

const P1182: &str = "Substrate/Factory/Source/Declaration/All.rs";

const P1183: &str = "Substrate/Factory/Source/Declaration/Binding.rs";

const P1184: &str = "Substrate/Factory/Source/Declaration/Collect.rs";

const P1185: &str = "Substrate/Factory/Source/Declaration/ErrorDeclaration.rs";

const P1186: &str = "Substrate/Factory/Source/Declaration/Errors.rs";

const P1187: &str = "Substrate/Factory/Source/Declaration/Parse.rs";

const P1188: &str = "Substrate/Factory/Source/Declaration/ParseFields.rs";

const P1189: &str = "Substrate/Factory/Source/Declaration/Unquote.rs";

const P1190: &str = "Substrate/Factory/Source/Expand/Bind/Expand.rs";

const P1191: &str = "Substrate/Factory/Source/Expand/Bind/Key.rs";

const P1192: &str = "Substrate/Factory/Source/Expand/CallAt.rs";

const P1193: &str = "Substrate/Factory/Source/Expand/Entry.rs";

const P1194: &str = "Substrate/Factory/Source/Expand/HasLexeme.rs";

const P1195: &str = "Substrate/Factory/Source/Expand/ImportAt.rs";

const P1196: &str = "Substrate/Factory/Source/Expand/LAt.rs";

const P1197: &str = "Substrate/Factory/Source/Expand/Prunable.rs";

const P1198: &str = "Substrate/Factory/Source/Expand/Rewrite.rs";

const P1199: &str = "Substrate/Factory/Source/Expand/WithProvider.rs";

const P1200: &str = "Substrate/Factory/Source/Global/Cache.rs";

const P1201: &str = "Substrate/Factory/Source/Global/Clear.rs";

const P1202: &str = "Substrate/Factory/Source/Global/Compile.rs";

const P1203: &str = "Substrate/Factory/Source/Global/Load.rs";

const P1204: &str = "Substrate/Factory/Source/Local/Compile.rs";

const P1205: &str = "Substrate/Factory/Source/Local/Find.rs";

const P1206: &str = "Substrate/Factory/Source/Provider/Empty/ImplProvider.rs";

const P1207: &str = "Substrate/Factory/Source/Provider/Provider.rs";

const P1208: &str = "Substrate/Factory/Source/Reference.rs";

const P1209: &str = "Substrate/Factory/Source/Report/DigestOf.rs";

const P1210: &str = "Substrate/Factory/Source/Report/Manifest/Check.rs";

const P1211: &str = "Substrate/Factory/Source/Report/Manifest/Digest.rs";

const P1212: &str = "Substrate/Factory/Source/Report/Manifest/IsEmpty.rs";

const P1213: &str = "Substrate/Factory/Source/Report/Manifest/Len.rs";

const P1214: &str = "Substrate/Factory/Source/Report/Manifest/New.rs";

const P1215: &str = "Substrate/Factory/Source/Report/Manifest/Parse.rs";

const P1216: &str = "Substrate/Factory/Source/Report/Manifest/Push.rs";

const P1217: &str = "Substrate/Factory/Source/Report/Manifest/Read.rs";

const P1218: &str = "Substrate/Factory/Source/Report/Manifest/Text.rs";

const P1219: &str = "Substrate/Factory/Source/Report/Manifest/Write.rs";

const P1220: &str = "Substrate/Factory/Source/Report/Record/Check.rs";

const P1221: &str = "Substrate/Factory/Source/Report/Record/New.rs";

const P1222: &str = "Substrate/Factory/Source/Report/Record/Parse.rs";

const P1223: &str = "Substrate/Factory/Source/Report/Record/Text.rs";

const P1224: &str = "Substrate/Factory/Source/Tree/Crate.rs";

const P1225: &str = "Substrate/Factory/Source/Tree/Locals.rs";

const P1226: &str = "Substrate/Factory/Source/Tree/Out.rs";

const P1227: &str = "Substrate/Factory/Source/Tree/OutWith.rs";

const P1228: &str = "Substrate/Factory/Source/Tree/StripInner.rs";

const P1229: &str = "Substrate/Factory/Source/Tree/Summary.rs";

const P1230: &str = "Substrate/Factory/Source/Tree/Walk.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &[
			"AtlasNodeBody",
			"CoordinateBody",
			"MaterialBody",
			"ProposalBody",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P2,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P3,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P4,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P5,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P6,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P7,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P8,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P9,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P10,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P11,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P12,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P13,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P14,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P15,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P16,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P17,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P18,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P19,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P20,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P21,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P22,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P23,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P24,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P25,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P26,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P27,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P28,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P29,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P30,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P31,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P32,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P33,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P34,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P35,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P36,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P37,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P38,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P39,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P40,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P41,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P42,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P43,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P44,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P45,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P46,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P47,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P48,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P49,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P50,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P51,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P52,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P53,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P54,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P55,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P56,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P57,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P58,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P59,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P60,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P61,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P62,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P63,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P64,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P65,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P66,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P67,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P68,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P69,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P70,

		Modules: &[
			"GraphAttributeBody",
			"GraphCellBody",
			"GraphConnectionBody",
			"GraphConnectiveBody",
			"GraphNodeBody",
			"GraphPortBody",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P71,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P72,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P73,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P74,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P75,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P76,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P77,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P78,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P79,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P80,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P81,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P82,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P83,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P84,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P85,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P86,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P87,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P88,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P89,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P90,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P91,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P92,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P93,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P94,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P95,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P96,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P97,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P98,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P99,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P100,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P101,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P102,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P103,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P104,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P105,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P106,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P107,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P108,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P109,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P110,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P111,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P112,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P118,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P119,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P120,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P121,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P122,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P123,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P124,

		Modules: &[
			"TelemetryEventBody",
			"TelemetryMetricBody",
			"TelemetrySpanBody",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P125,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P126,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P127,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P128,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P129,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P130,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P131,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P132,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P133,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P134,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P135,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P136,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P137,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P138,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P139,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P140,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P141,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P142,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P143,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P144,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P145,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P146,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P147,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P148,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P149,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P150,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P151,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P152,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P153,

		Modules: &["RequirementBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P154,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P155,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P156,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P157,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P158,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P159,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P160,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P161,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P162,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P163,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P164,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P165,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P166,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P167,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P168,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P169,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P170,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P171,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P172,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P175,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P176,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P177,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P178,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P179,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P180,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P181,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P182,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P183,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P184,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P185,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P186,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P187,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P188,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P189,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P190,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P191,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P192,

		Modules: &["FailureBody", "OptionsBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P193,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P194,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P195,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P196,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P197,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P198,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P199,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P200,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P201,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P202,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P203,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P204,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P205,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P206,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P207,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P208,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P209,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P210,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P211,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P212,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P213,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P214,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P215,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P216,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P217,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P218,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P219,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P220,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P221,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P222,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P223,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P224,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P225,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P226,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P227,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P228,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P229,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P230,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P231,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P232,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P233,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P234,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P235,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P236,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P237,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P238,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P239,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P240,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P241,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P242,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P243,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P244,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P245,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P246,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P247,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P248,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P249,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P250,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P251,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P252,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P253,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P254,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P255,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P256,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P257,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P258,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P259,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P260,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P261,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P262,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P263,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P264,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P265,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P266,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P267,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P268,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P269,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P270,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P271,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P272,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P273,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P274,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P275,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P276,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P277,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P278,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P279,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P280,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P281,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P282,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P283,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P284,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P285,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P286,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P287,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P288,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P289,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P290,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P291,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P292,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P293,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P294,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P295,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P296,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P297,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P298,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P299,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P300,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P301,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P302,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P303,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P304,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P305,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P306,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P307,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P308,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P309,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P310,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P311,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P312,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P313,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P314,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P315,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P316,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P317,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P318,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P319,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P320,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P321,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P322,

		Modules: &["RecordFields"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P323,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P324,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P325,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P326,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P327,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P328,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P329,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P330,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P331,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P332,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P333,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P334,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P335,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P336,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P337,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P338,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P339,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P340,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P341,

		Modules: &["DeclarationBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P342,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P343,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P344,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P345,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P346,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P347,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P348,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P349,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P350,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P351,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P352,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P353,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P354,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P355,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P356,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P357,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P358,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P359,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P360,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P361,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P362,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P363,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P364,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P365,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P366,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P367,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P368,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P369,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P370,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P371,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P372,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P373,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P374,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P375,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P376,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P377,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P378,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P379,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P380,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P381,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P382,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P383,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P384,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P385,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P386,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P387,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P388,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P389,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P390,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P391,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P392,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P393,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P394,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P395,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P396,

		Modules: &["Message_Catalog_Test", "Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P397,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P398,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P399,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P400,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P401,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P402,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P403,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P404,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P405,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P406,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P407,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P408,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P409,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P410,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P411,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P412,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P413,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P414,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P415,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P416,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P417,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P418,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P419,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P420,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P421,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P422,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P423,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P424,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P425,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P426,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P427,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P428,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P429,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P430,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P431,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P432,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P433,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P434,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P435,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P436,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P437,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P438,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P439,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P440,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P441,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P442,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P443,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P444,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P445,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P446,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P447,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P448,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P449,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P450,

		Modules: &["Registry", "Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P451,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P452,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P453,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P454,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P455,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P456,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P457,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P458,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P459,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P460,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P461,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P462,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P463,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P464,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P465,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P466,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P467,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P468,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P469,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P470,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P471,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P472,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P473,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P474,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P475,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P476,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P477,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P478,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P479,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P480,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P481,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P482,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P483,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P484,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P485,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P486,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P487,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P488,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P489,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P490,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P491,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P492,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P493,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P494,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P495,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P496,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P497,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P498,

		Modules: &["Recovery"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P499,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P500,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P501,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P502,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P503,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P504,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P505,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P506,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P507,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P508,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P509,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P510,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P511,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P512,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P513,

		Modules: &["Result"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P514,

		Modules: &["Under"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P515,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P516,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P517,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P518,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P519,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P520,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P521,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P522,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P523,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P524,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P525,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P526,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P527,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P530,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P531,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P532,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P533,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P534,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P535,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P536,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P537,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P538,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P539,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P540,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P541,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P542,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P543,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P544,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P545,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P546,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P547,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P548,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P549,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P550,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P551,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P552,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P553,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P554,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P555,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P556,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P557,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P558,

		Modules: &["BlockBody", "DeclarationBody", "TableBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P559,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P560,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P561,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P562,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P563,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P564,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P565,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P566,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P567,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P568,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P569,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P570,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P571,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P572,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P573,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P574,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P575,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P576,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P577,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P578,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P579,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P580,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P581,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P582,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P583,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P584,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P585,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P586,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P587,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P588,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P589,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P590,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P591,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P592,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P593,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P594,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P595,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P596,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P597,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P598,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P599,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P600,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P601,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P602,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P603,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P604,

		Modules: &[
			"ActivationBody",
			"ContextBody",
			"CueBody",
			"GuardBody",
			"InvocationBody",
			"ReceiptBody",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P605,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P606,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P607,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P608,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P609,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P610,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P611,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P612,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P613,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P614,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P615,

		Modules: &[
			"ProjectionBody",
			"ProjectionColumnBody",
			"ProjectionPlanBody",
			"RenderCellBody",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P616,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P617,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P620,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P621,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P622,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P623,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P624,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P625,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P626,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P627,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P628,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P629,

		Modules: &["CaptureRingBody", "EntryBody", "SpanBody", "WatchBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P630,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P631,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P632,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P633,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P634,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P635,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P636,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P637,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P638,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P639,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P640,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P641,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P642,

		Modules: &["ScheduleBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P643,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P644,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P645,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P646,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P647,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P648,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P649,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P650,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P651,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P652,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P653,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P654,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P655,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P656,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P657,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P658,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P659,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P660,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P661,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P662,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P663,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P664,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P665,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P666,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P667,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P668,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P669,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P670,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P671,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P672,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P673,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P674,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P675,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P676,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P677,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P678,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P679,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P680,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P681,

		Modules: &["Grouped_Leading", "Split"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P682,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P683,

		Modules: &["CellBody"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P684,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P685,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P686,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P687,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P688,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P689,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P690,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P691,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P692,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P693,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P694,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P695,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P696,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P697,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P698,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P699,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P700,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P701,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P702,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P703,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P704,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P705,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P706,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P707,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P708,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P709,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P710,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P711,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P712,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P713,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P714,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P715,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P716,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P717,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P718,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P719,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P720,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P721,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P722,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P723,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P724,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P725,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P726,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P727,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P728,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P729,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P730,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P731,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P732,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P733,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P734,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P735,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P736,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P737,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P738,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P739,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P740,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P741,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P742,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P743,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P744,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P745,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P746,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P747,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P748,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P749,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P750,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P751,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P752,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P753,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P754,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P755,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P756,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P757,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P758,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P759,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P760,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P761,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P762,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P763,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P764,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P765,

		Modules: &["Body", "Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P766,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P767,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P768,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P769,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P770,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P771,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P772,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P773,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P774,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P775,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P776,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P777,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P778,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P779,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P780,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P781,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P782,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P783,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P784,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P785,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P786,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P787,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P788,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P789,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P790,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P791,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P792,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P793,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P794,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P795,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P796,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P797,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P798,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P799,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P800,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P801,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P802,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P803,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P804,

		Modules: &[
			"Collector",
			"IPC",
			"Marker",
			"Mechanism",
			"Plane",
			"Provider",
			"Status",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P805,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P806,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P807,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P808,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P809,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P810,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P811,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P812,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P813,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P814,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P815,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P816,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P817,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P818,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P819,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P820,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P821,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P822,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P823,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P824,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P825,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P826,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P827,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P828,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P829,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P830,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P831,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P832,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P833,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P834,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P835,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P836,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P837,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P838,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P839,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P840,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P841,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P842,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P843,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P844,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P845,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P846,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P847,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P848,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P849,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P850,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P851,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P852,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P853,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P854,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P855,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P856,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P857,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P858,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P859,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P860,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P861,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P862,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P863,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P864,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P865,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P866,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P867,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P868,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P869,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P870,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P871,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P872,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P873,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P874,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P875,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P876,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P877,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P878,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P879,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P880,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P881,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P882,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P883,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P884,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P885,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P886,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P887,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P888,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P889,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P890,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P891,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P892,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P893,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P894,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P895,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P896,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P897,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P898,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P899,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P900,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P901,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P902,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P903,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P904,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P905,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P906,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P907,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P908,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P909,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P910,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P911,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P912,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P913,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P914,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P915,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P916,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P917,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P918,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P919,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P920,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P921,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P922,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P923,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P924,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P925,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P926,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P927,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P928,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P929,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P930,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P931,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P932,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P933,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P934,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P935,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P936,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P937,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P938,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P939,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P940,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P941,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P942,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P943,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P944,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P945,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P946,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P947,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P948,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P949,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P950,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P951,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P952,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P953,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P954,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P955,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P956,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P957,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P958,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P959,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P960,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P961,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P962,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P963,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P964,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P965,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P966,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P967,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P968,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P969,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P970,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P971,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P972,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P973,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P974,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P975,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P976,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P977,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P978,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P979,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P980,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P981,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P982,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P983,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P984,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P985,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P986,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P987,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P988,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P989,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P990,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P991,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P992,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P993,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P994,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P995,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P996,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P997,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P998,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P999,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1000,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1001,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1002,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1003,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1004,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1005,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1006,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1007,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1008,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1009,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1010,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1011,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1012,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1013,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1014,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1015,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1016,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1017,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1018,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1019,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1020,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1021,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1022,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1023,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1024,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1025,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1026,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1027,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1028,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1029,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1030,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1031,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1032,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1033,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1034,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1035,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1036,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1037,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1038,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1039,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1040,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1041,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1042,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1043,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1044,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1045,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1046,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1047,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1048,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1049,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1050,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1051,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1052,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1053,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1054,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1056,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1057,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1058,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1059,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1060,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1061,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1062,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1063,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1064,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1065,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1066,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1067,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1068,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1069,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1070,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1071,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1072,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1073,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1074,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1075,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1076,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1077,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1078,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1079,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1080,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1081,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1082,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1083,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1084,

		Modules: &[
			"Ast",
			"CSS",
			"Codegen",
			"Diagnostics",
			"Parser",
			"Semantic",
			"SourceMap",
			"Syntax",
			"Transformer",
			"Tsrs",
			"Tsrs::Ast",
			"Tsrs::Contentmapper",
			"Tsrs::Core",
			"Tsrs::Diagnostics",
			"Tsrs::Execute",
			"Tsrs::Scanner",
			"Tsrs::Vfs",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1085,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1086,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1087,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1088,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1089,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1090,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1091,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1092,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1093,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1094,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1095,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1096,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1097,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1098,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1099,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1100,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1101,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1102,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1103,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1104,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1105,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1106,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1107,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1108,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1109,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1110,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1111,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1112,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1113,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1114,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1115,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1116,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1117,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1118,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1119,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1120,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1121,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1122,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1123,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1124,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1125,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1126,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1127,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1128,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1129,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1130,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1131,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1132,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1133,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1134,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1135,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1136,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1137,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1138,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1139,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1140,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1141,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1142,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1143,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1144,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1145,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1146,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1147,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1148,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1149,

		Modules: &["Tests"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1150,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1151,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1152,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1153,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1154,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1155,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1156,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1157,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1158,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1159,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1160,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1161,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1162,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1163,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1164,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1165,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1166,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1167,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1168,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1169,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1170,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1171,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1172,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1173,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1174,

		Modules: &["Random", "UUID"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1175,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1176,

		Modules: &["Operator"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1177,

		Modules: &["Value"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1178,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P1179,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1180,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1181,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1182,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1183,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1184,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1185,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1186,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1187,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1188,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1189,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1190,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1191,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1192,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1193,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1194,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1195,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1196,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1197,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1198,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1199,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1200,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1201,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1202,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1203,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1204,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1205,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1206,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1207,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1208,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1209,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1210,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1211,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1212,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1213,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1214,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1215,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1216,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1217,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1218,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1219,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1220,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1221,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1222,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1223,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1224,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1225,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1226,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1227,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1228,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1229,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P1230,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
];
