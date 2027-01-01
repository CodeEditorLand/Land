//! # Carrier::Ontology::Migration::Modules::Common: Element/Common (domain contracts and DTOs) module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for module files owned by
//!   Element/Common (domain contracts and DTOs); each row records the file
//!   path, its inline module names and the shared namespace classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::{super::Entry::DeclarationOrigin, ModuleFileRow};

const P0: &str = "Element/Common/Configuration/Build.rs";

const P1: &str = "Element/Common/Configuration/Source/Bundle/AssetGraph.rs";

const P2: &str = "Element/Common/Configuration/Source/Bundle/Manifest/Model.rs";

const P3: &str = "Element/Common/Configuration/Source/Bundle/Manifest.rs";

const P4: &str =
	"Element/Common/Configuration/Source/Bundle/ResourceTable/Render.rs";

const P5: &str = "Element/Common/Configuration/Source/Bundle/ResourceTable.rs";

const P6: &str =
	"Element/Common/Configuration/Source/Bundle/Workbench/Entries.rs";

const P7: &str = "Element/Common/Configuration/Source/Bundle/Workbench.rs";

const P8: &str = "Element/Common/Configuration/Source/Bundle.rs";

const P9: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Allowed/Cached.rs";

const P10: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry/Allowed.rs";

const P11: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry/Capture.rs";

const P12: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Test.rs";

const P13: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Configuration.rs";

const P14: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Endpoint/Test.rs";

const P15: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Endpoint.rs";

const P16: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Rand/Test.rs";

const P17: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Rand.rs";

const P18: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Span/Test/Support.rs";

const P19: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Span/Test.rs";

const P20: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Span.rs";

const P21: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/TraceID/Test.rs";

const P22: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/TraceID.rs";

const P23: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan.rs";

const P24: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/Build/Test.rs";

const P25: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/Build.rs";

const P26: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/Parse.rs";

const P27: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/Test.rs";

const P28: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/TraceID/Test.rs";

const P29: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/TraceID.rs";

const P30: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent.rs";

const P31: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry.rs";

const P32: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/CircuitBreaker/Configuration/Test.rs";

const P33: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/CircuitBreaker/Configuration.rs";

const P34: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/CircuitBreaker.rs";

const P35: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Compact/Build.rs";

const P36: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Compact/Columns.rs";

const P37: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Compact.rs";

const P38: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Backpressure.rs";

const P39: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Cancellation.rs";

const P40: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Reconnect.rs";

const P41: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy.rs";

const P42: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Priority/Serde.rs";

const P43: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Priority.rs";

const P44: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ChannelID.rs";

const P45: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/EffectClaimRef.rs";

const P46: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/HandlerRef.rs";

const P47: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ProxyRef.rs";

const P48: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ShapeRef.rs";

const P49: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference.rs";

const P50: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Row/Channel.rs";

const P51: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Row/Entry.rs";

const P52: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Row.rs";

const P53: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Plane.rs";

const P54: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Wire.rs";

const P55: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary.rs";

const P56: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry.rs";

const P57: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup/Record/Build.rs";

const P58: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup/Record/Filter.rs";

const P59: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup/Record/Query.rs";

const P60: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup/Record.rs";

const P61: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup.rs";

const P62: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Validate.rs";

const P63: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest.rs";

const P64: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Configuration/Test.rs";

const P65: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Configuration.rs";

const P66: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Decision/Test.rs";

const P67: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Decision.rs";

const P68: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry.rs";

const P69: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Capabilities.rs";

const P70: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Code.rs";

const P71: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics/Build.rs";

const P72: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics/Read.rs";

const P73: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics/Record.rs";

const P74: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics/Test.rs";

const P75: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics.rs";

const P76: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Test.rs";

const P77: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy.rs";

const P78: &str =
	"Element/Common/Configuration/Source/Communication/Transport/Contract.rs";

const P79: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/Build.rs";

const P80: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/Read.rs";

