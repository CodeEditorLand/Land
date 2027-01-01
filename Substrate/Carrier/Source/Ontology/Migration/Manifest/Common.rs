//! # Carrier::Ontology::Migration::Manifest::Common: Element/Common (domain contracts and DTOs) declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Common (domain contracts and DTOs).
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
	"Element/Common/Configuration/Source/Bundle/AssetGraph/Model.rs";

const P1: &str =
	"Element/Common/Configuration/Source/Bundle/Manifest/Model/File.rs";

const P2: &str =
	"Element/Common/Configuration/Source/Bundle/ResourceTable/Collect.rs";

const P3: &str =
	"Element/Common/Configuration/Source/Bundle/ResourceTable/Materialize.rs";

const P4: &str =
	"Element/Common/Configuration/Source/Bundle/ResourceTable/Model.rs";

const P5: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Configuration.rs";

const P6: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Endpoint/Scheme.rs";

const P7: &str = "Element/Common/Configuration/Source/Communication/Telemetry/EmitOTLPSpan/Endpoint.rs";

const P8: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs";

const P9: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry/Tier.rs";

const P10: &str = "Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/Decoded.rs";

const P11: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/CircuitBreaker/Configuration.rs";

const P12: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/CircuitBreaker.rs";

const P13: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Compact/Columns/Channel.rs";

const P14: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Compact/Columns/Entry.rs";

const P15: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Backpressure.rs";

const P16: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Cancellation.rs";

const P17: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Policy/Reconnect.rs";

const P18: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ChannelID.rs";

const P19: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/EffectClaimRef.rs";

const P20: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/HandlerRef.rs";

const P21: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ProxyRef.rs";

const P22: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Reference/ShapeRef.rs";

const P23: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Row/Channel.rs";

const P24: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Row/Entry.rs";

const P25: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/BackpressureMode.rs";

const P26: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/ChannelKind.rs";

const P27: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Direction.rs";

const P28: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Kind.rs";

const P29: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Plane.rs";

const P30: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/ShapeSource.rs";

const P31: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry/Vocabulary/Wire.rs";

const P32: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Lookup/Record.rs";

const P33: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Configuration.rs";

const P34: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Decision/Commit.rs";

const P35: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Decision/Effect.rs";

const P36: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry/Decision.rs";

const P37: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Retry.rs";

const P38: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Breaker.rs";

const P39: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Capabilities.rs";

const P40: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Code.rs";

const P41: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy/Metrics.rs";

const P42: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Strategy.rs";

const P43: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Config.rs";

const P44: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Context.rs";

const P45: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Error.rs";

const P46: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Request.rs";

const P47: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response/Error.rs";

const P48: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Response.rs";

const P49: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type/Default.rs";

const P50: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type/Detector.rs";

const P51: &str = "Element/Common/Configuration/Source/Communication/Transport/Message/Type.rs";

const P52: &str =
	"Element/Common/Configuration/Source/Communication/Transport/Policy.rs";

const P53: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/BrowserCapabilities.rs";

const P54: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Constraints.rs";

const P55: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Info.rs";

const P56: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/PerformanceLevel.rs";

const P57: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Platform.rs";

const P58: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/ReliabilityLevel.rs";

const P59: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Environment/Requirement.rs";

const P60: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Registry.rs";

const P61: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector/Admission.rs";

const P62: &str = "Element/Common/Configuration/Source/Communication/Transport/Selection/Selector.rs";

const P63: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Correlation/Generator.rs";

const P64: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Correlation/UUID.rs";

const P65: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Correlation.rs";

const P66: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Timestamp/Generator.rs";

const P67: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Timestamp/System.rs";

const P68: &str = "Element/Common/Configuration/Source/Communication/Transport/Time/Timestamp.rs";

const P69: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Account/AuthenticationAccount.rs";

const P70: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Account/AuthenticationProviderOptions.rs";

const P71: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Session/AuthenticationSession.rs";

const P72: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Session/AuthenticationSessionChangeEvent.rs";

const P73: &str = "Element/Common/Configuration/Source/Contract/Authentication/DTO/Session/AuthenticationSessionOptions.rs";

const P74: &str =
	"Element/Common/Configuration/Source/Contract/Authentication.rs";

const P75: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/ChatMappedEditsRequest.rs";

const P76: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/ChatMappedEditsResult.rs";

const P77: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/ChatQuotaSnapshot.rs";

const P78: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/ChatQuotaSnapshots.rs";

const P79: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/ChatRateLimitSnapshot.rs";

const P80: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Quota/RemoteAgentHost.rs";

const P81: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatCustomAgent.rs";

const P82: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatHook.rs";

const P83: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatInstruction.rs";

const P84: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatPlugin.rs";

const P85: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatResource.rs";

const P86: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatSkill.rs";

const P87: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatSlashCommand.rs";

const P88: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Resource/ChatStatusItem.rs";

const P89: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatCopyKind.rs";

const P90: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatDebugEvent.rs";

const P91: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatParticipant.rs";

const P92: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatRequest.rs";

const P93: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatResponse.rs";

const P94: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatSession.rs";

const P95: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatSessionItem.rs";

const P96: &str = "Element/Common/Configuration/Source/Contract/Chat/DTO/Session/ChatSessionStatus.rs";

const P97: &str =
	"Element/Common/Configuration/Source/Contract/Command/Executor.rs";

const P98: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Content/Comment.rs";

const P99: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Content/CommentAuthorInformation.rs";

const P100: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentMode.rs";

const P101: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThread.rs";

const P102: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThreadApplicability.rs";

const P103: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThreadChangeEvent.rs";

const P104: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThreadCollapsibleState.rs";

const P105: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThreadState.rs";

const P106: &str = "Element/Common/Configuration/Source/Contract/Comments/DTO/Thread/CommentThreadUpdate.rs";

const P107: &str = "Element/Common/Configuration/Source/Contract/Comments.rs";

const P108: &str = "Element/Common/Configuration/Source/Contract/Configuration/DTO/Initialization.rs";

const P109: &str = "Element/Common/Configuration/Source/Contract/Configuration/DTO/InspectResult.rs";

const P110: &str = "Element/Common/Configuration/Source/Contract/Configuration/DTO/Overrides.rs";

const P111: &str = "Element/Common/Configuration/Source/Contract/Configuration/DTO/ProviderScope.rs";

const P112: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO/Scope.rs";

const P113: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO/Update.rs";

const P114: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/Inspector.rs";

const P115: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/Provider.rs";

const P116: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/Update/Test.rs";

const P117: &str =
	"Element/Common/Configuration/Source/Contract/CustomEditor.rs";

const P118: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Adapter/DebugAdapterDescriptor.rs";

const P119: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Adapter/DebugAdapterExecutable.rs";

const P120: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Adapter/DebugAdapterNamedPipeServer.rs";

const P121: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Adapter/DebugAdapterServer.rs";

const P122: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Breakpoint/Breakpoint.rs";

const P123: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Breakpoint/BreakpointEntry.rs";

const P124: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Breakpoint/FunctionBreakpoint.rs";

const P125: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Breakpoint/SourceBreakpoint.rs";

const P126: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Inspect/DebugScope.rs";

const P127: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Inspect/DebugStackFrame.rs";

const P128: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Inspect/DebugThread.rs";

const P129: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Inspect/DebugVariable.rs";

const P130: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Session/DebugConfigurationProviderTriggerKind.rs";

const P131: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Session/DebugConsoleMessage.rs";

const P132: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Session/DebugSession.rs";

const P133: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Session/DebugSessionCustomEvent.rs";

const P134: &str = "Element/Common/Configuration/Source/Contract/Debug/DTO/Session/DebugSessionOptions.rs";

const P135: &str = "Element/Common/Configuration/Source/Contract/Debug.rs";

const P136: &str =
	"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs";

const P137: &str = "Element/Common/Configuration/Source/Contract/Decoration.rs";

const P138: &str = "Element/Common/Configuration/Source/Contract/Diagnostic/DTO/DiagnosticChangeEvent.rs";

const P139: &str = "Element/Common/Configuration/Source/Contract/Diagnostic/DTO/DiagnosticCollection.rs";

const P140: &str =
	"Element/Common/Configuration/Source/Contract/Diagnostic/DTO/MarkerData.rs";

const P141: &str = "Element/Common/Configuration/Source/Contract/Diagnostic/DTO/MarkerSeverity.rs";

const P142: &str =
	"Element/Common/Configuration/Source/Contract/Diagnostic/Manager.rs";

const P143: &str = "Element/Common/Configuration/Source/Contract/Document/DTO/ModelContentChange.rs";

const P144: &str = "Element/Common/Configuration/Source/Contract/Document/DTO/TextDocumentInfo.rs";

const P145: &str =
	"Element/Common/Configuration/Source/Contract/Document/Provider.rs";

const P146: &str =
	"Element/Common/Configuration/Source/Contract/ExtensionManagement.rs";

const P147: &str = "Element/Common/Configuration/Source/Disable/Policy.rs";

const P148: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Type/Extra.rs";

const P149: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Type/Row.rs";

const P150: &str =
	"Element/Common/Configuration/Source/Domain/Agent/Directory/Type/Rule.rs";

const P151: &str = "Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Schema.rs";

const P152: &str = "Element/Common/Configuration/Source/Domain/FeatureAvailability/Availability.rs";

const P153: &str =
	"Element/Common/Configuration/Source/Domain/FeatureAvailability/Resolve.rs";

const P154: &str = "Element/Common/Configuration/Source/Domain/FeatureAvailability/SelectProfile.rs";

const P155: &str =
	"Element/Common/Configuration/Source/Domain/LifecyclePhase/Row.rs";

const P156: &str =
	"Element/Common/Configuration/Source/Domain/PlatformSignature/Graph.rs";

const P157: &str =
	"Element/Common/Configuration/Source/Domain/PlatformSignature/Kind.rs";

const P158: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/DebugServer/Mode.rs";

const P159: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsShape/WindowsRoot.rs";

const P160: &str = "Element/Common/Configuration/Source/Domain/Probe/Environment/Terminal/WindowsShape/WindowsShell.rs";

const P161: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall/Shape/Kind.rs";

const P162: &str = "Element/Common/Configuration/Source/Domain/Probe/Paths/ToolInstall/Shape/Root.rs";

const P163: &str =
	"Element/Common/Configuration/Source/Domain/Profile/Layout/Row.rs";

const P164: &str = "Element/Common/Configuration/Source/Domain/Route/Routes.rs";

const P165: &str =
	"Element/Common/Configuration/Source/Domain/RouteShell/Row.rs";

const P166: &str =
	"Element/Common/Configuration/Source/Domain/TauriConfig/Row.rs";

const P167: &str =
	"Element/Common/Configuration/Source/Domain/UpdateSignature/Graph.rs";

const P168: &str =
	"Element/Common/Configuration/Source/EffectSmol/Function/Sleep.ts";

const P169: &str =
	"Element/Common/Configuration/Source/EffectSmol/Function/Timeout.ts";

const P170: &str =
	"Element/Common/Configuration/Source/EffectSmol/Type/Async.ts";

const P171: &str =
	"Element/Common/Configuration/Source/EffectSmol/Type/AsyncErr.ts";

const P172: &str =
	"Element/Common/Configuration/Source/EffectSmol/Type/AsyncOk.ts";

const P173: &str = "Element/Common/Configuration/Source/EffectSmol.ts";

const P174: &str = "Element/Common/Configuration/Source/Endpoint/Error.rs";

const P175: &str = "Element/Common/Configuration/Source/Endpoint/Row.rs";

const P176: &str =
	"Element/Common/Configuration/Source/Errors/Type/NotFoundError.ts";

const P177: &str =
	"Element/Common/Configuration/Source/Errors/Type/StateLockPoisoned.ts";

const P178: &str = "Element/Common/Configuration/Source/Errors/Type/Tagged.ts";

const P179: &str =
	"Element/Common/Configuration/Source/Errors/Type/TimeoutError.ts";