const P81: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/Test.rs";

const P82: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/WithCircuit.rs";

const P83: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/WithRetry.rs";

const P84: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config/WithTransport.rs";

const P85: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config.rs";

const P86: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Context.rs";

const P87: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Construct.rs";

const P88: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Failure/Framing.rs";

const P89: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Failure/Transport.rs";

const P90: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Failure.rs";

const P91: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Impl.rs";

const P92: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Read.rs";

const P93: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/Test.rs";

const P94: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error/With.rs";

const P95: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error.rs";

const P96: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request/Build.rs";

const P97: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request/Check.rs";

const P98: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request/Read.rs";

const P99: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request/Test.rs";

const P100: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request/With.rs";

const P101: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request.rs";

const P102: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Build.rs";

const P103: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Check.rs";

const P104: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Error.rs";

const P105: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Read.rs";

const P106: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Test.rs";

const P107: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/With.rs";

const P108: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response.rs";

const P109: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type/Default.rs";

const P110: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type/Test.rs";

const P111: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type.rs";

const P112: &str =
	"Element/Common/Configuration/Source/Communication/Transport/Message.rs";

const P113: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/BrowserCapabilities.rs";

const P114: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Constraints.rs";

const P115: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Info.rs";

const P116: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Platform.rs";

const P117: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Requirement.rs";

const P118: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment.rs";

const P119: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry/Support/Access.rs";

const P120: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry/Support/Construct.rs";

const P121: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry/Support/Mutate.rs";

const P122: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry/Support.rs";

const P123: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry.rs";

const P124: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Admission/Test/Support.rs";

const P125: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Admission/Test.rs";

const P126: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Admission.rs";

const P127: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Build.rs";

const P128: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Rank.rs";

const P129: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Test/Support.rs";

const P130: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Test.rs";

const P131: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector.rs";

const P132: &str =
	"Element/Common/Configuration/Source/Communication/Transport/Selection.rs";

const P133: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Correlation/UUID.rs";

const P134: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Correlation.rs";

const P135: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Timestamp/System.rs";

const P136: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Timestamp.rs";

const P137: &str =
	"Element/Common/Configuration/Source/Communication/Transport/Time.rs";

const P138: &str =
	"Element/Common/Configuration/Source/Communication/Transport.rs";

const P139: &str = "Element/Common/Configuration/Source/Communication.rs";

const P140: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Account.rs";

const P141: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Session.rs";

const P142: &str =
	"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs";

const P143: &str =
	"Element/Common/Configuration/Source/Contract/Authentication.rs";

const P144: &str =
	"Element/Common/Configuration/Source/Contract/Chat/DTO/Quota.rs";

const P145: &str =
	"Element/Common/Configuration/Source/Contract/Chat/DTO/Resource.rs";

const P146: &str =
	"Element/Common/Configuration/Source/Contract/Chat/DTO/Session.rs";

const P147: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO.rs";

const P148: &str = "Element/Common/Configuration/Source/Contract/Chat.rs";

const P149: &str = "Element/Common/Configuration/Source/Contract/Command.rs";

const P150: &str =
	"Element/Common/Configuration/Source/Contract/Comments/DTO/Content.rs";

const P151: &str =
	"Element/Common/Configuration/Source/Contract/Comments/DTO/Thread.rs";

const P152: &str =
	"Element/Common/Configuration/Source/Contract/Comments/DTO.rs";

const P153: &str = "Element/Common/Configuration/Source/Contract/Comments.rs";

const P154: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO/Scope.rs";

const P155: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs";

const P156: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/Update.rs";

const P157: &str =
	"Element/Common/Configuration/Source/Contract/Configuration.rs";

const P158: &str =
	"Element/Common/Configuration/Source/Contract/Debug/DTO/Adapter.rs";

const P159: &str =
	"Element/Common/Configuration/Source/Contract/Debug/DTO/Breakpoint.rs";

const P160: &str =
	"Element/Common/Configuration/Source/Contract/Debug/DTO/Inspect.rs";

const P161: &str =
	"Element/Common/Configuration/Source/Contract/Debug/DTO/Session.rs";

const P162: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO.rs";

const P163: &str = "Element/Common/Configuration/Source/Contract/Debug.rs";

const P164: &str = "Element/Common/Configuration/Source/Contract/Decoration.rs";

const P165: &str =
	"Element/Common/Configuration/Source/Contract/Diagnostic/DTO/MarkerData.rs";

const P166: &str =
	"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs";

const P167: &str =
	"Element/Common/Configuration/Source/Contract/Diagnostic/Manager.rs";

const P168: &str = "Element/Common/Configuration/Source/Contract/Diagnostic.rs";

const P169: &str =
	"Element/Common/Configuration/Source/Contract/Document/DTO.rs";

const P170: &str = "Element/Common/Configuration/Source/Contract/Document.rs";

const P171: &str = "Element/Common/Configuration/Source/Contract/Editor.rs";

const P172: &str = "Element/Common/Configuration/Source/Contract/Service.rs";

const P173: &str = "Element/Common/Configuration/Source/Contract.rs";

const P174: &str = "Element/Common/Configuration/Source/Disable.rs";

const P175: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Policy.rs";

const P176: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Table.rs";

const P177: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Toggle.rs";

const P178: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Type.rs";

const P179: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory.rs";

const P180: &str = "Element/Common/Configuration/Source/Domain/Agent.rs";

const P181: &str =
	"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor.rs";

const P182: &str =
	"Element/Common/Configuration/Source/Domain/FeatureAvailability.rs";

const P183: &str =
	"Element/Common/Configuration/Source/Domain/LifecyclePhase.rs";

const P184: &str =
	"Element/Common/Configuration/Source/Domain/PlatformSignature/Detect.rs";

const P185: &str =
	"Element/Common/Configuration/Source/Domain/PlatformSignature/Verify.rs";

const P186: &str =
	"Element/Common/Configuration/Source/Domain/PlatformSignature.rs";

const P187: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/DebugServer/Constants.rs";

const P188: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/DebugServer/Mode.rs";

const P189: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/DebugServer/Query.rs";

const P190: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/DebugServer.rs";

const P191: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Diagnostics/Disable.rs";

const P192: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Diagnostics/Preview.rs";

const P193: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Diagnostics/Trace.rs";

const P194: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Diagnostics.rs";

const P195: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/Command.rs";

const P196: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/Mac.rs";

const P197: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/Unix.rs";

const P198: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsEnv.rs";

const P199: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsNames.rs";

const P200: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsPath.rs";

const P201: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsRows/Rows.rs";

const P202: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsRows/Table.rs";

const P203: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsRows.rs";

const P204: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsShape.rs";

const P205: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal.rs";

const P206: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Environment.rs";

const P207: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Deny.rs";

const P208: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Environment.rs";

const P209: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Path/Builtin.rs";

const P210: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Path/BuiltinScanPaths.rs";

const P211: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Path/Legacy.rs";

const P212: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Path.rs";

const P213: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Policy.rs";

const P214: &str = "Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan.rs";

const P215: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Extensions/Gallery.rs";

const P216: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Extensions/VSIX.rs";

const P217: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Extensions.rs";

const P218: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Noise/Benign.rs";

const P219: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Noise/Ignore.rs";

const P220: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Noise/OSInfo.rs";

const P221: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Noise/Scratch.rs";

const P222: &str = "Element/Common/Configuration/Source/Domain/Probe/Noise.rs";

const P223: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/Bundle.rs";

const P224: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/Root/Lookup.rs";

const P225: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/Root/Root.rs";

const P226: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/Root/Segment.rs";

const P227: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/Root.rs";

const P228: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall/Environment.rs";

const P229: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall/Query.rs";

const P230: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall/Shape.rs";

const P231: &str =
	"Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall.rs";

const P232: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths.rs";