const P180: &str =
	"Element/Common/Configuration/Source/Errors/Type/UnhandledError.ts";

const P181: &str =
	"Element/Common/Configuration/Source/ObjectOwnership/Disposal.rs";

const P182: &str =
	"Element/Common/Configuration/Source/ObjectOwnership/Family.rs";

const P183: &str =
	"Element/Common/Configuration/Source/ObjectOwnership/IDShape.rs";

const P184: &str =
	"Element/Common/Configuration/Source/ObjectOwnership/OwnerRole.rs";

const P185: &str =
	"Element/Common/Configuration/Source/ObjectOwnership/Registration.rs";

const P186: &str = "Element/Common/Configuration/Source/ObjectOwnership/Row.rs";

const P187: &str =
	"Element/Common/Configuration/Source/Provider/Registration.rs";

const P188: &str =
	"Element/Common/Configuration/Source/PubSub/Interface/PubSub.ts";

const P189: &str = "Element/Common/Configuration/Source/Ref/Interface/Ref.ts";

const P190: &str =
	"Element/Common/Configuration/Source/Runtime/Boundary/Report/Summary.rs";

const P191: &str = "Element/Common/Configuration/Source/Runtime/DTO.rs";

const P192: &str = "Element/Common/Configuration/Source/Runtime/Effect/Action/Once/Test/ConsumesItsPayload.rs";

const P193: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Action/Once.rs";

const P194: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Action.rs";

const P195: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/Ledger.rs";

const P196: &str =
	"Element/Common/Configuration/Source/Runtime/Effect/RunTime.rs";

const P197: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Has.rs";

const P198: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Requires.rs";

const P199: &str = "Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/LogLevel.rs";

const P200: &str = "Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/TelemetryConfiguration.rs";

const P201: &str = "Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/UIKind.rs";

const P202: &str =
	"Element/Common/Configuration/Source/Runtime/Environment/Values.rs";

const P203: &str = "Element/Common/Configuration/Source/Runtime/Environment.rs";

const P204: &str = "Element/Common/Configuration/Source/Runtime/Error.rs";

const P205: &str =
	"Element/Common/Configuration/Source/Runtime/Surface/Identity/Kind.rs";

const P206: &str =
	"Element/Common/Configuration/Source/ServiceContainer/Interface/Layer.ts";

const P207: &str = "Element/Common/Configuration/Source/ServiceContainer/Interface/ServiceContainer.ts";

const P208: &str =
	"Element/Common/Configuration/Source/ServiceContainer/Type/Entry.ts";

const P209: &str = "Element/Common/Configuration/Source/ServiceContainer/Type/ServiceFactory.ts";

const P210: &str =
	"Element/Common/Configuration/Source/ServiceContainer/Type/ServiceToken.ts";

const P211: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/Create.rs";

const P212: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/Group.rs";

const P213: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/GroupUpdate.rs";

const P214: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/InputBox.rs";

const P215: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/Provider.rs";

const P216: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/QuickDiff/QuickDiffProvider.rs";

const P217: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/QuickDiff/QuickDiffState.rs";

const P218: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/Resource.rs";

const P219: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO/Update.rs";

const P220: &str = "Element/Common/Configuration/Source/Services/Project/SourceControlManagement/Provider.rs";

const P221: &str = "Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs";

const P222: &str = "Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs";

const P223: &str =
	"Element/Common/Configuration/Source/Services/Project/Storage/Provider.rs";

const P224: &str =
	"Element/Common/Configuration/Source/Services/Project/Synchronization.rs";

const P225: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Execution/Task.rs";

const P226: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Execution/TaskExecution.rs";

const P227: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Execution/TaskProcess.rs";

const P228: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option/TaskPanelKind.rs";

const P229: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option/TaskPresentationOptions.rs";

const P230: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option/TaskRevealKind.rs";

const P231: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option/TaskRunOn.rs";

const P232: &str = "Element/Common/Configuration/Source/Services/Project/Tasks/DTO/Option/TaskScope.rs";

const P233: &str =
	"Element/Common/Configuration/Source/Services/Project/Tasks.rs";

const P234: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/FileEvent/FileCreateEvent.rs";

const P235: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/FileEvent/FileDeleteEvent.rs";

const P236: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/FileEvent/FileRenameEvent.rs";

const P237: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/FileEvent/FileRenamePair.rs";

const P238: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder/RemoteExecServer.rs";

const P239: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder/WorkspaceEditUndoStep.rs";

const P240: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder/WorkspaceFolder.rs";

const P241: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder/WorkspaceFolderRef.rs";

const P242: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Folder/WorkspaceFoldersChangeEvent.rs";

const P243: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match/CaptureGroup.rs";

const P244: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match/ColumnRange.rs";

const P245: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match/FileMatch.rs";

const P246: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match/TextMatch.rs";

const P247: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Match/TextSearchRequestOptions.rs";

const P248: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/ExcludeSettingOptions.rs";

const P249: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/FileSearchOptions.rs";

const P250: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/FileSearchQuery.rs";

const P251: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/FindFiles2Options.rs";

const P252: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/SearchOptions.rs";

const P253: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearchComplete.rs";

const P254: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearchOptions.rs";

const P255: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearchPreviewOptions.rs";

const P256: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearchQuery.rs";

const P257: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/Search/TextSearchResult.rs";

const P258: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffChange.rs";

const P259: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffComplete.rs";

const P260: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffInnerChange.rs";

const P261: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffMove.rs";

const P262: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffOptions.rs";

const P263: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/DTO/TextDiff/TextDiffResponse.rs";

const P264: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/EditApplier.rs";

const P265: &str = "Element/Common/Configuration/Source/Services/Project/Workspace/Provider.rs";

const P266: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestCoverageCount.rs";

const P267: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestItem.rs";

const P268: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestMessage.rs";

const P269: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestMessageStackFrame.rs";

const P270: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestResultState.rs";

const P271: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestRunProfileKind.rs";

const P272: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Item/TestRunRequest.rs";

const P273: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Run/TestResult.rs";

const P274: &str = "Element/Common/Configuration/Source/Services/Quality/Testing/DTO/Run/TestRun.rs";

const P275: &str =
	"Element/Common/Configuration/Source/Services/Quality/Testing.rs";

const P276: &str =
	"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs";

const P277: &str = "Element/Common/Configuration/Source/Services/Surface/StatusBar/Provider.rs";

const P278: &str =
	"Element/Common/Configuration/Source/Services/Surface/Terminal/Provider.rs";

const P279: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration/DTO/ShellExecution.rs";

const P280: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration/DTO/ShellIntegration.rs";

const P281: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration/DTO/TerminalShellType.rs";

const P282: &str = "Element/Common/Configuration/Source/Services/Surface/Terminal/ShellIntegration.rs";

const P283: &str =
	"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO/Item.rs";

const P284: &str = "Element/Common/Configuration/Source/Services/Surface/TreeView/DTO/Options.rs";

const P285: &str =
	"Element/Common/Configuration/Source/Services/Surface/TreeView/Provider.rs";

const P286: &str =
	"Element/Common/Configuration/Source/Services/Surface/URIHandler.rs";

const P287: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/Dialog.rs";

const P288: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/FileFilter.rs";

const P289: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/InputBox.rs";

const P290: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/Message.rs";

const P291: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/OpenDialog.rs";

const P292: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/QuickPick.rs";

const P293: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/QuickPickItem.rs";

const P294: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/SaveDialog.rs";

const P295: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO/Severity.rs";

const P296: &str = "Element/Common/Configuration/Source/Services/Surface/UserInterface/Provider.rs";

const P297: &str =
	"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs";

const P298: &str =
	"Element/Common/Configuration/Source/Services/Surface/Webview/Provider.rs";

const P299: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Editor/TextEditor.rs";

const P300: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Editor/TextEditorRevealType.rs";

const P301: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Editor/TextEditorSelectionChangeKind.rs";

const P302: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Link/LinkPresentationChanges.rs";

const P303: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Link/LinkPresentationData.rs";

const P304: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Link/LinkPresentationRule.rs";

const P305: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Link/LinkPresentationStatus.rs";

const P306: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Session/BrowserTab.rs";

const P307: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Session/InputBoxSession.rs";

const P308: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Session/QuickPickSession.rs";

const P309: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Share/ProfileContentHandler.rs";

const P310: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Share/ShareableItem.rs";

const P311: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Share/ShareProvider.rs";

const P312: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/State/ColorTheme.rs";

const P313: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/State/ColorThemeKind.rs";

const P314: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/State/WindowState.rs";

const P315: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/State/WindowStateSnapshot.rs";

const P316: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Tab/Tab.rs";

const P317: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Tab/TabGroup.rs";

const P318: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Tab/TabGroups.rs";

const P319: &str = "Element/Common/Configuration/Source/Services/Surface/Window/DTO/Tab/TabInputKind.rs";

const P320: &str =
	"Element/Common/Configuration/Source/Services/Surface/Window.rs";

const P321: &str =
	"Element/Common/Configuration/Source/Terminal/DefaultStep.rs";

const P322: &str =
	"Element/Common/Configuration/Source/Terminal/Environment.rs";

const P323: &str = "Element/Common/Configuration/Source/Terminal/OSC.rs";

const P324: &str =
	"Element/Common/Configuration/Source/Terminal/Persistence.rs";

const P325: &str = "Element/Common/Configuration/Source/Terminal/Platform.rs";

const P326: &str = "Element/Common/Configuration/Source/Terminal/Profile.rs";

const P327: &str = "Element/Common/Configuration/Source/Terminal/PTY.rs";

const P328: &str = "Element/Common/Configuration/Source/Terminal/Resolve.rs";

const P329: &str = "Element/Common/Configuration/Source/Terminal/Shell.rs";

const P330: &str = "Element/Common/Configuration/Source/Terminal/Test.rs";

const P331: &str = "Element/Common/Configuration/Source/Terminal/Validate.rs";

const P332: &str =
	"Element/Common/Configuration/Source/URI/Scheme/Capability.rs";

const P333: &str = "Element/Common/Configuration/Source/URI/Scheme/Error.rs";

const P334: &str = "Element/Common/Configuration/Source/URI/Scheme/Resolve.rs";

const P335: &str = "Element/Common/Configuration/Source/URI/Scheme/Row.rs";

const P336: &str =
	"Element/Common/Configuration/Source/Value/Converter/Field.rs";

const P337: &str =
	"Element/Common/Configuration/Source/Value/Converter/Kind.rs";

const P338: &str = "Element/Common/Configuration/Source/Value/Converter/Row.rs";

const P339: &str =
	"Element/Common/Configuration/Source/Value/Converter/Transform.rs";

const P340: &str = "Element/Common/Configuration/Source/Vocabulary/Entry.rs";

const P341: &str = "Element/Common/Configuration/Source/Vocabulary/View.rs";

const P342: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Stat.rs";

const P343: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type/Bits/Record.rs";

const P344: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO/Type.rs";

const P345: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Provider.rs";

const P346: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Reader.rs";

const P347: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Watcher/Event.rs";

const P348: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Watcher/EventKind.rs";

const P349: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Watcher.rs";

const P350: &str = "Element/Common/Configuration/Source/Workbench/FileSystem/Contract/Writer.rs";

const P351: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority.rs";

const P352: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/DTO/HealthStatus.rs";

const P353: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/DTO/MessageType.rs";

const P354: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Origin.rs";

const P355: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Provider.rs";

const P359: &str =
	"Element/Common/Configuration/Source/Workbench/Keybinding.rs";

const P360: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/CompletionContext.rs";

const P361: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/CompletionItem.rs";

const P362: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/CompletionList.rs";

const P363: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/HoverResult.rs";

const P364: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/LanguageStatusItem/LanguageStatusSeverity.rs";

const P365: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/LanguageStatusItem.rs";

const P366: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Location.rs";

const P367: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/MarkdownString.rs";

const P368: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Position.rs";

const P369: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs";

const P370: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/Range.rs";

const P371: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/SyntaxHighlighting/SyntaxHighlightingTokenFontStyle.rs";