const P233: &str = "Element/Common/Configuration/Source/Domain/Probe.rs";

const P234: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Build.rs";

const P235: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/File.rs";

const P236: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Home.rs";

const P237: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Manifest.rs";

const P238: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Product.rs";

const P239: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Runtime.rs";

const P240: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage.rs";

const P241: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Table.rs";

const P242: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/TestOutput.rs";

const P243: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout.rs";

const P244: &str = "Element/Common/Configuration/Source/Domain/Profile.rs";

const P245: &str = "Element/Common/Configuration/Source/Domain/Route/Routes.rs";

const P246: &str = "Element/Common/Configuration/Source/Domain/Route.rs";

const P247: &str = "Element/Common/Configuration/Source/Domain/RouteShell.rs";

const P248: &str = "Element/Common/Configuration/Source/Domain/TauriConfig.rs";

const P249: &str =
	"Element/Common/Configuration/Source/Domain/UpdateSignature.rs";

const P250: &str = "Element/Common/Configuration/Source/Domain.rs";

const P251: &str = "Element/Common/Configuration/Source/Endpoint.rs";

const P252: &str = "Element/Common/Configuration/Source/Library.rs";

const P253: &str = "Element/Common/Configuration/Source/NLS.rs";

const P254: &str = "Element/Common/Configuration/Source/ObjectOwnership.rs";

const P255: &str =
	"Element/Common/Configuration/Source/Provider/Registration.rs";

const P256: &str = "Element/Common/Configuration/Source/Provider.rs";

const P257: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Check.rs";

const P258: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Files.rs";

const P259: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Report/Summary.rs";

const P260: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Report.rs";

const P261: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Rule.rs";

const P262: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Scan.rs";

const P263: &str = "Element/Common/Configuration/Source/Runtime/Boundary.rs";

const P264: &str =
	"Element/Common/Configuration/Source/Runtime/Build/Define.rs";

const P265: &str =
	"Element/Common/Configuration/Source/Runtime/Build/Dev/Provider.rs";

const P266: &str =
	"Element/Common/Configuration/Source/Runtime/Build/Dev/Tracking.rs";

const P267: &str = "Element/Common/Configuration/Source/Runtime/Build/Dev.rs";

const P268: &str =
	"Element/Common/Configuration/Source/Runtime/Build/Increment.rs";

const P269: &str = "Element/Common/Configuration/Source/Runtime/Build.rs";

const P270: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Action/Once/Test.rs";

const P271: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Action/Once.rs";

const P272: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Action.rs";

const P273: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Ledger.rs";

const P274: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/RunTime.rs";

const P275: &str = "Element/Common/Configuration/Source/Runtime/Effect.rs";

const P276: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Has.rs";

const P277: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Keys.rs";

const P278: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Requires.rs";

const P279: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Values/DTO.rs";

const P280: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Values.rs";

const P281: &str = "Element/Common/Configuration/Source/Runtime/Error.rs";

const P282: &str = "Element/Common/Configuration/Source/Runtime/Export.rs";

const P283: &str = "Element/Common/Configuration/Source/Runtime/Home.rs";

const P284: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity/Build.rs";

const P285: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity/Classify.rs";

const P286: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity/Kind.rs";

const P287: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity/Validate.rs";

const P288: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity.rs";

const P289: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Path/Build.rs";

const P290: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Path/Extract.rs";

const P291: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Path/Roots.rs";

const P292: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Path.rs";

const P293: &str = "Element/Common/Configuration/Source/Runtime/Surface.rs";

const P294: &str = "Element/Common/Configuration/Source/Runtime/Utility.rs";

const P295: &str = "Element/Common/Configuration/Source/Runtime.rs";

const P296: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/InputBox.rs";

const P297: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/QuickDiff.rs";

const P298: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs";

const P299: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement.rs";

const P300: &str =
	"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs";

const P301: &str =
	"Element/Common/Configuration/Source/Services/Project/Storage.rs";

const P302: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Execution.rs";

const P303: &str =
	"Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option.rs";

const P304: &str =
	"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs";

const P305: &str =
	"Element/Common/Configuration/Source/Services/Project/Tasks.rs";

const P306: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/FileEvent.rs";

const P307: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder.rs";

const P308: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match.rs";

const P309: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/FileSearch.rs";

const P310: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/Shared.rs";

const P311: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearch.rs";

const P312: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search.rs";

const P313: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff.rs";

const P314: &str =
	"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs";

const P315: &str =
	"Element/Common/Configuration/Source/Services/Project/Workspace/Effects.rs";

const P316: &str =
	"Element/Common/Configuration/Source/Services/Project/Workspace/Queries.rs";

const P317: &str =
	"Element/Common/Configuration/Source/Services/Project/Workspace.rs";

const P318: &str = "Element/Common/Configuration/Source/Services/Project.rs";

const P319: &str =
	"Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item.rs";

const P320: &str =
	"Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Run.rs";

const P321: &str =
	"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs";

const P322: &str =
	"Element/Common/Configuration/Source/Services/Quality/Testing.rs";

const P323: &str = "Element/Common/Configuration/Source/Services/Quality.rs";

const P324: &str =
	"Element/Common/Configuration/Source/Services/Surface/StatusBar.rs";

const P325: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration/DTO.rs";

const P326: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration.rs";

const P327: &str =
	"Element/Common/Configuration/Source/Services/Surface/Terminal.rs";

const P328: &str =
	"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs";

const P329: &str =
	"Element/Common/Configuration/Source/Services/Surface/TreeView.rs";

const P330: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/Dialogs.rs";

const P331: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/InputBox.rs";

const P332: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/Prompts.rs";

const P333: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/QuickPick.rs";

const P334: &str =
	"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs";

const P335: &str =
	"Element/Common/Configuration/Source/Services/Surface/UserInterface.rs";

const P336: &str =
	"Element/Common/Configuration/Source/Services/Surface/Webview.rs";

const P337: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO/Editor.rs";

const P338: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO/Link.rs";

const P339: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Session.rs";

const P340: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO/Share.rs";

const P341: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/State/WindowStateSnapshot.rs";

const P342: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO/State.rs";

const P343: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO/Tab.rs";

const P344: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs";

const P345: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window.rs";

const P346: &str = "Element/Common/Configuration/Source/Services/Surface.rs";

const P347: &str = "Element/Common/Configuration/Source/Services.rs";

const P348: &str = "Element/Common/Configuration/Source/Terminal.rs";

const P349: &str = "Element/Common/Configuration/Source/URI/Scheme.rs";

const P350: &str = "Element/Common/Configuration/Source/URI.rs";

const P351: &str = "Element/Common/Configuration/Source/Value/Converter.rs";

const P352: &str = "Element/Common/Configuration/Source/Value.rs";

const P353: &str = "Element/Common/Configuration/Source/Vocabulary/View.rs";

const P354: &str = "Element/Common/Configuration/Source/Vocabulary.rs";

const P355: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Stat.rs";

const P356: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Record/Build.rs";

const P357: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Record/Impl.rs";

const P358: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Record/Read.rs";

const P359: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Record.rs";

const P360: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Test.rs";

const P361: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits.rs";

const P362: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type.rs";

const P363: &str =
	"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs";

const P364: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Watcher/EventKind.rs";

const P365: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Watcher.rs";

const P366: &str =
	"Element/Common/Configuration/Source/Workbench/FileSystem/Contract.rs";

const P367: &str =
	"Element/Common/Configuration/Source/Workbench/FileSystem/Read.rs";

const P368: &str =
	"Element/Common/Configuration/Source/Workbench/FileSystem/Write.rs";

const P369: &str =
	"Element/Common/Configuration/Source/Workbench/FileSystem.rs";

const P370: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority.rs";

const P371: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route.rs";

const P372: &str = "Element/Common/Configuration/Source/Workbench/IPC/Channel/Test/Contract.rs";