const P372: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/SyntaxHighlighting/Token.rs";

const P373: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/SyntaxHighlighting.rs";

const P374: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/TextEdit.rs";

const P375: &str = "Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/Registry.rs";

const P376: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat/LanguageModelChatMessage.rs";

const P377: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat/LanguageModelChatMessageRole.rs";

const P378: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat/LanguageModelChatTool.rs";

const P379: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat/LanguageModelToolCall.rs";

const P380: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Chat/LanguageModelToolResult.rs";

const P381: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool/LanguageModelProxy.rs";

const P382: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool/LanguageModelToolDefinition.rs";

const P383: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool/LanguageModelToolInformation.rs";

const P384: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool/MCPHTTPServerDefinition.rs";

const P385: &str = "Element/Common/Configuration/Source/Workbench/LanguageModel/DTO/Tool/MCPStdioServerDefinition.rs";

const P386: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/DTO/Bundle.rs";

const P387: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/DTO/Locale.rs";

const P388: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/Language.rs";

const P389: &str =
	"Element/Common/Configuration/Source/Workbench/Localization/Resolver.rs";

const P390: &str =
	"Element/Common/Configuration/Source/Workbench/Localization.rs";

const P391: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCell.rs";

const P392: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCellData.rs";

const P393: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCellExecutionState.rs";

const P394: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCellKind.rs";

const P395: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCellOutput.rs";

const P396: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Cell/NotebookCellOutputItem.rs";

const P397: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Document/NotebookControllerAffinity.rs";

const P398: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Document/NotebookData.rs";

const P399: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Document/NotebookDocument.rs";

const P400: &str = "Element/Common/Configuration/Source/Workbench/Notebook/DTO/Document/NotebookRange.rs";

const P401: &str = "Element/Common/Configuration/Source/Workbench/Notebook.rs";

const P402: &str =
	"Element/Common/Configuration/Source/Workbench/Output/Manager.rs";

const P403: &str = "Element/Common/Configuration/Source/Workbench/Progress/DTO/ProgressLocation.rs";

const P404: &str = "Element/Common/Configuration/Source/Workbench/Progress/DTO/ProgressOptions.rs";

const P405: &str = "Element/Common/Configuration/Source/Workbench/Progress.rs";

const P406: &str = "Element/Common/Configuration/Source/Workbench/Search.rs";

const P407: &str =
	"Element/Common/Configuration/Source/Workbench/Secret/Provider.rs";

const P408: &str = "Element/Common/Test/TypeSystem/Support.rs";

const P409: &str = "Element/Common/tests/Boundary.test.ts";

const P410: &str = "Element/Common/tests/Clock.test.ts";

const P411: &str = "Element/Common/tests/CoordinateReadiness.test.ts";

const P412: &str = "Element/Common/tests/EffectSmol.test.ts";

const P413: &str = "Element/Common/tests/IdentityDigest.test.ts";

const P414: &str = "Element/Common/TypeScript/Function/Boundary.ts";

const P415: &str = "Element/Common/TypeScript/Function/Clock.ts";

const P416: &str = "Element/Common/TypeScript/Function/Container.ts";

const P417: &str = "Element/Common/TypeScript/Function/CoordinateReadiness.ts";

const P418: &str = "Element/Common/TypeScript/Function/DecodeStorageValue.ts";

const P419: &str =
	"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts";

const P420: &str = "Element/Common/TypeScript/Function/DiagnosticRegistry.ts";

const P421: &str = "Element/Common/TypeScript/Function/EffectLedger.ts";

const P422: &str = "Element/Common/TypeScript/Function/EmitCancel.ts";

const P423: &str =
	"Element/Common/TypeScript/Function/ErrorTaxonomy/Constants.ts";

const P424: &str = "Element/Common/TypeScript/Function/ErrorTaxonomy.ts";

const P425: &str = "Element/Common/TypeScript/Function/Identity.ts";

const P426: &str =
	"Element/Common/TypeScript/Function/ObjectOwnershipRegistry.ts";

const P427: &str = "Element/Common/TypeScript/Function/Origin.ts";

const P428: &str = "Element/Common/TypeScript/Function/RecordDiagnostic.ts";

const P429: &str = "Element/Common/TypeScript/Function/ResolveLanguage.ts";

const P430: &str = "Element/Common/TypeScript/Function/Scope.ts";

const P431: &str = "Element/Common/TypeScript/Function/SessionScope.ts";

const P432: &str = "Element/Common/TypeScript/Function/URIScheme.ts";

const P433: &str = "Element/Common/TypeScript/Function/VSBufferLike.ts";

const P434: &str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/Authentication.ts";

const P435: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Chat.ts";

const P436: &str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts";

const P437: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Comments.ts";

const P438: &str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/Configuration.ts";

const P439: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Debug.ts";

const P440: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Notebook.ts";

const P441: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Output.ts";

const P442: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts";

const P443: &str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/SourceControl.ts";

const P444: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/StatusBar.ts";

const P445: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Storage.ts";

const P446: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Task.ts";

const P447: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Telemetry.ts";

const P448: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Terminal.ts";

const P449: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Testing.ts";

const P450: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/TreeView.ts";

const P451: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Webview.ts";

const P452: &str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Workspace.ts";

const P453: &str =
	"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts";

const P454: &str = "Element/Common/TypeScript/Generated/Endpoint.ts";

const P455: &str =
	"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts";

const P456: &str =
	"Element/Common/TypeScript/Generated/FeatureCore/Capability.ts";

const P457: &str = "Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts";

const P458: &str =
	"Element/Common/TypeScript/Generated/FeatureCore/ServicePlan.ts";

const P459: &str = "Element/Common/TypeScript/Generated/ObjectOwnership.ts";

const P460: &str = "Element/Common/TypeScript/Generated/PathLayout.ts";

const P461: &str = "Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts";

const P462: &str =
	"Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts";

const P463: &str =
	"Element/Common/TypeScript/Generated/TelemetrySchema/Constants.ts";

const P464: &str = "Element/Common/TypeScript/Generated/TelemetrySchema.ts";

const P465: &str = "Element/Common/TypeScript/Generated/TerminalRegistry.ts";

const P466: &str =
	"Element/Common/TypeScript/Generated/TransportPolicy/Policy.ts";

const P467: &str = "Element/Common/TypeScript/Generated/TransportPolicy.ts";

const P468: &str = "Element/Common/TypeScript/Generated/URISchemeRegistry.ts";

const P469: &str = "Element/Common/TypeScript/Interface/Access.d.ts";

const P470: &str = "Element/Common/TypeScript/Interface/Access.ts";

const P471: &str = "Element/Common/TypeScript/Interface/Data.d.ts";

const P472: &str = "Element/Common/TypeScript/Interface/Data.ts";

const P473: &str = "Element/Common/TypeScript/Interface/Decrypt.d.ts";

const P474: &str = "Element/Common/TypeScript/Interface/Decrypt.ts";

const P475: &str = "Element/Common/TypeScript/Interface/Encrypt.d.ts";

const P476: &str = "Element/Common/TypeScript/Interface/Encrypt.ts";

const P477: &str = "Element/Common/TypeScript/Interface/Get.d.ts";

const P478: &str = "Element/Common/TypeScript/Interface/Get.ts";

const P479: &str = "Element/Common/TypeScript/Interface/Object.d.ts";

const P480: &str = "Element/Common/TypeScript/Interface/Object.ts";

const P481: &str = "Element/Common/TypeScript/Interface/Put.d.ts";

const P482: &str = "Element/Common/TypeScript/Interface/Put.ts";

const P483: &str = "Element/Common/TypeScript/Interface/Redirect.d.ts";

const P484: &str = "Element/Common/TypeScript/Interface/Redirect.ts";

const P485: &str = "Element/Common/TypeScript/Interface/Response.d.ts";

const P486: &str = "Element/Common/TypeScript/Interface/Response.ts";

const P487: &str =
	"Element/Common/TypeScript/Interface/Uint8ArrayFromObject.d.ts";

const P488: &str =
	"Element/Common/TypeScript/Interface/Uint8ArrayFromObject.ts";

const P489: &str = "Element/Common/Configuration/Source/Communication/Transport/Contract/Manifest/Entry.rs";

const P490: &str =
	"Element/Common/Configuration/Source/Contract/Configuration/DTO/Target.rs";

const P491: &str =
	"Element/Common/Configuration/Source/Domain/Route/Overlays.rs";