const P376: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Test.rs";

const P377: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs";

const P379: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/DTO/HealthStatus.rs";

const P380: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/DTO/MessageType.rs";

const P381: &str = "Element/Common/Configuration/Source/Workbench/IPC/DTO.rs";

const P382: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Effect.rs";

const P383: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Origin.rs";

const P384: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Protocol.rs";

const P385: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs";

const P389: &str = "Element/Common/Configuration/Source/Workbench/IPC.rs";

const P390: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Completion.rs";

const P391: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Completion.rs";

const P392: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/CompletionContext.rs";

const P393: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Language.rs";

const P394: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/LanguageStatusItem.rs";

const P395: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Position.rs";

const P396: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs";

const P397: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Span.rs";

const P398: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/SyntaxHighlighting.rs";

const P399: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs";

const P400: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract.rs";

const P401: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageFeature/Edit.rs";

const P402: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageFeature/Format.rs";

const P403: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Hierarchy.rs";

const P404: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageFeature/Provider.rs";

const P405: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageFeature.rs";

const P406: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat.rs";

const P407: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool.rs";

const P408: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs";

const P409: &str =
	"Element/Common/Configuration/Source/Workbench/LanguageModel.rs";

const P410: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs";

const P411: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/Language.rs";

const P412: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/Resolver.rs";

const P413: &str =
	"Element/Common/Configuration/Source/Workbench/Localization.rs";

const P414: &str =
	"Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell.rs";

const P415: &str =
	"Element/Common/Configuration/Source/Workbench/Notebook/DTO/Document.rs";

const P416: &str =
	"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs";

const P417: &str = "Element/Common/Configuration/Source/Workbench/Notebook.rs";

const P418: &str = "Element/Common/Configuration/Source/Workbench/Output.rs";

const P419: &str =
	"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs";

const P420: &str = "Element/Common/Configuration/Source/Workbench/Progress.rs";

const P421: &str = "Element/Common/Configuration/Source/Workbench/Secret.rs";

const P422: &str = "Element/Common/Configuration/Source/Workbench.rs";

const P423: &str = "Element/Common/Test/Boundary.rs";

const P424: &str = "Element/Common/Test/IPCVocabulary.rs";

const P425: &str = "Element/Common/Test/Surface.rs";

const P426: &str = "Element/Common/Test/TransportManifest/Catalog.rs";

const P427: &str = "Element/Common/Test/TransportManifest/Channel.rs";

const P428: &str = "Element/Common/Test/TransportManifest/Compact.rs";

const P429: &str = "Element/Common/Test/TransportManifest/Entry.rs";

const P430: &str = "Element/Common/Test/TransportManifest/Support.rs";

const P431: &str = "Element/Common/Test/TransportManifest/Validate.rs";

const P432: &str = "Element/Common/Test/TransportManifest/Wire.rs";

const P433: &str = "Element/Common/Test/TransportManifest.rs";

const P434: &str = "Element/Common/Test/TypeSystem.rs";

const P435: &str = "Element/Common/Test/Wire/Acronym.rs";

const P436: &str = "Element/Common/Test/Wire/Notification.rs";

const P437: &str = "Element/Common/Test/Wire/Session.rs";

const P438: &str = "Element/Common/Test/Wire/SourceControl.rs";

const P439: &str = "Element/Common/Test/Wire/Support.rs";

const P440: &str = "Element/Common/Test/Wire.rs";

const P441: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO/Target.rs";

const P442: &str = "Element/Common/Configuration/Source/Knowledge.rs";

const P443: &str = "Element/Common/Configuration/Source/Runtime/Environment.rs";