const P492: &str =
	"Element/Common/Configuration/Source/Domain/RouteShell/Table.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Common::Bundle::AssetGraph::Model::Node",

		CanonicalName: "Node",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::AssetGraph::Model::Graph",

		CanonicalName: "Graph",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::Manifest::Model::File::Struct",

		CanonicalName: "ModelFile",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Collect::Frontend_Root",

		CanonicalName: "Frontend_Root",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Materialize::Outcome",

		CanonicalName: "Outcome",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Variant",

		CanonicalName: "Variant",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Mode",

		CanonicalName: "Mode",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Row",

		CanonicalName: "Row",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Bundle::ResourceTable::Model::Table",

		CanonicalName: "Table",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Configuration::Struct",

		CanonicalName: "TelemetryConfigurationRow",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::EmitOTLPSpan::Endpoint::Scheme::Enum",

		CanonicalName: "EndpointSchemeEnum",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::EmitOTLPSpan::Endpoint::Struct",

		CanonicalName: "EmitOTLPSpanEndpoint",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Privacy",

		CanonicalName: "Privacy",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Severity",

		CanonicalName: "Severity",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::PropertyType",

		CanonicalName: "PropertyType",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::EventKind",

		CanonicalName: "EventKind",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Refusal",

		CanonicalName: "Refusal",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Property",

		CanonicalName: "Property",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Event",

		CanonicalName: "Event",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Schema::Packed",

		CanonicalName: "Packed",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Tier::Enum",

		CanonicalName: "TelemetryTier",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Telemetry::Traceparent::Decoded::Struct",

		CanonicalName: "TraceparentDecoded",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::CircuitBreaker::Configuration::Struct",

		CanonicalName: "CircuitBreakerConfigurationRow",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::CircuitBreaker::Struct",

		CanonicalName: "ContractCircuitBreaker",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Compact::Columns::Channel::Struct",

		CanonicalName: "ColumnsChannelRow",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Compact::Columns::Entry::Struct",

		CanonicalName: "ColumnsEntryRow",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Backpressure::Struct",

		CanonicalName: "PolicyBackpressureRow",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Cancellation::Struct",

		CanonicalName: "PolicyCancellationRow",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Policy::Reconnect::Struct",

		CanonicalName: "PolicyReconnect",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ChannelID::Struct",

		CanonicalName: "ReferenceChannelID",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::EffectClaimRef::Struct",

		CanonicalName: "ReferenceEffectClaimRef",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::HandlerRef::Struct",

		CanonicalName: "ReferenceHandlerRef",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ProxyRef::Struct",

		CanonicalName: "ReferenceProxyRef",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Reference::ShapeRef::Struct",

		CanonicalName: "ReferenceShapeRef",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Row::Channel::Struct",

		CanonicalName: "RowChannelRow",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Row::Entry::Struct",

		CanonicalName: "RowEntryRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::BackpressureMode::Enum",

		CanonicalName: "VocabularyBackpressureMode",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::ChannelKind::Enum",

		CanonicalName: "VocabularyChannelKindEnum",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Direction::Enum",

		CanonicalName: "VocabularyDirectionEnum",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Kind::Enum",

		CanonicalName: "VocabularyKindEnum",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Plane::Enum",

		CanonicalName: "VocabularyPlane",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::ShapeSource::Enum",

		CanonicalName: "VocabularyShapeSource",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Vocabulary::Wire::Enum",

		CanonicalName: "VocabularyWire",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Lookup::Record::Struct",

		CanonicalName: "LookupRecordRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Configuration::Struct",

		CanonicalName: "RetryConfigurationRow",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Commit::Enum",

		CanonicalName: "DecisionCommit",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Effect::Enum",

		CanonicalName: "DecisionEffectEnum",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Decision::Enum",

		CanonicalName: "RetryDecisionEnum",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Retry::Enum",

		CanonicalName: "ContractRetry",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Breaker::Enum",

		CanonicalName: "StrategyBreaker",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Capabilities::Struct",

		CanonicalName: "StrategyCapabilities",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Code::Enum",

		CanonicalName: "StrategyCodeEnum",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Metrics::Struct",

		CanonicalName: "StrategyMetricsRow",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Strategy::Trait",

		CanonicalName: "ContractStrategy",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Config::Struct",

		CanonicalName: "MessageConfiguration",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Context::Struct",

		CanonicalName: "MessageContextRow",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Error::Struct",

		CanonicalName: "MessageErrorRow",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Request::Struct",

		CanonicalName: "MessageRequestRow",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Response::Error::Struct",

		CanonicalName: "ResponseErrorRow",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Response::Struct",

		CanonicalName: "MessageResponseRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Default::Struct",

		CanonicalName: "TypeDefault",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Detector::Trait",

		CanonicalName: "TypeDetector",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Message::Type::Enum",

		CanonicalName: "TransportMessageEnum",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Framing",

		CanonicalName: "Framing",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Correlation",

		CanonicalName: "Correlation",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Cancellation",

		CanonicalName: "Cancellation",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::ErrorShape",

		CanonicalName: "ErrorShape",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Backpressure",

		CanonicalName: "Backpressure",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::Coalescing",

		CanonicalName: "Coalescing",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::FieldRole",

		CanonicalName: "FieldRole",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Policy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::BrowserCapabilities::Struct",

		CanonicalName: "EnvironmentBrowserCapabilities",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Constraints::Struct",

		CanonicalName: "EnvironmentConstraints",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Info::Struct",

		CanonicalName: "EnvironmentInfo",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::PerformanceLevel::Enum",

		CanonicalName: "EnvironmentPerformanceLevel",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Platform::Enum",

		CanonicalName: "EnvironmentPlatformEnum",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::ReliabilityLevel::Enum",

		CanonicalName: "EnvironmentReliabilityLevel",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Environment::Requirement::Struct",

		CanonicalName: "EnvironmentRequirement",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Struct",

		CanonicalName: "SelectionRegistry",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Test::MockIPC",

		CanonicalName: "MockIPC",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Registry::Test::MockTransport",

		CanonicalName: "MockTransport",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Selector::Admission::Enum",

		CanonicalName: "SelectorAdmission",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Selection::Selector::Struct",

		CanonicalName: "SelectionSelectorRow",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::Generator::Trait",

		CanonicalName: "CorrelationGenerator",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::UUID::Struct",

		CanonicalName: "CorrelationUUIDRow",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Correlation::Type",

		CanonicalName: "TimeCorrelationType",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::Generator::Trait",

		CanonicalName: "TimestampGeneratorTrait",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::System::Struct",

		CanonicalName: "TimestampSystem",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Time::Timestamp::Type",

		CanonicalName: "TimeTimestamp",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Account::AuthenticationAccount::Struct",

		CanonicalName: "AccountAuthenticationAccount",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Account::AuthenticationProviderOptions::Struct",

		CanonicalName: "AccountAuthenticationProviderOptions",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSession::Struct",

		CanonicalName: "SessionAuthenticationSession",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSessionChangeEvent::Struct",

		CanonicalName: "SessionAuthenticationSessionChangeEvent",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::DTO::Session::AuthenticationSessionOptions::Struct",

		CanonicalName: "SessionAuthenticationSessionOptions",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Authentication::Trait",

		CanonicalName: "ContractAuthentication",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatMappedEditsRequest::Struct",

		CanonicalName: "QuotaChatMappedEditsRequest",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatMappedEditsResult::Struct",

		CanonicalName: "QuotaChatMappedEditsResult",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatQuotaSnapshot::Struct",

		CanonicalName: "QuotaChatQuotaSnapshot",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatQuotaSnapshots::Struct",

		CanonicalName: "QuotaChatQuotaSnapshots",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::ChatRateLimitSnapshot::Struct",

		CanonicalName: "QuotaChatRateLimitSnapshot",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Quota::RemoteAgentHost::Struct",

		CanonicalName: "QuotaRemoteAgentHost",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatCustomAgent::Struct",

		CanonicalName: "ResourceChatCustomAgent",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatHook::Struct",

		CanonicalName: "ResourceChatHook",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatInstruction::Struct",

		CanonicalName: "ResourceChatInstruction",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatPlugin::Struct",

		CanonicalName: "ResourceChatPlugin",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatResource::Struct",

		CanonicalName: "ResourceChatResource",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatSkill::Struct",

		CanonicalName: "ResourceChatSkill",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatSlashCommand::Struct",

		CanonicalName: "ResourceChatSlashCommand",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Resource::ChatStatusItem::Struct",

		CanonicalName: "ResourceChatStatusItem",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatCopyKind::Enum",

		CanonicalName: "SessionChatCopyKind",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatDebugEvent::Struct",

		CanonicalName: "SessionChatDebugEvent",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatParticipant::Struct",

		CanonicalName: "SessionChatParticipant",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatRequest::Struct",

		CanonicalName: "SessionChatRequest",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatResponse::Struct",

		CanonicalName: "SessionChatResponse",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSession::Struct",

		CanonicalName: "SessionChatSession",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSessionItem::Struct",

		CanonicalName: "SessionChatSessionItem",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Chat::DTO::Session::ChatSessionStatus::Enum",

		CanonicalName: "SessionChatSessionStatus",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Command::Executor::Trait",

		CanonicalName: "CommandExecutor",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Content::Comment::Struct",

		CanonicalName: "ContentComment",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Content::CommentAuthorInformation::Struct",

		CanonicalName: "ContentCommentAuthorInformation",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentMode::Enum",

		CanonicalName: "ThreadCommentMode",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThread::Struct",

		CanonicalName: "ThreadCommentThread",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadApplicability::Enum",

		CanonicalName: "ThreadCommentThreadApplicability",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadChangeEvent::Struct",

		CanonicalName: "ThreadCommentThreadChangeEvent",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadCollapsibleState::Enum",

		CanonicalName: "ThreadCommentThreadCollapsibleState",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadState::Enum",

		CanonicalName: "ThreadCommentThreadState",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::DTO::Thread::CommentThreadUpdate::Struct",

		CanonicalName: "ThreadCommentThreadUpdate",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Comments::Trait",

		CanonicalName: "ContractComments",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Initialization::Struct",

		CanonicalName: "DTOInitialization",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::InspectResult::Struct",

		CanonicalName: "DTOInspectResult",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Overrides::Struct",

		CanonicalName: "DTOOverrides",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::ProviderScope::Enum",

		CanonicalName: "DTOProviderScope",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Scope::Enum",

		CanonicalName: "DTOScopeEnum",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Update::Struct",

		CanonicalName: "DTOUpdateRow",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::Inspector::Trait",

		CanonicalName: "ConfigurationInspector",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::Provider::Trait",

		CanonicalName: "ConfigurationProvider",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::Update::Test::RecordingProvider",

		CanonicalName: "RecordingProvider",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::CustomEditor::Trait",

		CanonicalName: "ContractCustomEditor",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterDescriptor::Enum",

		CanonicalName: "AdapterDebugAdapterDescriptor",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterExecutable::Struct",

		CanonicalName: "AdapterDebugAdapterExecutable",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterNamedPipeServer::Struct",

		CanonicalName: "AdapterDebugAdapterNamedPipeServer",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Adapter::DebugAdapterServer::Struct",

		CanonicalName: "AdapterDebugAdapterServer",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::Breakpoint::Struct",

		CanonicalName: "BreakpointBreakpoint",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::BreakpointEntry::Struct",

		CanonicalName: "BreakpointBreakpointEntry",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::FunctionBreakpoint::Struct",

		CanonicalName: "BreakpointFunctionBreakpoint",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Breakpoint::SourceBreakpoint::Struct",

		CanonicalName: "BreakpointSourceBreakpoint",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugScope::Struct",

		CanonicalName: "InspectDebugScope",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugStackFrame::Struct",

		CanonicalName: "InspectDebugStackFrame",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugThread::Struct",

		CanonicalName: "InspectDebugThread",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Inspect::DebugVariable::Struct",

		CanonicalName: "InspectDebugVariable",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugConfigurationProviderTriggerKind::Enum",

		CanonicalName: "SessionDebugConfigurationProviderTriggerKind",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugConsoleMessage::Struct",

		CanonicalName: "SessionDebugConsoleMessage",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSession::Struct",

		CanonicalName: "SessionDebugSession",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSessionCustomEvent::Struct",

		CanonicalName: "SessionDebugSessionCustomEvent",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::DTO::Session::DebugSessionOptions::Struct",

		CanonicalName: "SessionDebugSessionOptions",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Debug::Trait",

		CanonicalName: "ContractDebug",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Decoration::DTO::FileDecoration",

		CanonicalName: "FileDecoration",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Decoration::Trait",

		CanonicalName: "ContractDecoration",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::DiagnosticChangeEvent::Struct",

		CanonicalName: "DTODiagnosticChangeEvent",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::DiagnosticCollection::Struct",

		CanonicalName: "DTODiagnosticCollection",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::MarkerData::Struct",

		CanonicalName: "DTOMarkerData",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::DTO::MarkerSeverity::Enum",

		CanonicalName: "DTOMarkerSeverity",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::Manager::Trait",

		CanonicalName: "DiagnosticManager",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Diagnostic::Manager::Test::RecordingProvider",

		CanonicalName: "RecordingProvider",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Document::DTO::ModelContentChange::Struct",

		CanonicalName: "DTOModelContentChange",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Document::DTO::TextDocumentInfo::Struct",

		CanonicalName: "DTOTextDocumentInfo",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Document::Provider::Trait",

		CanonicalName: "DocumentProviderTrait",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::ExtensionManagement::Trait",

		CanonicalName: "ContractExtensionManagement",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Disable::Policy::WitnessSubject",

		CanonicalName: "WitnessSubject",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Disable::Policy::WitnessRow",

		CanonicalName: "WitnessRow",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Extra::Struct",

		CanonicalName: "TypeExtra",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Row::Struct",

		CanonicalName: "TypeRowRow",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Agent::Directory::Type::Rule::Struct",

		CanonicalName: "TypeRuleRow",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::EnvironmentDescriptor::Schema::Struct",

		CanonicalName: "EnvironmentDescriptorSchema",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Schema_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::Availability::Availability",

		CanonicalName: "Availability",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::Resolve::Resolution",

		CanonicalName: "Resolution",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::SelectProfile::Candidate",

		CanonicalName: "Candidate",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::FeatureAvailability::SelectProfile::Selection",

		CanonicalName: "Selection",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::LifecyclePhase::Row::Row",

		CanonicalName: "Row",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::PlatformSignature::Graph::Row",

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
		ID: "Common::Domain::PlatformSignature::Graph::PlatformSignature",

		CanonicalName: "PlatformSignature",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::PlatformSignature::Kind::Enum",

		CanonicalName: "PlatformSignatureKindEnum",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Probe::Environment::DebugServer::Mode::Enum",

		CanonicalName: "DebugServerModeEnum",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Probe::Environment::Terminal::WindowsShape::WindowsRoot::Enum",

		CanonicalName: "WindowsShapeWindowsRoot",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Probe::Environment::Terminal::WindowsShape::WindowsShell::Struct",

		CanonicalName: "WindowsShapeWindowsShell",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Probe::Paths::ToolInstall::Shape::Kind::Enum",

		CanonicalName: "ShapeKindEnum",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Probe::Paths::ToolInstall::Shape::Root::Struct",

		CanonicalName: "ShapeRootRow",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Base",

		CanonicalName: "Base",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Category",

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
		ID: "Common::Domain::Profile::Layout::Row::Entry",

		CanonicalName: "Entry",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Profile::Layout::Row::Row",

		CanonicalName: "Row",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::PolicyKind::Enum",

		CanonicalName: "Enum",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::Axes",

		CanonicalName: "Axes",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::Named",

		CanonicalName: "Named",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::ExtraPreset",

		CanonicalName: "ExtraPreset",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::Shape",

		CanonicalName: "Shape",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Routes::PresetRow",

		CanonicalName: "PresetRow",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::RouteShell::Row::Row",

		CanonicalName: "Row",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::TauriConfig::Row::Row",

		CanonicalName: "Row",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::UpdateSignature::Graph::Row",

		CanonicalName: "Row",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::UpdateSignature::Graph::UpdateSignature",

		CanonicalName: "UpdateSignature",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Function::Sleep::Clock",

		CanonicalName: "Clock",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Function::Timeout::Clock",

		CanonicalName: "Clock",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Function::Timeout::Timer",

		CanonicalName: "Timer",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Type::Async::Type",

		CanonicalName: "TypeAsyncType",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Type::AsyncErr::Type",

		CanonicalName: "AsyncError",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Type::AsyncOk::Type",

		CanonicalName: "TypeAsyncOk",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::EffectSmol::Async",

		CanonicalName: "Async",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Endpoint::Error::Enum",

		CanonicalName: "EndpointErrorEnum",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Endpoint::Error::Error",

		CanonicalName: "Error",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Endpoint::Row::Row",

		CanonicalName: "Row",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Errors::Type::NotFoundError::Type",

		CanonicalName: "TypeNotFoundError",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Errors::Type::StateLockPoisoned::Type",

		CanonicalName: "TypeStateLockPoisoned",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Errors::Type::Tagged::Type",

		CanonicalName: "TypeTagged",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Errors::Type::TimeoutError::Type",

		CanonicalName: "TypeTimeoutError",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Errors::Type::UnhandledError::Type",

		CanonicalName: "TypeUnhandledError",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::Disposal::Enum",

		CanonicalName: "ObjectOwnershipDisposalEnum",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::Family::Enum",

		CanonicalName: "ObjectOwnershipFamilyEnumType",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::IDShape::Enum",

		CanonicalName: "ObjectOwnershipIDShapeEnum",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::OwnerRole::Enum",

		CanonicalName: "ObjectOwnershipOwnerRoleEnum",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::Registration::Enum",

		CanonicalName: "ObjectOwnershipRegistrationEnum",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::Row::Runtime_Registry",

		CanonicalName: "Runtime_Registry",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ObjectOwnership::Row::Row",

		CanonicalName: "Row",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::Key_Kind",

		CanonicalName: "Key_Kind",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::Row",

		CanonicalName: "Row",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::Family",

		CanonicalName: "Family",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::Row#2",

		CanonicalName: "Row",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::Provider_Registration",

		CanonicalName: "Provider_Registration",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Provider::Registration::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::PubSub::Interface::PubSub::Interface",

		CanonicalName: "Interface",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Ref::Interface::Ref::Interface",

		CanonicalName: "Interface",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Boundary::Report::Summary::Struct",

		CanonicalName: "ReportSummaryRow",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::DTO::Struct",

		CanonicalName: "RuntimeDTO",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Once::Test::ConsumesItsPayload::Payload",

		CanonicalName: "Payload",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Once::Struct",

		CanonicalName: "ActionOnce",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Action::Struct",

		CanonicalName: "EffectActionRow",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::Kind",

		CanonicalName: "Kind",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::Entry",

		CanonicalName: "Entry",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::Ledger::State",

		CanonicalName: "State",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Effect::RunTime::Trait",

		CanonicalName: "EffectRunTime",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Has::Trait",

		CanonicalName: "EnvironmentHas",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Requires::Trait",

		CanonicalName: "EnvironmentRequires",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::LogLevel::Enum",

		CanonicalName: "DTOLogLevel",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::TelemetryConfiguration::Struct",

		CanonicalName: "DTOTelemetryConfigurationRow",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Values::DTO::UIKind::Enum",

		CanonicalName: "DTOUIKind",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Values::Trait",

		CanonicalName: "EnvironmentValues",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Environment::Trait",

		CanonicalName: "RuntimeEnvironment",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Error::Common::Enum",

		CanonicalName: "ErrorCommon",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Runtime::Surface::Identity::Kind::Enum",

		CanonicalName: "IdentityKindEnum",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ServiceContainer::Interface::Layer::Interface",

		CanonicalName: "Interface",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ServiceContainer::Interface::ServiceContainer::Interface",

		CanonicalName: "Interface",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ServiceContainer::Type::Entry::Type",

		CanonicalName: "TypeEntryType",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ServiceContainer::Type::ServiceFactory::Type",

		CanonicalName: "TypeServiceFactory",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::ServiceContainer::Type::ServiceToken::Type",

		CanonicalName: "TypeServiceTokenType",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Create::Struct",

		CanonicalName: "DTOCreate",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Group::Struct",

		CanonicalName: "DTOGroup",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::GroupUpdate::Struct",

		CanonicalName: "DTOGroupUpdate",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::InputBox::Struct",

		CanonicalName: "DTOInputBoxRow",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Provider::Struct",

		CanonicalName: "DTOProviderRow",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::QuickDiff::QuickDiffProvider::Struct",

		CanonicalName: "QuickDiffQuickDiffProvider",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::QuickDiff::QuickDiffState::Struct",

		CanonicalName: "QuickDiffQuickDiffState",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Resource::Struct",

		CanonicalName: "DTOResource",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::DTO::Update::Struct",

		CanonicalName: "DTOUpdateRowType",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::SourceControlManagement::Provider::Trait",

		CanonicalName: "SourceControlManagementProviderTrait",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Storage::DTO::StorageChangeEvent::Struct",

		CanonicalName: "DTOStorageChangeEvent",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Storage::DTO::StorageEntry::Struct",

		CanonicalName: "DTOStorageEntry",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Storage::Provider::Trait",

		CanonicalName: "StorageProviderTrait",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Synchronization::Trait",

		CanonicalName: "ProjectSynchronization",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::Task::Struct",

		CanonicalName: "ExecutionTaskRow",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::TaskExecution::Struct",

		CanonicalName: "ExecutionTaskExecution",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Execution::TaskProcess::Struct",

		CanonicalName: "ExecutionTaskProcess",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskPanelKind::Enum",

		CanonicalName: "OptionTaskPanelKind",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskPresentationOptions::Struct",

		CanonicalName: "OptionTaskPresentationOptions",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskRevealKind::Enum",

		CanonicalName: "OptionTaskRevealKind",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskRunOn::Enum",

		CanonicalName: "OptionTaskRunOn",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::DTO::Option::TaskScope::Enum",

		CanonicalName: "OptionTaskScope",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Tasks::Trait",

		CanonicalName: "ProjectTasks",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileCreateEvent::Struct",

		CanonicalName: "FileEventFileCreateEvent",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileDeleteEvent::Struct",

		CanonicalName: "FileEventFileDeleteEvent",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileRenameEvent::Struct",

		CanonicalName: "FileEventFileRenameEvent",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::FileEvent::FileRenamePair::Struct",

		CanonicalName: "FileEventFileRenamePair",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::RemoteExecServer::Struct",

		CanonicalName: "FolderRemoteExecServer",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceEditUndoStep::Struct",

		CanonicalName: "FolderWorkspaceEditUndoStep",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFolder::Struct",

		CanonicalName: "FolderWorkspaceFolder",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFolderRef::Struct",

		CanonicalName: "FolderWorkspaceFolderRef",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Relation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Folder::WorkspaceFoldersChangeEvent::Struct",

		CanonicalName: "FolderWorkspaceFoldersChangeEvent",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::CaptureGroup::Struct",

		CanonicalName: "MatchCaptureGroup",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::ColumnRange::Struct",

		CanonicalName: "MatchColumnRange",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::FileMatch::Struct",

		CanonicalName: "MatchFileMatch",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::TextMatch::Struct",

		CanonicalName: "MatchTextMatch",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Match::TextSearchRequestOptions::Struct",

		CanonicalName: "MatchTextSearchRequestOptions",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::ExcludeSettingOptions::Enum",

		CanonicalName: "SearchExcludeSettingOptions",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FileSearchOptions::Struct",

		CanonicalName: "SearchFileSearchOptions",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FileSearchQuery::Struct",

		CanonicalName: "SearchFileSearchQuery",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::FindFiles2Options::Struct",

		CanonicalName: "SearchFindFiles2Options",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::SearchOptions::Struct",

		CanonicalName: "SearchSearchOptions",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchComplete::Struct",

		CanonicalName: "SearchTextSearchComplete",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchOptions::Struct",

		CanonicalName: "SearchTextSearchOptions",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchPreviewOptions::Struct",

		CanonicalName: "SearchTextSearchPreviewOptions",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchQuery::Struct",

		CanonicalName: "SearchTextSearchQuery",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::Search::TextSearchResult::Struct",

		CanonicalName: "SearchTextSearchResult",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffChange::Struct",

		CanonicalName: "TextDiffTextDiffChange",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffComplete::Struct",

		CanonicalName: "TextDiffTextDiffComplete",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffInnerChange::Struct",

		CanonicalName: "TextDiffTextDiffInnerChange",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffMove::Struct",

		CanonicalName: "TextDiffTextDiffMove",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffOptions::Struct",

		CanonicalName: "TextDiffTextDiffOptions",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::DTO::TextDiff::TextDiffResponse::Struct",

		CanonicalName: "TextDiffTextDiffResponse",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::EditApplier::Trait",

		CanonicalName: "WorkspaceEditApplier",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Project::Workspace::Provider::Trait",

		CanonicalName: "WorkspaceProviderTrait",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestCoverageCount::Struct",

		CanonicalName: "ItemTestCoverageCount",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestItem::Struct",

		CanonicalName: "ItemTestItem",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestMessage::Struct",

		CanonicalName: "ItemTestMessage",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestMessageStackFrame::Struct",

		CanonicalName: "ItemTestMessageStackFrame",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestResultState::Enum",

		CanonicalName: "ItemTestResultState",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestRunProfileKind::Enum",

		CanonicalName: "ItemTestRunProfileKind",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Item::TestRunRequest::Struct",

		CanonicalName: "ItemTestRunRequest",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Run::TestResult::Struct",

		CanonicalName: "RunTestResult",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::DTO::Run::TestRun::Struct",

		CanonicalName: "RunTestRun",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Quality::Testing::Trait",

		CanonicalName: "QualityTesting",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::StatusBar::DTO::Struct",

		CanonicalName: "StatusBarDTORow",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::StatusBar::Provider::Trait",

		CanonicalName: "StatusBarProviderTrait",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Terminal::Provider::Trait",

		CanonicalName: "TerminalProviderTrait",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::ShellExecution::Struct",

		CanonicalName: "DTOShellExecution",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::ShellIntegration::Struct",

		CanonicalName: "DTOShellIntegration",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::DTO::TerminalShellType::Enum",

		CanonicalName: "DTOTerminalShellType",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Terminal::ShellIntegration::Trait",

		CanonicalName: "TerminalShellIntegrationTrait",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::TreeView::DTO::Item::Struct",

		CanonicalName: "DTOItemRow",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::TreeView::DTO::Options::Struct",

		CanonicalName: "DTOOptionsRow",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::TreeView::Provider::Trait",

		CanonicalName: "TreeViewProviderTrait",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::URIHandler::Trait",

		CanonicalName: "SurfaceURIHandler",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Dialog::Struct",

		CanonicalName: "DTODialog",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::FileFilter::Struct",

		CanonicalName: "DTOFileFilter",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::InputBox::Struct",

		CanonicalName: "DTOInputBoxRowType",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Message::Struct",

		CanonicalName: "DTOMessageRow",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::OpenDialog::Struct",

		CanonicalName: "DTOOpenDialog",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::QuickPick::Struct",

		CanonicalName: "DTOQuickPick",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::QuickPickItem::Struct",

		CanonicalName: "DTOQuickPickItem",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::SaveDialog::Struct",

		CanonicalName: "DTOSaveDialog",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::DTO::Severity::Enum",

		CanonicalName: "DTOSeverityEnum",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::UserInterface::Provider::Trait",

		CanonicalName: "UserInterfaceProviderTrait",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Webview::DTO::Struct",

		CanonicalName: "WebviewDTORow",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Webview::Provider::Trait",

		CanonicalName: "WebviewProviderTrait",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditor::Struct",

		CanonicalName: "EditorTextEditor",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditorRevealType::Enum",

		CanonicalName: "EditorTextEditorRevealType",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Editor::TextEditorSelectionChangeKind::Enum",

		CanonicalName: "EditorTextEditorSelectionChangeKind",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationChanges::Struct",

		CanonicalName: "LinkLinkPresentationChanges",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationData::Struct",

		CanonicalName: "LinkLinkPresentationData",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationRule::Struct",

		CanonicalName: "LinkLinkPresentationRule",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Link::LinkPresentationStatus::Struct",

		CanonicalName: "LinkLinkPresentationStatus",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::BrowserTab::Struct",

		CanonicalName: "SessionBrowserTab",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::InputBoxSession::Struct",

		CanonicalName: "SessionInputBoxSession",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Session::QuickPickSession::Struct",

		CanonicalName: "SessionQuickPickSession",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ProfileContentHandler::Struct",

		CanonicalName: "ShareProfileContentHandler",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ShareableItem::Struct",

		CanonicalName: "ShareShareableItem",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Share::ShareProvider::Struct",

		CanonicalName: "ShareShareProvider",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::ColorTheme::Struct",

		CanonicalName: "StateColorTheme",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::ColorThemeKind::Enum",

		CanonicalName: "StateColorThemeKind",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::WindowState::Struct",

		CanonicalName: "StateWindowState",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::State::WindowStateSnapshot::Struct",

		CanonicalName: "StateWindowStateSnapshot",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::Tab::Struct",

		CanonicalName: "TabTab",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabGroup::Struct",

		CanonicalName: "TabTabGroup",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabGroups::Struct",

		CanonicalName: "TabTabGroups",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::DTO::Tab::TabInputKind::Enum",

		CanonicalName: "TabTabInputKind",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Services::Surface::Window::Trait",

		CanonicalName: "SurfaceWindow",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::DefaultStep::Row",

		CanonicalName: "Row",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::DefaultStep::Kind",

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
		ID: "Common::Terminal::Environment::Row",

		CanonicalName: "Row",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Environment::Kind",

		CanonicalName: "Kind",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Environment::Layer",

		CanonicalName: "Layer",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Environment::Merged",

		CanonicalName: "Merged",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::OSC::Row",

		CanonicalName: "Row",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::OSC::Protocol",

		CanonicalName: "Protocol",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::OSC::Action",

		CanonicalName: "Action",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::OSC::Nonce",

		CanonicalName: "Nonce",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Persistence::Row",

		CanonicalName: "Row",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Persistence::Kind",

		CanonicalName: "Kind",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Persistence::ValueType",

		CanonicalName: "ValueType",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Platform::Enum",

		CanonicalName: "TerminalPlatformEnumType",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Profile::Row",

		CanonicalName: "Row",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Profile::Source",

		CanonicalName: "Source",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::PTY::Row",

		CanonicalName: "Row",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::PTY::Status",

		CanonicalName: "Status",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Resolve::Probe",

		CanonicalName: "Probe",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Resolve::Resolved",

		CanonicalName: "Resolved",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Shell::Row",

		CanonicalName: "Row",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Shell::Family",

		CanonicalName: "Family",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Shell::LandType",

		CanonicalName: "LandType",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Shell::InjectionKind",

		CanonicalName: "InjectionKind",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Shell::Integration",

		CanonicalName: "Integration",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Test::FakeProbe",

		CanonicalName: "FakeProbe",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Terminal::Validate::Error",

		CanonicalName: "Error",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Capability::Enum",

		CanonicalName: "SchemeCapabilityEnum",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Error::Enum",

		CanonicalName: "SchemeErrorEnum",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Error::Error",

		CanonicalName: "Error",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Resolve::Resolved",

		CanonicalName: "Resolved",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::Row",

		CanonicalName: "Row",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::Family",

		CanonicalName: "Family",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::Match",

		CanonicalName: "Match",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::Authority",

		CanonicalName: "Authority",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::PathRule",

		CanonicalName: "PathRule",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::URI::Scheme::Row::Navigation",

		CanonicalName: "Navigation",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Value::Converter::Field::Struct",

		CanonicalName: "ConverterFieldRow",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Value::Converter::Kind::Enum",

		CanonicalName: "ConverterKindEnum",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Value::Converter::Row::Struct",

		CanonicalName: "ConverterRowRow",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Value::Converter::Transform::Enum",

		CanonicalName: "ConverterTransform",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Vocabulary::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Vocabulary::View::View",

		CanonicalName: "View",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Mapping::Loss",

		CanonicalName: "Loss",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Mapping::Field",

		CanonicalName: "Field",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Stat::Struct",

		CanonicalName: "DTOStat",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Type::Bits::Record::Struct",

		CanonicalName: "BitsRecordRow",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::DTO::Type::Enum",

		CanonicalName: "ContractDTOEnum",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Provider::Trait",

		CanonicalName: "ContractProviderTrait",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Reader::Trait",

		CanonicalName: "ContractReader",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::Event::Struct",

		CanonicalName: "WatcherEventRow",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::EventKind::Enum",

		CanonicalName: "WatcherEventKindEnum",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Watcher::Trait",

		CanonicalName: "ContractWatcher",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::FileSystem::Contract::Writer::Trait",

		CanonicalName: "ContractWriter",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::IPC::Channel::Priority::Enum",

		CanonicalName: "ChannelPriorityEnum",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::IPC::DTO::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevel",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::IPC::DTO::MessageType::MessagePriority::Enum",

		CanonicalName: "Enum",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_MacroGenerated_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::IPC::Origin::Origin",

		CanonicalName: "Origin",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::IPC::Provider::Trait",

		CanonicalName: "IPCProviderTrait",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Keybinding::Trait",

		CanonicalName: "WorkbenchKeybinding",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionContext::Struct",

		CanonicalName: "DTOCompletionContext",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionContext::TriggerKind::Enum",

		CanonicalName: "CompletionContextTriggerKind",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionItem::Struct",

		CanonicalName: "DTOCompletionItem",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::CompletionList::Struct",

		CanonicalName: "DTOCompletionList",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::HoverResult::Struct",

		CanonicalName: "DTOHoverResult",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::LanguageStatusItem::LanguageStatusSeverity::Enum",

		CanonicalName: "LanguageStatusItemLanguageStatusSeverity",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::LanguageStatusItem::Struct",

		CanonicalName: "DTOLanguageStatusItem",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Location::Struct",

		CanonicalName: "DTOLocation",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::MarkdownString::Struct",

		CanonicalName: "DTOMarkdownString",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Position::Struct",

		CanonicalName: "DTOPosition",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::ProviderType::Enum",

		CanonicalName: "DTOProviderType",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::Range::Struct",

		CanonicalName: "DTORange",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::SyntaxHighlightingTokenFontStyle::Enum",

		CanonicalName: "SyntaxHighlightingSyntaxHighlightingTokenFontStyle",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::Token::Struct",

		CanonicalName: "SyntaxHighlightingToken",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::SyntaxHighlighting::Struct",

		CanonicalName: "DTOSyntaxHighlighting",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::DTO::TextEdit::Struct",

		CanonicalName: "DTOTextEdit",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageFeature::Contract::Registry::Trait",

		CanonicalName: "ContractRegistryTrait",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatMessage::Struct",

		CanonicalName: "ChatLanguageModelChatMessage",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatMessageRole::Enum",

		CanonicalName: "ChatLanguageModelChatMessageRole",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelChatTool::Struct",

		CanonicalName: "ChatLanguageModelChatTool",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelToolCall::Struct",

		CanonicalName: "ChatLanguageModelToolCall",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Chat::LanguageModelToolResult::Struct",

		CanonicalName: "ChatLanguageModelToolResult",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelProxy::Struct",

		CanonicalName: "ToolLanguageModelProxy",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelToolDefinition::Struct",

		CanonicalName: "ToolLanguageModelToolDefinition",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::LanguageModelToolInformation::Struct",

		CanonicalName: "ToolLanguageModelToolInformation",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::MCPHTTPServerDefinition::Struct",

		CanonicalName: "ToolMCPHTTPServerDefinition",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::LanguageModel::DTO::Tool::MCPStdioServerDefinition::Struct",

		CanonicalName: "ToolMCPStdioServerDefinition",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Localization::DTO::Bundle::Struct",

		CanonicalName: "DTOBundle",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Localization::DTO::Locale::Struct",

		CanonicalName: "DTOLocale",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Localization::Language::Language_Environment",

		CanonicalName: "Language_Environment",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Localization::Resolver::Extension_Bundle_Plan",

		CanonicalName: "Extension_Bundle_Plan",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Localization::Trait",

		CanonicalName: "WorkbenchLocalization",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCell::Struct",

		CanonicalName: "CellNotebookCell",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellData::Struct",

		CanonicalName: "CellNotebookCellData",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellExecutionState::Enum",

		CanonicalName: "CellNotebookCellExecutionState",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellKind::Enum",

		CanonicalName: "CellNotebookCellKind",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellOutput::Struct",

		CanonicalName: "CellNotebookCellOutput",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Cell::NotebookCellOutputItem::Struct",

		CanonicalName: "CellNotebookCellOutputItem",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookControllerAffinity::Enum",

		CanonicalName: "DocumentNotebookControllerAffinity",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookData::Struct",

		CanonicalName: "DocumentNotebookData",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookDocument::Struct",

		CanonicalName: "DocumentNotebookDocument",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::DTO::Document::NotebookRange::Struct",

		CanonicalName: "DocumentNotebookRange",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Notebook::Trait",

		CanonicalName: "WorkbenchNotebook",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Output::Manager::Trait",

		CanonicalName: "OutputManagerTrait",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Progress::DTO::ProgressLocation::Enum",

		CanonicalName: "DTOProgressLocation",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Progress::DTO::ProgressOptions::Struct",

		CanonicalName: "DTOProgressOptions",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Progress::Trait",

		CanonicalName: "WorkbenchProgress",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Search::Trait",

		CanonicalName: "WorkbenchSearch",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Workbench::Secret::Provider::Trait",

		CanonicalName: "SecretProviderTrait",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Test::TypeSystem::Support::ProbeKind",

		CanonicalName: "ProbeKind",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Test::TypeSystem::Support::ProbeBody",

		CanonicalName: "ProbeBody",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::Boundary.test::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::Boundary.test::Instance",

		CanonicalName: "Instance",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Instance",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::Clock.test::FakeTarget",

		CanonicalName: "FakeTarget",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::CoordinateReadiness.test::FakeTarget",

		CanonicalName: "FakeTarget",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::EffectSmol.test::ServiceToken",

		CanonicalName: "ServiceToken",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::CorrelationID",

		CanonicalName: "CorrelationID",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::RequestID",

		CanonicalName: "RequestID",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::RunID",

		CanonicalName: "RunID",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::tests::IdentityDigest.test::SessionID",

		CanonicalName: "SessionID",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryUnknownFieldPolicy",

		CanonicalName: "BoundaryUnknownFieldPolicy",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryLimit",

		CanonicalName: "BoundaryLimit",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryErrorCode",

		CanonicalName: "BoundaryErrorCode",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_BoundaryContainer",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryDiagnostic",

		CanonicalName: "BoundaryDiagnostic",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryError",

		CanonicalName: "BoundaryError",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Boundary::BoundaryDecodeResult",

		CanonicalName: "BoundaryDecodeResult",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::ClockTimerHandle",

		CanonicalName: "ClockTimerHandle",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Clock",

		CanonicalName: "Clock",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::ManualClock",

		CanonicalName: "ManualClock",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Timer",

		CanonicalName: "Timer",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::SleepOutcome",

		CanonicalName: "SleepOutcome",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::TimeoutOutcome",

		CanonicalName: "TimeoutOutcome",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::RetryOptions",

		CanonicalName: "RetryOptions",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::RetryOutcome",

		CanonicalName: "RetryOutcome",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Debounce",

		CanonicalName: "Debounce",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Clock::Entry",

		CanonicalName: "Entry",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerSlots",

		CanonicalName: "ContainerSlots",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerRegistry",

		CanonicalName: "ContainerRegistry",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Container::MutableContainerGraph",

		CanonicalName: "MutableContainerGraph",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Graph",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Container::ContainerValidation",

		CanonicalName: "ContainerValidation",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::Clock",

		CanonicalName: "Clock",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessEventTarget",

		CanonicalName: "ReadinessEventTarget",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::SequencedEventTarget",

		CanonicalName: "SequencedEventTarget",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessOverflow",

		CanonicalName: "ReadinessOverflow",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessApply",

		CanonicalName: "ReadinessApply",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStatsBody",

		CanonicalName: "ReadinessGateStatsBody",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStatsKind",

		CanonicalName: "ReadinessGateStatsKind",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateStats",

		CanonicalName: "ReadinessGateStats",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGateOptions",

		CanonicalName: "ReadinessGateOptions",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessGate",

		CanonicalName: "ReadinessGate",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::Entry",

		CanonicalName: "Entry",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::ReadinessWaitOptions",

		CanonicalName: "ReadinessWaitOptions",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStatsBody",

		CanonicalName: "EventSequencerStatsBody",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStatsKind",

		CanonicalName: "EventSequencerStatsKind",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerStats",

		CanonicalName: "EventSequencerStats",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencerOptions",

		CanonicalName: "EventSequencerOptions",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::CoordinateReadiness::EventSequencer",

		CanonicalName: "EventSequencer",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DecodeStorageValue::StorageValue",

		CanonicalName: "StorageValue",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::Constants::DiagnosticSeverity",

		CanonicalName: "DiagnosticSeverity",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::Constants::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::DiagnosticEventDefinition",

		CanonicalName: "DiagnosticEventDefinition",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageFieldKind",

		CanonicalName: "MessageFieldKind",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageFieldDescriptor",

		CanonicalName: "MessageFieldDescriptor",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageTelemetryProjection",

		CanonicalName: "MessageTelemetryProjection",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageLogProjection",

		CanonicalName: "MessageLogProjection",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::MessageCatalogRow",

		CanonicalName: "MessageCatalogRow",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::DiagnosticRegistry::DiagnosticMessageDefinition",

		CanonicalName: "DiagnosticMessageDefinition",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectKind",

		CanonicalName: "EffectKind",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectDetail",

		CanonicalName: "EffectDetail",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryBody",

		CanonicalName: "EffectEntryBody",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryKind",

		CanonicalName: "EffectEntryKind",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntry",

		CanonicalName: "EffectEntry",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectEntryWire",

		CanonicalName: "EffectEntryWire",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectCounter",

		CanonicalName: "EffectCounter",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectDuplicate",

		CanonicalName: "EffectDuplicate",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectLedgerViolation",

		CanonicalName: "EffectLedgerViolation",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::EffectLedgerSnapshot",

		CanonicalName: "EffectLedgerSnapshot",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EffectLedger::LedgerState",

		CanonicalName: "LedgerState",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::EmitCancel::CancelInvoke",

		CanonicalName: "CancelInvoke",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::Constants::ErrorCode",

		CanonicalName: "ErrorCode",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCategory",

		CanonicalName: "ErrorCategory",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorSeverity",

		CanonicalName: "ErrorSeverity",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorDescriptor",

		CanonicalName: "ErrorDescriptor",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorWire",

		CanonicalName: "ErrorWire",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorFieldKind",

		CanonicalName: "ErrorFieldKind",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCatalogFieldDescriptor",

		CanonicalName: "ErrorCatalogFieldDescriptor",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ErrorTaxonomy::ErrorCatalogRow",

		CanonicalName: "ErrorCatalogRow",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::RequestID",

		CanonicalName: "RequestID",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::SessionID",

		CanonicalName: "SessionID",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::RunID",

		CanonicalName: "RunID",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::CorrelationID",

		CanonicalName: "CorrelationID",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::UUID",

		CanonicalName: "UUID",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Identity::Counter",

		CanonicalName: "Counter",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipFamily",

		CanonicalName: "ObjectOwnershipFamily",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipReceipt",

		CanonicalName: "ObjectOwnershipReceipt",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipOutcome",

		CanonicalName: "ObjectOwnershipOutcome",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipCounters",

		CanonicalName: "ObjectOwnershipCounters",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipDomAudit",

		CanonicalName: "ObjectOwnershipDomAudit",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ObjectOwnershipRegistry::ObjectOwnershipRegistry",

		CanonicalName: "ObjectOwnershipRegistry",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::Origin",

		CanonicalName: "Origin",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelopeBody",

		CanonicalName: "OriginEnvelopeBody",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelopeKind",

		CanonicalName: "OriginEnvelopeKind",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginEnvelope",

		CanonicalName: "OriginEnvelope",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::OriginProvenance",

		CanonicalName: "OriginProvenance",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOriginBody",

		CanonicalName: "ResolvedOriginBody",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOriginKind",

		CanonicalName: "ResolvedOriginKind",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Origin::ResolvedOrigin",

		CanonicalName: "ResolvedOrigin",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSeverity",

		CanonicalName: "DiagnosticSeverity",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticFieldValue",

		CanonicalName: "DiagnosticFieldValue",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticFieldMap",

		CanonicalName: "DiagnosticFieldMap",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticCorrelation",

		CanonicalName: "DiagnosticCorrelation",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecordBody",

		CanonicalName: "DiagnosticRecordBody",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecordKind",

		CanonicalName: "DiagnosticRecordKind",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticRecord",

		CanonicalName: "DiagnosticRecord",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSink",

		CanonicalName: "DiagnosticSink",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshotBody",

		CanonicalName: "DiagnosticSnapshotBody",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshotKind",

		CanonicalName: "DiagnosticSnapshotKind",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticSnapshot",

		CanonicalName: "DiagnosticSnapshot",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::RecordDiagnostic::DiagnosticJSONPayload",

		CanonicalName: "DiagnosticJSONPayload",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::ResolveLanguage::LanguageEnvironment",

		CanonicalName: "LanguageEnvironment",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Clock",

		CanonicalName: "Clock",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Timer",

		CanonicalName: "Timer",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationReason",

		CanonicalName: "CancellationReason",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CleanupGuard",

		CanonicalName: "CleanupGuard",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshotBody",

		CanonicalName: "CancellationSnapshotBody",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshotKind",

		CanonicalName: "CancellationSnapshotKind",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationSnapshot",

		CanonicalName: "CancellationSnapshot",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CancellationScope",

		CanonicalName: "CancellationScope",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::NodeState",

		CanonicalName: "NodeState",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::CleanupSlot",

		CanonicalName: "CleanupSlot",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::Scope::Node",

		CanonicalName: "Node",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::SessionScope::FencedOutcome",

		CanonicalName: "FencedOutcome",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::SessionScope::SessionScope",

		CanonicalName: "SessionScope",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::URIScheme::URISchemeRow",

		CanonicalName: "URISchemeRow",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::URIScheme::ResolvedURIScheme",

		CanonicalName: "ResolvedURIScheme",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Function::VSBufferLike::Interface",

		CanonicalName: "Interface",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::Codec",

		CanonicalName: "Codec",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::AuthenticationForceNewSessionOptions",

		CanonicalName: "AuthenticationForceNewSessionOptions",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::AuthenticationInteractiveOptions",

		CanonicalName: "AuthenticationInteractiveOptions",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IRegisterAuthenticationProviderDetails",

		CanonicalName: "IRegisterAuthenticationProviderDetails",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IMcpAuthenticationOptions",

		CanonicalName: "IMCPAuthenticationOptions",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Authentication::IAuthMetadataSource",

		CanonicalName: "IAuthMetadataSource",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::Codec",

		CanonicalName: "Codec",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatDebugEventCommonDto",

		CanonicalName: "IChatDebugEventCommonDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatDebugMessageSectionDto",

		CanonicalName: "IChatDebugMessageSectionDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::ILanguageModelChatSelectorDto",

		CanonicalName: "ILanguageModelChatSelectorDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IQuotaSnapshotDto",

		CanonicalName: "IQuotaSnapshotDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IRateLimitSnapshotDto",

		CanonicalName: "IRateLimitSnapshotDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatSessionDto",

		CanonicalName: "IChatSessionDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::IChatNewSessionRequestDto",

		CanonicalName: "IChatNewSessionRequestDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Chat::ChatSessionContentContextDto",

		CanonicalName: "ChatSessionContentContextDTO",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::Codec",

		CanonicalName: "Codec",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::PrimitiveTag",

		CanonicalName: "PrimitiveTag",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldMode",

		CanonicalName: "FieldMode",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldCodec",

		CanonicalName: "FieldCodec",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldType",

		CanonicalName: "FieldType",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::CodecRuntime::FieldRow",

		CanonicalName: "FieldRow",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::Codec",

		CanonicalName: "Codec",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::CommentProviderFeatures",

		CanonicalName: "CommentProviderFeatures",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Comments::CommentChanges",

		CanonicalName: "CommentChanges",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::Codec",

		CanonicalName: "Codec",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::ITextEditorConfigurationUpdate",

		CanonicalName: "ITextEditorConfigurationUpdate",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Configuration::IResolvedTextEditorConfiguration",

		CanonicalName: "IResolvedTextEditorConfiguration",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::Codec",

		CanonicalName: "Codec",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IDebugConfiguration",

		CanonicalName: "IDebugConfiguration",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IStartDebuggingOptions",

		CanonicalName: "IStartDebuggingOptions",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Debug::IDebugSessionFullDto",

		CanonicalName: "IDebugSessionFullDTO",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::Codec",

		CanonicalName: "Codec",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookOutputItemDto",

		CanonicalName: "NotebookOutputItemDTO",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookOutputDto",

		CanonicalName: "NotebookOutputDTO",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookCellDataDto",

		CanonicalName: "NotebookCellDataDTO",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookDataDto",

		CanonicalName: "NotebookDataDTO",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Notebook::NotebookCellDto",

		CanonicalName: "NotebookCellDTO",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::Codec",

		CanonicalName: "Codec",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputCreateDTO",

		CanonicalName: "OutputCreateDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputAppendDTO",

		CanonicalName: "OutputAppendDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputReplaceDTO",

		CanonicalName: "OutputReplaceDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputClearDTO",

		CanonicalName: "OutputClearDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputHideDTO",

		CanonicalName: "OutputHideDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Output::OutputDisposeDTO",

		CanonicalName: "OutputDisposeDTO",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Shared::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Shared::Codec",

		CanonicalName: "Codec",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::Codec",

		CanonicalName: "Codec",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMGroupFeatures",

		CanonicalName: "SCMGroupFeatures",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResource",

		CanonicalName: "SCMRawResource",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResourceSplice",

		CanonicalName: "SCMRawResourceSplice",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMRawResourceSplices",

		CanonicalName: "SCMRawResourceSplices",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::SourceControl::SCMGroupRegistration",

		CanonicalName: "SCMGroupRegistration",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::Codec",

		CanonicalName: "Codec",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::AccessibilityInformation",

		CanonicalName: "AccessibilityInformation",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::StatusBarItemDTO",

		CanonicalName: "StatusBarItemDTO",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::StatusBar::StatusBarEntryPayload",

		CanonicalName: "StatusBarEntryPayload",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::Codec",

		CanonicalName: "Codec",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::StorageEntryDTO",

		CanonicalName: "StorageEntryDTO",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Storage::StorageChangeEventDTO",

		CanonicalName: "StorageChangeEventDTO",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::Codec",

		CanonicalName: "Codec",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskPresentationOptionsDTO",

		CanonicalName: "ITaskPresentationOptionsDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskSourceDTO",

		CanonicalName: "ITaskSourceDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskExecutionDTO",

		CanonicalName: "ITaskExecutionDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskProcessStartedDTO",

		CanonicalName: "ITaskProcessStartedDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskProcessEndedDTO",

		CanonicalName: "ITaskProcessEndedDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskFilterDTO",

		CanonicalName: "ITaskFilterDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Task::ITaskSystemInfoDTO",

		CanonicalName: "ITaskSystemInfoDTO",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Telemetry::Codec",

		CanonicalName: "Codec",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Telemetry::TelemetryConfigurationDTO",

		CanonicalName: "TelemetryConfigurationDTO",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::Codec",

		CanonicalName: "Codec",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::TerminalLaunchConfig",

		CanonicalName: "TerminalLaunchConfiguration",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalDimensionsDto",

		CanonicalName: "ITerminalDimensionsDTO",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalLinkDto",

		CanonicalName: "ITerminalLinkDTO",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalQuickFixTerminalCommandDto",

		CanonicalName: "ITerminalQuickFixTerminalCommandDTO",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalCommandDto",

		CanonicalName: "ITerminalCommandDTO",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Terminal::ITerminalCompletionContextDto",

		CanonicalName: "ITerminalCompletionContextDTO",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::Codec",

		CanonicalName: "Codec",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestRunProfile",

		CanonicalName: "ITestRunProfile",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestRunProfileReference",

		CanonicalName: "ITestRunProfileReference",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ITestControllerPatch",

		CanonicalName: "ITestControllerPatch",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Testing::ExtensionRunTestsRequest",

		CanonicalName: "ExtensionRunTestsRequest",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::Codec",

		CanonicalName: "Codec",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeItemLabel",

		CanonicalName: "ITreeItemLabel",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeItemCheckboxState",

		CanonicalName: "ITreeItemCheckboxState",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::ITreeChildrenErrorDto",

		CanonicalName: "ITreeChildrenErrorDTO",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::TreeView::TreeViewOptionsDTO",

		CanonicalName: "TreeViewOptionsDTO",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::Codec",

		CanonicalName: "Codec",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewInputDto",

		CanonicalName: "WebviewInputDTO",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewPanelShowOptions",

		CanonicalName: "WebviewPanelShowOptions",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewExtensionDescription",

		CanonicalName: "WebviewExtensionDescription",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewPortMapping",

		CanonicalName: "IWebviewPortMapping",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewContentOptions",

		CanonicalName: "IWebviewContentOptions",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewPanelOptions",

		CanonicalName: "IWebviewPanelOptions",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::CustomEditorProviderCapabilities",

		CanonicalName: "CustomEditorProviderCapabilities",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::CustomEditorDiffInitData",

		CanonicalName: "CustomEditorDiffInitData",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::IWebviewInitData",

		CanonicalName: "IWebviewInitData",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Webview::WebviewContentOptionsDTO",

		CanonicalName: "WebviewContentOptionsDTO",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::Codec",

		CanonicalName: "Codec",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::JSONValue",

		CanonicalName: "JSONValue",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceFolderLocationDto",

		CanonicalName: "IWorkspaceFolderLocationDTO",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceFolderLocationsDto",

		CanonicalName: "IWorkspaceFolderLocationsDTO",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Contract::CrossLanguage::Workspace::IWorkspaceEditEntryMetadataDto",

		CanonicalName: "IWorkspaceEditEntryMetadataDTO",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RenamePropagate_Container_Acronym",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::DecisionPolicy::DecisionPolicy::OperationClassDecision",

		CanonicalName: "OperationClassDecision",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::Endpoint::EndpointRow",

		CanonicalName: "EndpointRow",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::ProjectedEnvironmentDescriptor",

		CanonicalName: "ProjectedEnvironmentDescriptor",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::EnvironmentResource",

		CanonicalName: "EnvironmentResource",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::EnvironmentDescriptor::EnvironmentResourceURI",

		CanonicalName: "EnvironmentResourceURI",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Capability::CapabilityName",

		CanonicalName: "CapabilityName",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::FeatureName",

		CanonicalName: "FeatureName",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileKind",

		CanonicalName: "ProfileKind",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileBuild",

		CanonicalName: "ProfileBuild",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::Runtime::ProfileRow",

		CanonicalName: "ProfileRow",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::ServicePlan::ServiceHost",

		CanonicalName: "ServiceHost",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::FeatureCore::ServicePlan::ServicePlanRow",

		CanonicalName: "ServicePlanRow",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipFamily",

		CanonicalName: "ObjectOwnershipFamily",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipIDShape",

		CanonicalName: "ObjectOwnershipIDShape",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRegistration",

		CanonicalName: "ObjectOwnershipRegistration",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipDisposal",

		CanonicalName: "ObjectOwnershipDisposal",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipOwnerRole",

		CanonicalName: "ObjectOwnershipOwnerRole",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRuntimeRegistry",

		CanonicalName: "ObjectOwnershipRuntimeRegistry",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipRow",

		CanonicalName: "ObjectOwnershipRow",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ObjectOwnership::ObjectOwnershipDomAudit",

		CanonicalName: "ObjectOwnershipDomAudit",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::PathLayout::PathLayoutEntry",

		CanonicalName: "PathLayoutEntry",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ObjectOwnershipEntry",

		CanonicalName: "ObjectOwnershipEntry",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ObjectOwnershipRejection",

		CanonicalName: "ObjectOwnershipRejection",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationFamily",

		CanonicalName: "ProviderRegistrationFamily",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationKeyKind",

		CanonicalName: "ProviderRegistrationKeyKind",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRow",

		CanonicalName: "ProviderRegistrationRow",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRefusalCode",

		CanonicalName: "ProviderRegistrationRefusalCode",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationRefusal",

		CanonicalName: "ProviderRegistrationRefusal",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationEntry",

		CanonicalName: "ProviderRegistrationEntry",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationOutcome",

		CanonicalName: "ProviderRegistrationOutcome",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationResult",

		CanonicalName: "ProviderRegistrationResult",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::ProviderRegistration::ProviderRegistration::ProviderRegistrationBroker",

		CanonicalName: "ProviderRegistrationBroker",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::StateAuthority::StateAuthority::StateAuthorityMatrixShape",

		CanonicalName: "StateAuthorityMatrixShape",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::Constants::TelemetryEventName",

		CanonicalName: "TelemetryEventName",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryPropertyDefinition",

		CanonicalName: "TelemetryPropertyDefinition",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryEventDefinition",

		CanonicalName: "TelemetryEventDefinition",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryMapping",

		CanonicalName: "TelemetryMapping",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TelemetrySchema::TelemetryValidation",

		CanonicalName: "TelemetryValidation",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Schema",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPlatform",

		CanonicalName: "TerminalPlatform",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellFamily",

		CanonicalName: "TerminalShellFamily",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellLandType",

		CanonicalName: "TerminalShellLandType",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalInjectionKind",

		CanonicalName: "TerminalInjectionKind",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalIntegration",

		CanonicalName: "TerminalIntegration",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalShellRow",

		CanonicalName: "TerminalShellRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalProfileSource",

		CanonicalName: "TerminalProfileSource",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalProfileRow",

		CanonicalName: "TerminalProfileRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalDefaultStepKind",

		CanonicalName: "TerminalDefaultStepKind",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalDefaultStepRow",

		CanonicalName: "TerminalDefaultStepRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentKind",

		CanonicalName: "TerminalEnvironmentKind",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentLayer",

		CanonicalName: "TerminalEnvironmentLayer",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalEnvironmentRow",

		CanonicalName: "TerminalEnvironmentRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCProtocol",

		CanonicalName: "TerminalOSCProtocol",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCAction",

		CanonicalName: "TerminalOSCAction",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCNonce",

		CanonicalName: "TerminalOSCNonce",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOSCRow",

		CanonicalName: "TerminalOSCRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPTYStatus",

		CanonicalName: "TerminalPTYStatus",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPTYBackendRow",

		CanonicalName: "TerminalPTYBackendRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceKind",

		CanonicalName: "TerminalPersistenceKind",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceValueType",

		CanonicalName: "TerminalPersistenceValueType",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalPersistenceRow",

		CanonicalName: "TerminalPersistenceRow",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TerminalRegistry::TerminalOperatingPlatform",

		CanonicalName: "TerminalOperatingPlatform",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::TransportCarrier",

		CanonicalName: "TransportCarrier",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Framing",

		CanonicalName: "Framing",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::EnvelopeKind",

		CanonicalName: "EnvelopeKind",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Correlation",

		CanonicalName: "Correlation",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Cancellation",

		CanonicalName: "Cancellation",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::ErrorShape",

		CanonicalName: "ErrorShape",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Backpressure",

		CanonicalName: "Backpressure",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::Coalescing",

		CanonicalName: "Coalescing",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::FieldRole",

		CanonicalName: "FieldRole",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::TransportCarrierPolicy",

		CanonicalName: "TransportCarrierPolicy",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::EnvelopeField",

		CanonicalName: "EnvelopeField",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::Policy::CoalescingPolicy",

		CanonicalName: "CoalescingPolicy",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::TransportPolicy::ChannelPolicy",

		CanonicalName: "ChannelPolicy",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeFamily",

		CanonicalName: "URISchemeFamily",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeMatch",

		CanonicalName: "URISchemeMatch",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeAuthority",

		CanonicalName: "URISchemeAuthority",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemePath",

		CanonicalName: "URISchemePath",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeCapability",

		CanonicalName: "URISchemeCapability",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeOrigin",

		CanonicalName: "URISchemeOrigin",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeNavigation",

		CanonicalName: "URISchemeNavigation",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Generated::URISchemeRegistry::URISchemeRow",

		CanonicalName: "URISchemeRow",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Access.d::Interface",

		CanonicalName: "Interface",

		OldPath: P469,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Access::Interface",

		CanonicalName: "Interface",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Data.d::Interface",

		CanonicalName: "Interface",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Data::Interface",

		CanonicalName: "Interface",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Decrypt.d::Interface",

		CanonicalName: "Interface",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Decrypt::Interface",

		CanonicalName: "Interface",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Encrypt.d::Interface",

		CanonicalName: "Interface",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Encrypt::Interface",

		CanonicalName: "Interface",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Get.d::Interface",

		CanonicalName: "Interface",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Get::Interface",

		CanonicalName: "Interface",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Object.d::Interface",

		CanonicalName: "Interface",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Object::Interface",

		CanonicalName: "Interface",

		OldPath: P480,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Put.d::Interface",

		CanonicalName: "Interface",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Put::Interface",

		CanonicalName: "Interface",

		OldPath: P482,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Redirect.d::Interface",

		CanonicalName: "Interface",

		OldPath: P483,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Redirect::Interface",

		CanonicalName: "Interface",

		OldPath: P484,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Response.d::Interface",

		CanonicalName: "Interface",

		OldPath: P485,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Response::Interface",

		CanonicalName: "Interface",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Uint8ArrayFromObject.d::Interface",

		CanonicalName: "Interface",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::TypeScript::Interface::Uint8ArrayFromObject::Interface",

		CanonicalName: "Interface",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::EntryRow",

		CanonicalName: "EntryRow",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::EntryNotice",

		CanonicalName: "EntryNotice",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::ChannelRow",

		CanonicalName: "ChannelRow",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::Channel",

		CanonicalName: "Channel",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Communication::Transport::Contract::Manifest::Entry::ChannelNotice",

		CanonicalName: "ChannelNotice",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Contract::Configuration::DTO::Target::Enum",

		CanonicalName: "Enum",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::Route::Overlays::Overlay",

		CanonicalName: "Overlay",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Common::Domain::RouteShell::Table::Shell",

		CanonicalName: "Shell",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