pub static FILES: &[ModuleFileRow::Struct] = &[
	ModuleFileRow::Struct {
		Path: P0,

		Modules: &[],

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

		Modules: &["Runtime"],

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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P19,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P28,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P50,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P51,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P52,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P53,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P54,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P55,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P56,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P57,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P58,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P59,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P60,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P61,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P62,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P63,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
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

		Modules: &[],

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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P77,

		Modules: &[],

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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P103,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P104,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P105,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P108,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P109,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P112,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P113,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P114,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P115,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P116,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P117,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P118,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P119,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P120,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P121,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P122,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P123,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P124,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P125,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P130,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P152,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P153,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P154,

		Modules: &["Mapping", "Mapping::Internal", "Mapping::Test"],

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

		Modules: &[],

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

		Modules: &["Test"],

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

		Modules: &[],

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

		Modules: &[],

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
		Path: P173,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P174,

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

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P182,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P183,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P184,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P185,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P186,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P187,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P188,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P189,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P190,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P191,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P192,

		Modules: &[],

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

		Modules: &[],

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

		Modules: &[],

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

		Modules: &["Test"],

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

		Modules: &[],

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

		Modules: &[
			"BuiltinExtensionCacheDirectory",
			"GeneratedAliasesFile",
			"GeneratedContributionGraphCertificate",
			"GeneratedDirectory",
			"GeneratedKnowledgeDCEDirectory",
			"GeneratedOwnershipFile",
			"GeneratedPairingsFile",
			"GeneratedPlatformFreezeCertificate",
			"GeneratedProfileDescriptorsFile",
			"GeneratedProfilesDirectory",
			"StoreFile",
			"TargetDirectory",
		],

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

		Modules: &["DataDirectory"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P237,

		Modules: &[
			"CargoManifest",
			"PackageManifest",
			"ProductManifest",
			"TauriConfiguration",
		],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P238,

		Modules: &["DataFolderName"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P239,

		Modules: &["LogsDirectory"],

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

		Modules: &[
			"TargetTempDirectory",
			"TestBuildCertificateFile",
			"VerifyManifestFile",
		],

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

		Modules: &["PolicyKind"],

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

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P256,

		Modules: &[],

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

		Modules: &[],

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

		Origin: DeclarationOrigin::Enum::Test,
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

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P274,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P275,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P276,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P277,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P278,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P279,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P280,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P281,

		Modules: &["Common", "Common::Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P282,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P285,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P286,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P287,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P288,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P289,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P290,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P291,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P292,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P293,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P294,

		Modules: &["URLSerializationHelper"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P295,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P296,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P297,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P298,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P299,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P300,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P301,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P302,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P303,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P304,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P305,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P306,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P307,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P308,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P309,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P310,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P311,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P312,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P313,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P314,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P315,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P316,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P317,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P318,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Modules: &[],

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

		Origin: DeclarationOrigin::Enum::Authored,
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

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P332,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P333,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P334,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P335,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P336,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P337,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P338,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P339,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Modules: &[],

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

		Modules: &["Test"],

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

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P354,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P355,

		Modules: &["Mapping", "Mapping::Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P356,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P357,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P358,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P359,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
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

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P362,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P363,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P364,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P365,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P366,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P367,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P368,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P369,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P370,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P371,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P372,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P376,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P377,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P379,

		Modules: &["SeverityLevel"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P380,

		Modules: &["MessagePriority"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P381,

		Modules: &["Target", "Target::Test"],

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

		Modules: &["Test"],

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
		Path: P389,

		Modules: &[],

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

		Modules: &["TriggerKind"],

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

		Modules: &["Coordinate", "Coordinate::Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P396,

		Modules: &["Test"],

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

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P402,

		Modules: &[],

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

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P405,

		Modules: &[],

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

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P411,

		Modules: &["Test"],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Authored,
	},
	ModuleFileRow::Struct {
		Path: P412,

		Modules: &["Test"],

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

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P424,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P425,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P426,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P427,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P428,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P429,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P430,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P431,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P432,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P433,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P434,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P435,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P436,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P437,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P438,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P439,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
	},
	ModuleFileRow::Struct {
		Path: P440,

		Modules: &[],

		Classification: "NamespaceModule",

		NewPath: None,

		Origin: DeclarationOrigin::Enum::Test,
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
];
