//! # Carrier::Ontology::Migration::Manifest::TypeScript: TypeScript/JavaScript declarations outside the core projections declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   TypeScript/JavaScript declarations outside the core projections.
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

const P0: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Hosting/Interface/HostingSelection.ts";

const P1: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Hosting/Type/HostingMode.ts";

const P2: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Lifecycle/Function/TerminateChild.ts";

const P3: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Lifecycle/Function/WatchParent.ts";

const P4: &str =
	"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts";

const P5: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Port/Interface/MessagePortLike.ts";

const P6: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Port/Interface/PortRunOptions.ts";

const P7: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Stdio/Function/ReadFrame.ts";

const P8: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Stdio/Interface/StdioRunOptions.ts";

const P9: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry/BrowserWorkerEntry.ts";

const P10: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry/WorkerEntry.ts";

const P11: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Interface/WorkerEntrySelection.ts";

const P12: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Interface/WorkerRunOptions.ts";

const P13: &str = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Type/WorkerEntryKind.ts";

const P14: &str =
	"Element/Cocoon/Source/Configuration/Route/Interface/RelayPolicy.ts";

const P15: &str =
	"Element/Cocoon/Source/Configuration/Route/Interface/RouteRecord.ts";

const P16: &str = "Element/Cocoon/Source/Configuration/Route/Type/RelayTLS.ts";

const P17: &str =
	"Element/Cocoon/Source/Configuration/Route/Type/RelayTransport.ts";

const P18: &str =
	"Element/Cocoon/Source/Configuration/Variants/Interface/HostingRow.ts";

const P19: &str =
	"Element/Cocoon/Source/Configuration/Variants/Interface/TransportRow.ts";

const P20: &str =
	"Element/Cocoon/Source/Configuration/Variants/Interface/VariantRow.ts";

const P21: &str =
	"Element/Cocoon/Source/Configuration/Variants/Type/BuildModeName.ts";

const P22: &str =
	"Element/Cocoon/Source/Configuration/Variants/Type/ContentVariantName.ts";

const P23: &str =
	"Element/Cocoon/Source/Configuration/Variants/Type/VariantName.ts";

const P24: &str =
	"Element/Cocoon/Source/Debug/Server/Interface/CommandHooks.ts";

const P25: &str = "Element/Cocoon/Source/Debug/Server/Type/LayerMode.ts";

const P26: &str = "Element/Cocoon/Source/Hooks/Enabled/Type/HookName.ts";

const P27: &str = "Element/Cocoon/Source/Protocol/Drive/Function/Drive.ts";

const P28: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Interface/EditorFlowDocument.ts";

const P29: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Interface/EditorFlowEditor.ts";

const P30: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Interface/EditorFlowState.ts";

const P31: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Interface/EditorFlowTab.ts";

const P32: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Interface/EditorFlowTabGroup.ts";

const P33: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Type/DocumentLifecyclePhase.ts";

const P34: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Contract/Type/EditorLifecyclePhase.ts";

const P35: &str = "Element/Cocoon/Source/Protocol/EditorFlow/Editor/Function/ResolveEditorIDForURI.ts";

const P36: &str =
	"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

const P37: &str = "Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts";

const P38: &str = "Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts";

const P39: &str = "Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts";

const P40: &str =
	"Element/Cocoon/Source/Protocol/Handshake/Function/CreateHandshake.ts";

const P41: &str =
	"Element/Cocoon/Source/Protocol/Handshake/Interface/Handshake.ts";

const P42: &str =
	"Element/Cocoon/Source/Protocol/Handshake/Interface/HandshakeHooks.ts";

const P43: &str =
	"Element/Cocoon/Source/Protocol/Handshake/Interface/HandshakeOptions.ts";

const P44: &str = "Element/Cocoon/Source/Protocol/Handshake/Type/Phase.ts";

const P45: &str =
	"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts";

const P46: &str =
	"Element/Cocoon/Source/Protocol/InitData/Interface/InitDataLifecycle.ts";

const P47: &str =
	"Element/Cocoon/Source/Protocol/InitData/Type/InitDataPhase.ts";

const P48: &str = "Element/Cocoon/Source/Protocol/Latency/Function/Measure.ts";

const P49: &str =
	"Element/Cocoon/Source/Protocol/MainContext/Interface/Classification.ts";

const P50: &str =
	"Element/Cocoon/Source/Protocol/MainContext/Interface/Ledger.ts";

const P51: &str = "Element/Cocoon/Source/Protocol/MainContext/Inventory.ts";

const P52: &str =
	"Element/Cocoon/Source/Protocol/MainContext/Type/Classifier.ts";

const P53: &str = "Element/Cocoon/Source/Protocol/MainContext/Type/Handler.ts";

const P54: &str = "Element/Cocoon/Source/Protocol/MainContext/Type/Kind.ts";

const P55: &str =
	"Element/Cocoon/Source/Protocol/MainContext/Type/RelayHook.ts";

const P56: &str =
	"Element/Cocoon/Source/Protocol/MainContext/Type/TelemetryHook.ts";

const P57: &str =
	"Element/Cocoon/Source/Protocol/Ownership/ExtHostFrameOwnership.ts";

const P58: &str =
	"Element/Cocoon/Source/Protocol/Ownership/MainThreadEffect.ts";

const P59: &str =
	"Element/Cocoon/Source/Protocol/Ownership/SurfaceDescriptorOwnership.ts";

const P60: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Capture/WaitForEvents.ts";

const P61: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Codec/EncodeResponse.ts";

const P62: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Flow/Classify.ts";

const P63: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Flow/CreateScheduler.ts";

const P64: &str = "Element/Cocoon/Source/Protocol/Relay/Function/Flow/Interface/FlowRequest.ts";

const P65: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Method/RelayParameters.ts";

const P66: &str = "Element/Cocoon/Source/Protocol/Relay/Function/Queue/CreatePendingPromise.ts";

const P67: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Transport/AcquireSession.ts";

const P68: &str = "Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelayFailure.ts";

const P69: &str =
	"Element/Cocoon/Source/Protocol/Relay/Function/Transport/SendRequest.ts";

const P70: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/DecodedRequest.ts";

const P71: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/DecodedResponse.ts";

const P72: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/DecorationProviderEntry.ts";

const P73: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/LocalCallResult.ts";

const P74: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/RelayOptions.ts";

const P75: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/TaskProviderEntry.ts";

const P76: &str =
	"Element/Cocoon/Source/Protocol/Relay/Interface/URIHandlerEntry.ts";

const P77: &str = "Element/Cocoon/Source/Protocol/Relay/Type/RelayHook.ts";

const P78: &str =
	"Element/Cocoon/Source/Protocol/Relay/Type/ShowTextDocumentResolver.ts";

const P79: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/AwaitRendererReply.ts";

const P80: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/CreateReplyError.ts";

const P81: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/DecodeRendererReply.ts";

const P82: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/ReadExtHostFrameHeader.ts";

const P83: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/ResetReplyRouting.ts";

const P84: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/ResolveReplyDisposition.ts";

const P85: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/ResolveSurfaceReplyRoute.ts";

const P86: &str =
	"Element/Cocoon/Source/Protocol/Reply/Function/RouteRendererFrame.ts";

const P87: &str =
	"Element/Cocoon/Source/Protocol/Reply/Interface/ExtHostRequestContext.ts";

const P88: &str =
	"Element/Cocoon/Source/Protocol/Reply/Interface/PendingRendererReply.ts";

const P89: &str =
	"Element/Cocoon/Source/Protocol/Reply/Interface/ReplyEnvelope.ts";

const P90: &str =
	"Element/Cocoon/Source/Protocol/Reply/Interface/ReplyRoute.ts";

const P91: &str = "Element/Cocoon/Source/Protocol/Reply/Value/ReplyState.ts";

const P92: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/LanguageFeatureRoute.ts";

const P93: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseCancellationToken.ts";

const P94: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseConfigurationMirror.ts";

const P95: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseDispatcher.ts";

const P96: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseEditorMirror.ts";

const P97: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseQuickInputMirror.ts";

const P98: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseQuickInputSession.ts";

const P99: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseRegistry.ts";

const P100: &str =
	"Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseRoute.ts";

const P101: &str =
	"Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseState.ts";

const P102: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseTaskMirror.ts";

const P103: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseTerminalMirror.ts";

const P104: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseWebviewMirror.ts";

const P105: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseWebviewRecord.ts";

const P106: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/ReverseWorkspaceMirror.ts";

const P107: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Interface/TaskFlowProviderRef.ts";

const P108: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Type/ReverseTerminalPhase.ts";

const P109: &str = "Element/Cocoon/Source/Protocol/Reverse/Contract/Type/ReverseWorkspacePhase.ts";

const P110: &str = "Element/Cocoon/Source/Protocol/Reverse/Core/Dispatch/Function/CreateGeneratedRoutes.ts";

const P111: &str = "Element/Cocoon/Source/Protocol/Reverse/Core/Registry/Function/CreateReverseRegistry.ts";

const P112: &str = "Element/Cocoon/Source/Protocol/Reverse/Language/Feature/Function/RetryMissingDocument.ts";

const P113: &str = "Element/Cocoon/Source/Protocol/Reverse/SCM/History/Value/SCMHistoryMethodTable.ts";

const P114: &str = "Element/Cocoon/Source/Protocol/Reverse/Workbench/State/WorkbenchCallbackAliases.ts";

const P115: &str = "Element/Cocoon/Source/Protocol/ReverseDefaults/Function/WaitForExtensionHostStorageFlush.ts";

const P116: &str =
	"Element/Cocoon/Source/Protocol/ReverseDefaults/Interface/BridgeRuntime.ts";

const P117: &str = "Element/Cocoon/Source/Protocol/ReverseDefaults/Interface/ExtensionHostLifecycleSnapshotShape.ts";

const P118: &str =
	"Element/Cocoon/Source/Protocol/ReverseDefaults/Interface/LifecycleCell.ts";

const P119: &str = "Element/Cocoon/Source/Protocol/ReverseDefaults/Type/ExtensionHostLifecycleState.ts";

const P120: &str =
	"Element/Cocoon/Source/Protocol/RunLog/Function/CreateRunIdentity.ts";

const P121: &str = "Element/Cocoon/Source/Protocol/RunLog/Function/InstallRunScopedExtensionHostLog.ts";

const P122: &str =
	"Element/Cocoon/Source/Protocol/RunLog/Function/PrepareRunLog.ts";

const P123: &str = "Element/Cocoon/Source/Protocol/RunLog/Function/RewriteExthostLoggerResource.ts";

const P124: &str =
	"Element/Cocoon/Source/Protocol/RunLog/Interface/RunIdentity.ts";

const P125: &str =
	"Element/Cocoon/Source/Protocol/RunLog/Interface/RunLogRecord.ts";

const P126: &str = "Element/Cocoon/Source/Protocol/RunLog.ts";

const P127: &str = "Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts";

const P128: &str = "Element/Cocoon/Source/Protocol/Server/Function/Notification/CoalesceSCMFrame.ts";

const P129: &str = "Element/Cocoon/Source/Protocol/Server/Function/Notification/RelayNotificationToMountain.ts";

const P130: &str =
	"Element/Cocoon/Source/Protocol/Server/Interface/DecodedCancelOperation.ts";

const P131: &str =
	"Element/Cocoon/Source/Protocol/Server/Interface/DecodedEnvelope.ts";

const P132: &str =
	"Element/Cocoon/Source/Protocol/Server/Interface/DecodedNotification.ts";

const P133: &str =
	"Element/Cocoon/Source/Protocol/Server/Interface/ExtHostSink.ts";

const P134: &str = "Element/Cocoon/Source/Protocol/Server/Interface/MountainRequestCancellationToken.ts";

const P135: &str =
	"Element/Cocoon/Source/Protocol/Server/Type/MountainNotificationHandler.ts";

const P136: &str =
	"Element/Cocoon/Source/Protocol/Server/Type/MountainRequestHandler.ts";

const P137: &str =
	"Element/Cocoon/Source/Protocol/Server/Value/SCMRelayState.ts";

const P138: &str =
	"Element/Cocoon/Source/Protocol/Socket/Interface/Listener.ts";

const P139: &str =
	"Element/Cocoon/Source/Protocol/Socket/Interface/TransportSelection.ts";

const P140: &str =
	"Element/Cocoon/Source/Protocol/Socket/Type/SocketSelection.ts";

const P141: &str = "Element/Cocoon/Source/Protocol/Tiles/Interface/Tile.ts";

const P142: &str = "Element/Cocoon/Source/Protocol/Tiles/Type/Kind.ts";

const P143: &str =
	"Element/Cocoon/Source/Protocol/Validation/CreateFrameQuarantine.ts";

const P144: &str =
	"Element/Cocoon/Source/Protocol/Validation/FrameDiagnostic.ts";

const P145: &str = "Element/Cocoon/Source/Protocol/Validation/FrameLimit.ts";

const P146: &str =
	"Element/Cocoon/Source/Protocol/Validation/FrameQuarantineRecord.ts";

const P147: &str =
	"Element/Cocoon/Source/Protocol/Validation/ValidatedExtHostFrame.ts";

const P148: &str =
	"Element/Cocoon/Source/Protocol/Validation/ValidateExtHostFrame.ts";

const P149: &str =
	"Element/Cocoon/Source/Telemetry/Configuration/Type/Configuration.ts";

const P150: &str =
	"Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts";

const P151: &str =
	"Element/Cocoon/Source/Telemetry/OTLPBridge/Type/SpanAttributes.ts";

const P152: &str = "Element/Cocoon/Source/Utility/Land/Fix/Log.ts";

const P153: &str = "Element/Cocoon/Test/DropFileData.test.ts";

const P154: &str = "Element/Cocoon/Test/Fixtures/Rest/vs/base/common/buffer.js";

const P155: &str =
	"Element/Cocoon/Test/Fixtures/Rest/vs/base/parts/ipc/common/ipc.net.js";

const P156: &str =
	"Element/Cocoon/Test/Fixtures/Rest/vs/base/parts/ipc/node/ipc.net.js";

const P157: &str = "Element/Cocoon/Test/Fixtures/Rest/vs/workbench/services/extensions/common/rpcProtocol.js";

const P158: &str = "Element/Cocoon/Test/Latency.test.ts";

const P159: &str = "Element/Cocoon/Test/Markers.test.ts";

const P160: &str = "Element/Cocoon/Test/MeasureOwnershipRouting.test.ts";

const P161: &str = "Element/Cocoon/Test/Protocol/ReactorProtocolParity.test.ts";

const P162: &str = "Element/Cocoon/Test/Protocol/ReverseAudit.test.ts";

const P163: &str = "Element/Cocoon/Test/Protocol/ReverseRegistry.test.ts";

const P164: &str = "Element/Cocoon/Test/Protocol/ReverseRoutes.test.ts";

const P165: &str = "Element/Cocoon/Test/Protocol/ValidateExtHostFrame.test.ts";

const P166: &str = "Element/Cocoon/Test/RelayIntegration.test.ts";

const P167: &str = "Element/Cocoon/Test/Reverse.test.ts";

const P168: &str = "Element/Cocoon/Test/ReverseDefaults.test.ts";

const P169: &str = "Element/Cocoon/Test/RunLog.test.ts";

const P170: &str = "Element/Cocoon/Test/URIPathConsolidation.test.ts";

const P171: &str = "Element/Sky/astro.config.ts";

const P172: &str = "Element/Sky/Source/env.d.ts";

const P173: &str =
	"Element/Sky/Source/Function/CSP/Type/ContentSecurityPolicyDirective.ts";

const P174: &str =
	"Element/Sky/Source/Function/CSP/Type/ContentSecurityPolicyTable.ts";

const P175: &str = "Element/Sky/Source/Function/Generated/SkyChannels.ts";

const P176: &str =
	"Element/Sky/Source/Function/Polyfill/Host/Type/HostInvokeFn.ts";

const P177: &str =
	"Element/Sky/Source/Function/Polyfill/Tauri/Function/TauriInvoke.ts";

const P178: &str =
	"Element/Sky/Source/Function/RestBundle/Function/ReadRestBundle.ts";

const P179: &str = "Element/Sky/Source/Function/RestBundle/Type/RuntimeInfo.ts";

const P180: &str = "Element/Sky/Source/Function/RestBundle/Type/State.ts";

const P181: &str = "Element/Sky/Source/Function/Sky/Bridge/BuildOpenArg.ts";

const P182: &str =
	"Element/Sky/Source/Function/Sky/Bridge/CelDispatchTracking.ts";

const P183: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Correlation/Type/Cancellation.ts";

const P184: &str = "Element/Sky/Source/Function/Sky/Bridge/Correlation/Type/CancellationTokenLike.ts";

const P185: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Correlation/Type/InvokeFn.ts";

const P186: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Correlation/Type/InvokeLike.ts";

const P187: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts";

const P188: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Function/RendererBridgeKind.ts";

const P189: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Function/SelectRendererBridge.ts";

const P190: &str = "Element/Sky/Source/Function/Sky/Bridge/Function.ts";

const P191: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallAccessibility.ts";

const P192: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallBootMarks.ts";

const P193: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallCommands.ts";

const P194: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallComments.ts";

const P195: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts";

const P196: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts";

const P197: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts";

const P198: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts";

const P199: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallFanOut.ts";

const P200: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallIconThemes.ts";

const P201: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts";

const P202: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageTokenization.ts";

const P203: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallNotebooks.ts";

const P204: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts";

const P205: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts";

const P206: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallTasksAndDecorations.ts";

const P207: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallTaskService.ts";

const P208: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts";

const P209: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallTreeView/Interface/CelTreeViewDescriptor.ts";

const P210: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallTreeView/Type/CelServices.ts";

const P211: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallUIRequests.ts";

const P212: &str = "Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts";

const P213: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Interface/gRPCRendererClient.ts";

const P214: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Interface/RendererBridge.ts";

const P215: &str = "Element/Sky/Source/Function/Sky/Bridge/Notification.ts";

const P216: &str = "Element/Sky/Source/Function/Sky/Bridge/Progress.ts";

const P217: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Relay/Type/Handler.ts";

const P218: &str = "Element/Sky/Source/Function/Sky/Bridge/ReplayEvents.ts";

const P219: &str = "Element/Sky/Source/Function/Sky/Bridge/ServiceReadiness.ts";

const P220: &str = "Element/Sky/Source/Function/Sky/Bridge/Services.d.ts";

const P221: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts";

const P222: &str = "Element/Sky/Source/Function/Sky/Bridge/Services.Table.ts";

const P223: &str = "Element/Sky/Source/Function/Sky/Bridge/StructuredError.ts";

const P224: &str =
	"Element/Sky/Source/Function/Sky/Bridge/SurfaceDescriptorBridge.ts";

const P225: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Type/RendererBridgeInvoke.ts";

const P226: &str =
	"Element/Sky/Source/Function/Sky/Bridge/Type/RendererBridgeListen.ts";

const P227: &str = "Element/Sky/Source/Function/Sky/Bridge.ts";

const P228: &str =
	"Element/Sky/Source/Function/SmokeTest/Auto/Diagnose/Input.ts";

const P229: &str =
	"Element/Sky/Source/Function/SmokeTest/Run/Command/Catalog/Smoke/Test.ts";

const P230: &str = "Element/Sky/Source/Generated/Asset/Themes.ts";

const P231: &str =
	"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Diagnostics.ts";

const P232: &str =
	"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/LanguageFeatures.ts";

const P233: &str =
	"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/MethodRows.ts";

const P234: &str =
	"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Shared.ts";

const P235: &str = "Element/Sky/Source/Generated/DTO/Authentication.d.ts";

const P236: &str = "Element/Sky/Source/Generated/DTO/Chat.d.ts";

const P237: &str = "Element/Sky/Source/Generated/DTO/Comments.d.ts";

const P238: &str = "Element/Sky/Source/Generated/DTO/Configuration.d.ts";

const P239: &str = "Element/Sky/Source/Generated/DTO/Debug.d.ts";

const P240: &str = "Element/Sky/Source/Generated/DTO/Decoration.d.ts";

const P241: &str = "Element/Sky/Source/Generated/DTO/Diagnostic.d.ts";

const P242: &str = "Element/Sky/Source/Generated/DTO/Document.d.ts";

const P243: &str = "Element/Sky/Source/Generated/DTO/DTO.d.ts";

const P244: &str = "Element/Sky/Source/Generated/DTO/FileSystem.d.ts";

const P245: &str = "Element/Sky/Source/Generated/DTO/IPC.d.ts";

const P246: &str = "Element/Sky/Source/Generated/DTO/LanguageFeature.d.ts";

const P247: &str = "Element/Sky/Source/Generated/DTO/LanguageModel.d.ts";

const P248: &str = "Element/Sky/Source/Generated/DTO/Localization.d.ts";

const P249: &str = "Element/Sky/Source/Generated/DTO/Notebook.d.ts";

const P250: &str = "Element/Sky/Source/Generated/DTO/Progress.d.ts";

const P251: &str =
	"Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts";

const P252: &str = "Element/Sky/Source/Generated/DTO/StatusBar.d.ts";

const P253: &str = "Element/Sky/Source/Generated/DTO/Storage.d.ts";

const P254: &str = "Element/Sky/Source/Generated/DTO/Tasks.d.ts";

const P255: &str = "Element/Sky/Source/Generated/DTO/Testing.d.ts";

const P256: &str = "Element/Sky/Source/Generated/DTO/TreeView.d.ts";

const P257: &str = "Element/Sky/Source/Generated/DTO/UserInterface.d.ts";

const P258: &str = "Element/Sky/Source/Generated/DTO/Webview.d.ts";

const P259: &str = "Element/Sky/Source/Generated/DTO/Window.d.ts";

const P260: &str = "Element/Sky/Source/Generated/DTO/Workspace.d.ts";

const P261: &str = "Element/Sky/Source/Generated/NLS/Locales.ts";

const P262: &str = "Element/Sky/Source/Generated/NLS/PackageBundles.ts";

const P263: &str = "Element/Sky/Source/Shell/Node/Type/NodeShell.ts";

const P264: &str = "Element/Sky/Source/Shell/Node.ts";

const P265: &str = "Element/Sky/Source/Shell/RouteShell/Derive/PackForRoute.ts";

const P266: &str =
	"Element/Sky/Source/Shell/RouteShell/Derive/ShellForRoute.ts";

const P267: &str = "Element/Sky/Source/Shell/RouteShell/Type/Embedder.ts";

const P268: &str = "Element/Sky/Source/Shell/RouteShell/Type/PackName.ts";

const P269: &str = "Element/Sky/Source/Shell/RouteShell/Type/ShellRow.ts";

const P270: &str = "Element/Sky/Source/Shell/RouteShell/Type/Variant.ts";

const P271: &str = "Element/Sky/Source/Shell/RouteShell/Type/WorkbenchType.ts";

const P272: &str = "Element/Sky/Source/Types/Upstream/Platform.d.ts";

const P273: &str = "Element/Sky/Source/Types/Upstream/URI.d.ts";

const P274: &str =
	"Element/Sky/Source/Workbench/Boot/Function/AdvanceWorkbenchLifecycle.ts";

const P275: &str =
	"Element/Sky/Source/Workbench/Boot/Function/WaitForHostInvoke.ts";

const P276: &str =
	"Element/Sky/Source/Workbench/Boot/Function/WaitForServices.ts";

const P277: &str =
	"Element/Sky/Source/Workbench/Boot/Function/WaitForTauriInvoke.ts";

const P278: &str = "Element/Sky/Source/Workbench/Boot/Type/InstalledHost.ts";

const P279: &str = "Element/Sky/Source/Workbench/Boot/Type/InvokeFn.ts";

const P280: &str =
	"Element/Sky/Source/Workbench/BrowserProxy/Services/Proxy.ts";

const P281: &str = "Element/Sky/Source/Workbench/BrowserProxy/Workbench.ts";

const P282: &str = "Element/Sky/Source/Workbench/Electron/OTelBridge.ts";

const P283: &str = "Element/Sky/Source/Workbench/Electron/Traceparent/Bridge/Type/TraceContext.ts";

const P284: &str = "Element/Sky/Source/Workbench/TestHarness/vendor/mocha.js";

const P285: &str = "Element/Sky/Test/AccessibilityParity.test.ts";

const P286: &str = "Element/Sky/Test/AlertFallback.test.ts";

const P287: &str = "Element/Sky/Test/FakeBridge/Class/FakeEmitter.ts";

const P288: &str = "Element/Sky/Test/FakeBridge/Interface/FakeBridge.ts";

const P289: &str = "Element/Sky/Test/FakeBridge/Type/FakeDispatchedEvent.ts";

const P290: &str = "Element/Sky/Test/FakeBridge/Type/FakeEventTarget.ts";

const P291: &str = "Element/Sky/Test/FakeBridge/Type/FakeTauriCall.ts";

const P292: &str = "Element/Sky/Test/Progress.test.ts";

const P293: &str = "Element/Sky/Test/RendererBridge.test.ts";

const P301: &str = "Element/Wind/Source/Configuration/Defines.ts";

const P302: &str =
	"Element/Wind/Source/Configuration/Route/Contract/MappingRow.ts";

const P303: &str = "Element/Wind/Source/Configuration/Route/Contract/Route.ts";

const P304: &str =
	"Element/Wind/Source/Configuration/Route/Contract/RouteAxes.ts";

const P305: &str =
	"Element/Wind/Source/Configuration/Route/Contract/RouteShape.ts";

const P306: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/CompileValue.ts";

const P307: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/ExtensionHostValue.ts";

const P308: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/HostMode.ts";

const P309: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/ShellValue.ts";

const P310: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/TransportValue.ts";

const P311: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/WindowMode.ts";

const P312: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/WorkbenchValue.ts";

const P313: &str =
	"Element/Wind/Source/Configuration/Route/Dimension/WorkspaceMode.ts";

const P314: &str =
	"Element/Wind/Source/Configuration/Route/Plan/RendererPlanType.ts";

const P315: &str =
	"Element/Wind/Source/Configuration/Route/Plan/TransportSelection.ts";

const P316: &str =
	"Element/Wind/Source/Configuration/RouteCatalog/Type/CatalogEntry.ts";

const P317: &str =
	"Element/Wind/Source/Configuration/RouteCatalog/Type/CatalogShape.ts";

const P318: &str =
	"Element/Wind/Source/Configuration/RouteCatalog/Type/CatalogStatus.ts";

const P319: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/FileExistsError.ts";

const P320: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/FileNotFoundError.ts";

const P321: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/FileSystemProviderError.ts";

const P322: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/InvalidPathError.ts";

const P323: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/NotSupportedError.ts";

const P324: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/PermissionError.ts";

const P325: &str = "Element/Wind/Source/FileSystem/Error/FileSystemProviderError/Class/UnknownFileSystemError.ts";

const P326: &str = "Element/Wind/Source/FileSystem/Implementation/FileSystemProviderImplementation.ts";

const P327: &str =
	"Element/Wind/Source/FileSystem/Implementation/WatchRegistry.ts";

const P328: &str =
	"Element/Wind/Source/FileSystem/Interface/FileSystemProvider.ts";

const P329: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Error/FileSystemError.ts";

const P330: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Error/FileSystemErrorCode.ts";

const P331: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Interface/IDisposable.ts";

const P332: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Interface/IFileSystemProvider.ts";

const P333: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Interface/IFileWriteOptions.ts";

const P334: &str =
	"Element/Wind/Source/FileSystem/Type/FileSystemType/Interface/IStat.ts";

const P335: &str = "Element/Wind/Source/FileSystem/Type/FileSystemType/Interface/IWatchOptions.ts";

const P336: &str = "Element/Wind/Source/Function/Install/Function/CreateProcess/ISandboxConfiguration.ts";

const P337: &str = "Element/Wind/Source/Function/Install/Function/CreateProcess/ISandboxNodeProcess.ts";

const P338: &str = "Element/Wind/Source/Function/Install/Function/Platform.ts";

const P339: &str =
	"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts";

const P340: &str =
	"Element/Wind/Source/Function/MessagePort/AcquireExtensionHostPort.ts";

const P341: &str =
	"Element/Wind/Source/Function/MessagePort/ExtensionHostSession.ts";

const P342: &str = "Element/Wind/Source/IPC/ChannelEvent.ts";

const P344: &str =
	"Element/Wind/Source/IPC/CoverageUnavailable/CoverageUnavailableError.ts";

const P345: &str =
	"Element/Wind/Source/IPC/CoverageUnavailable/CoverageUnavailableReport.ts";

const P346: &str =
	"Element/Wind/Source/IPC/FileSystemError/FileSystemErrorMark.ts";

const P347: &str = "Element/Wind/Source/IPC/Generated/ChannelEvent.ts";

const P348: &str = "Element/Wind/Source/Preload.ts";

const P349: &str = "Element/Wind/Source/Registry/Tiles/Type/Kind.ts";

const P350: &str = "Element/Wind/Source/Registry/Tiles/Type/Tile.ts";

const P351: &str =
	"Element/Wind/Source/Service/Correlation/Class/CancelledError.ts";

const P352: &str = "Element/Wind/Source/Service/Correlation/Function/RequestWithCancellation.ts";

const P353: &str =
	"Element/Wind/Source/Service/Correlation/Type/Cancellation.ts";

const P354: &str =
	"Element/Wind/Source/Service/Correlation/Type/CancellationTokenLike.ts";

const P355: &str = "Element/Wind/Source/Service/Correlation/Type/InvokeFn.ts";

const P356: &str = "Element/Wind/Source/Service/Correlation/Type/Outcome.ts";

const P357: &str =
	"Element/Wind/Source/Service/DisposableLeakTracker/Type/WarnLogger.ts";

const P358: &str = "Element/Wind/Source/Service/gRPCChannelClient/Client/CreategRPCChannelClient.ts";

const P359: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCCallOptions.ts";

const P360: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCChannel.ts";

const P361: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCChannelClient.ts";

const P362: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCChannelClientOptions.ts";

const P363: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCChannelEvent.ts";

const P364: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCStreamHandlers.ts";

const P365: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCStreamSession.ts";

const P366: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCSubscription.ts";

const P367: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Channel/gRPCWatchEvent.ts";

const P368: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCBidiStream.ts";

const P369: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCRequestOptions.ts";

const P370: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCServerStream.ts";

const P371: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCTransport.ts";

const P372: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCTransportStrategy.ts";

const P373: &str = "Element/Wind/Source/Service/gRPCChannelClient/Contract/Transport/gRPCUnaryResult.ts";

const P374: &str =
	"Element/Wind/Source/Service/gRPCChannelClient/Error/RendererRPCError.ts";

const P375: &str =
	"Element/Wind/Source/Service/gRPCChannelClient/Support/RequestSignal.ts";

const P376: &str = "Element/Wind/Source/Service/MistWebSocketTransport/Error/MistTimeoutError.ts";

const P377: &str =
	"Element/Wind/Source/Service/MistWebSocketTransport/State.ts";

const P378: &str =
	"Element/Wind/Source/Service/OfflineCache/Function/IsOffline.ts";

const P379: &str = "Element/Wind/Source/Service/OfflineCache/Type/ServiceWorkerContainerLike.ts";

const P380: &str = "Element/Wind/Source/Service/RendererRegistry/Function/CreateRendererRegistry.ts";

const P381: &str = "Element/Wind/Source/Service/RendererRegistry/Function/DefaultRendererFactory.ts";

const P382: &str =
	"Element/Wind/Source/Service/RendererRegistry/Type/RendererFactory.ts";

const P383: &str =
	"Element/Wind/Source/Service/RendererRegistry/Type/RendererRegistry.ts";

const P384: &str =
	"Element/Wind/Source/Service/RendererRegistry/Type/RendererScope.ts";

const P385: &str =
	"Element/Wind/Source/Service/RendererRegistry/Type/RendererService.ts";

const P386: &str = "Element/Wind/Source/Service/ServerWebSocketClient/Function/ServerWebSocketFactory.ts";

const P387: &str = "Element/Wind/Source/Service/ServerWebSocketClient/Type/ServerWebSocketClient.ts";

const P388: &str = "Element/Wind/Source/Service/ServerWebSocketClient/Type/ServerWebSocketOptions.ts";

const P389: &str = "Element/Wind/Source/Service/ServerWebSocketClient/Type/WebSocketConstructor.ts";

const P390: &str =
	"Element/Wind/Source/Service/ServerWebSocketClient/Type/WebSocketLike.ts";

const P391: &str = "Element/Wind/Source/Service/ServerWebSocketClient/Type/WebSocketSocketAdapter.ts";

const P392: &str = "Element/Wind/Source/Service/TauriChannelClient/Function/CreateTauriChannelProtocol.ts";

const P393: &str =
	"Element/Wind/Source/Service/TauriChannelClient/Type/ChannelInvoke.ts";

const P394: &str =
	"Element/Wind/Source/Service/TauriChannelClient/Type/ChannelListen.ts";

const P395: &str =
	"Element/Wind/Source/Service/TauriChannelClient/Type/TauriChannelClient.ts";

const P396: &str =
	"Element/Wind/Source/Service/TauriChannelClient/Type/TauriChannelHandle.ts";

const P397: &str = "Element/Wind/Source/Service/TauriChannelClient/Type/TauriChannelOptions.ts";

const P398: &str = "Element/Wind/Source/Service/TauriChannelClient/Type/TauriChannelProtocol.ts";

const P399: &str = "Element/Wind/Source/Service/TauriMainProcessService/Dispatch/TauriMountainDispatch.ts";

const P400: &str = "Element/Wind/Source/Service/TauriMainProcessService/Service/TauriChannel.ts";

const P401: &str = "Element/Wind/Source/Service/TauriMainProcessService/Service/TauriMainProcessService.ts";

const P402: &str =
	"Element/Wind/Source/Service/TauriMainProcessService/State.ts";

const P403: &str =
	"Element/Wind/Source/Service/TauriMainProcessService/Type/IChannel.ts";

const P404: &str =
	"Element/Wind/Source/Service/TauriMainProcessService/Type/VSCodeEvent.ts";

const P405: &str = "Element/Wind/Source/Shim/AsyncProxy.ts";

const P406: &str =
	"Element/Wind/Source/Shim/QuickInputRedirect/Interface/InputBoxLike.ts";

const P407: &str = "Element/Wind/Source/Shim/QuickInputRedirect/Interface/InputBoxOptionsLike.ts";

const P408: &str = "Element/Wind/Source/Shim/QuickInputRedirect/Interface/QuickInputServiceLike.ts";

const P409: &str = "Element/Wind/Source/Shim/QuickInputRedirect/Interface/QuickPickItemLike.ts";

const P410: &str =
	"Element/Wind/Source/Shim/QuickInputRedirect/Interface/QuickPickLike.ts";

const P411: &str = "Element/Wind/Source/Shim/QuickInputRedirect/Interface/QuickPickOptionsLike.ts";

const P412: &str = "Element/Wind/Source/Shim/RedirectBus.ts";

const P413: &str = "Element/Wind/Source/Shim/SwallowMap.ts";

const P414: &str = "Element/Wind/Source/Shim/Type/FlowDirection.ts";

const P415: &str = "Element/Wind/Source/Shim/Type/RedirectHandler.ts";

const P416: &str = "Element/Wind/Source/Shim/Type/RedirectTarget.ts";

const P417: &str = "Element/Wind/Source/Shim/Type/ShimEvent.ts";

const P418: &str = "Element/Wind/Source/Shim/Type/ShimLevel.ts";

const P419: &str = "Element/Wind/Source/Shim/Type/SwallowAction.ts";

const P420: &str = "Element/Wind/Source/Shim/Type/SwallowDecision.ts";

const P421: &str = "Element/Wind/Source/Shim/Type/SwallowRule.ts";

const P422: &str =
	"Element/Wind/Source/Transport/Codec/Connect/ConnectEndStream.ts";

const P423: &str =
	"Element/Wind/Source/Transport/Codec/Connect/ConnectStreamError.ts";

const P424: &str = "Element/Wind/Source/Transport/Codec/Frame/DrainedFrames.ts";

const P425: &str = "Element/Wind/Source/Transport/Codec/Frame/FramedMessage.ts";

const P426: &str =
	"Element/Wind/Source/Transport/Codec/gRPCWeb/gRPCWebTrailers.ts";

const P427: &str = "Element/Wind/Source/Transport/Codec/Message/Type/CancelOperationRequest.ts";

const P428: &str =
	"Element/Wind/Source/Transport/Codec/Message/Type/Envelope.ts";

const P429: &str =
	"Element/Wind/Source/Transport/Codec/Message/Type/GenericNotification.ts";

const P430: &str =
	"Element/Wind/Source/Transport/Codec/Message/Type/GenericRequest.ts";

const P431: &str =
	"Element/Wind/Source/Transport/Codec/Message/Type/GenericResponse.ts";

const P432: &str =
	"Element/Wind/Source/Transport/Codec/Message/Type/RPCError.ts";

const P433: &str = "Element/Wind/Source/Transport/Codec/Status/gRPCError.ts";

const P434: &str =
	"Element/Wind/Source/Transport/Codec/Support/FieldVisitor.ts";

const P435: &str = "Element/Wind/Source/Transport/Codec/Support/Writer.ts";

const P436: &str =
	"Element/Wind/Source/Transport/MountainDispatch/MountainDispatch.ts";

const P437: &str =
	"Element/Wind/Source/Transport/MountainDispatch/MountainDispatchOptions.ts";

const P438: &str = "Element/Wind/Source/Transport/MountainDispatch/MountainDispatchSubscription.ts";

const P439: &str =
	"Element/Wind/Source/Types/Error/ConfigurationNotReadyError.ts";

const P440: &str = "Element/Wind/Source/Types/Error/IPCChannelError.ts";

const P441: &str = "Element/Wind/Source/Types/Error/SandboxNotReadyError.ts";

const P442: &str = "Element/Wind/Source/Types/Interface/IPCMessagePort.ts";

const P443: &str = "Element/Wind/Source/Types/Interface/IPCRenderer.ts";

const P444: &str = "Element/Wind/Source/Types/Interface/ISandboxConfiguration/ISandboxConfiguration.ts";

const P445: &str =
	"Element/Wind/Source/Types/Interface/ISandboxConfiguration/Workspace.ts";

const P446: &str = "Element/Wind/Source/Types/Interface/ProcessEnvironment.ts";

const P447: &str = "Element/Wind/Source/Types/Interface/SandboxContext.ts";

const P448: &str = "Element/Wind/Source/Types/Interface/SandboxGlobals.ts";

const P449: &str = "Element/Wind/Source/Types/Interface/SandboxNodeProcess/ProcessMemoryInfo.ts";

const P450: &str = "Element/Wind/Source/Types/Interface/SandboxNodeProcess/SandboxNodeProcess.ts";

const P451: &str = "Element/Wind/Source/Types/Interface/WebFrame.ts";

const P452: &str = "Element/Wind/Source/Types/Interface/WebUtils.ts";

const P453: &str =
	"Element/Wind/Source/Types/Rest/Generated/base/common/path.d.ts";

const P454: &str =
	"Element/Wind/Source/Types/Rest/Generated/base/common/platform.d.ts";

const P455: &str =
	"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts";

const P456: &str = "Element/Wind/Source/Types/Rest/Generated/nls.d.ts";

const P457: &str = "Element/Wind/Source/Types/Type/IPCMessage.ts";

const P458: &str = "Element/Wind/Source/Types/Type/IPCRendererEvent.ts";

const P459: &str =
	"Element/Wind/Source/Types/Upstream/FileSystemProviderErrorCode.d.ts";

const P460: &str = "Element/Wind/Source/Types/Upstream/Glob.d.ts";

const P461: &str = "Element/Wind/Source/Utility/Tier.ts";

const P462: &str = "Element/Wind/Source/Workbench/Implementation/WorkbenchIntegrationImplementation.ts";

const P463: &str =
	"Element/Wind/Source/Workbench/Interface/WorkbenchIntegrationService.ts";

const P464: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Configuration/ProviderRegistrationResult.ts";

const P465: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Configuration/WorkbenchDiagnostics.ts";

const P466: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Configuration/WorkbenchIntegrationConfig.ts";

const P467: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Configuration/WorkspaceContext.ts";

const P468: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Error/WorkbenchIntegrationError.ts";

const P469: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/Error/WorkbenchIntegrationErrorCode.ts";

const P470: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/State/WorkbenchInitState.ts";

const P471: &str = "Element/Wind/Source/Workbench/Type/WorkbenchIntegrationType/State/WorkbenchState.ts";

const P472: &str = "Element/Wind/Test/DisposableLeakTracker.test.ts";

const P473: &str = "Element/Wind/Test/ExtensionHostPort.test.ts";

const P474: &str = "Element/Wind/Test/gRPCChannelClient.test.ts";

const P475: &str = "Element/Wind/Test/MistTransport.test.ts";

const P476: &str = "Element/Wind/Test/NativeH2Transport.test.ts";

const P477: &str = "Element/Wind/Test/ServerWebSocketClient.test.ts";

const P478: &str = "Element/Wind/Test/ShimInterceptors.test.ts";

const P479: &str = "Element/Wind/Test/VinegRPCRoute.test.ts";

const P480: &str = "Element/Wind/Test/WebSocketTier.test.ts";

const P481: &str = "Element/Worker/Source/Telemetry/Bridge/CaptureEvent.ts";

const P482: &str = "Element/Worker/Source/Worker/CSS/Load.ts";

const P483: &str = "Element/Worker/Source/Worker/Policy/WorkerApplication.ts";

const P484: &str = "Element/Worker/Source/Worker/Policy.ts";

const P485: &str = "Element/Worker/Source/Worker/Register.ts";

const P486: &str = "Element/Worker/Test/Register.test.ts";

const P487: &str = "Element/Worker/Test/Worker.test.ts";

const P488: &str = "Script/Test/lanes/browser.mjs";

const P489: &str = "Script/Test/lib/browser-cdp.mjs";

const P490: &str = "Script/Test/lib/browser-repl.mjs";

const P491: &str = "Script/Test/lib/manifest.mjs";

const P492: &str = "Script/Test/run.mjs";

const P493: &str =
	"Element/Cocoon/Test/DropFileData/Function/DecodeDropFileData.ts";

const P494: &str =
	"Element/Cocoon/Test/Latency/Interface/LiveServer.ts";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Hosting::Interface::HostingSelection::HostingSelection",

		CanonicalName: "HostingSelection",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Hosting::Type::HostingMode::Type",

		CanonicalName: "TypeHostingMode",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Lifecycle::Function::TerminateChild::Timer",

		CanonicalName: "Timer",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Lifecycle::Function::WatchParent::Timer",

		CanonicalName: "Timer",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Main::ProtocolModules",

		CanonicalName: "ProtocolModules",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Main::ServerExtHostModules",

		CanonicalName: "ServerExtHostModules",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Port::Interface::MessagePortLike::MessagePortLike",

		CanonicalName: "MessagePortLike",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Port::Interface::PortRunOptions::PortRunOptions",

		CanonicalName: "PortRunOptions",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Stdio::Function::ReadFrame::Frame",

		CanonicalName: "Frame",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Stdio::Interface::StdioRunOptions::StdioRunOptions",

		CanonicalName: "StdioRunOptions",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Entry::BrowserWorkerEntry::XMLHttpRequest",

		CanonicalName: "XMLHttpRequest",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::External,

		Classification: "External_Reviewed_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Entry::WorkerEntry::WorkerPort",

		CanonicalName: "WorkerPort",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Interface::WorkerEntrySelection::WorkerEntrySelection",

		CanonicalName: "WorkerEntrySelection",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Interface::WorkerRunOptions::WorkerRunOptions",

		CanonicalName: "WorkerRunOptions",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Bootstrap::Implementation::Cocoon::Worker::Type::WorkerEntryKind::Type",

		CanonicalName: "TypeWorkerEntryKind",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Interface::RelayPolicy::RelayPolicy",

		CanonicalName: "RelayPolicy",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Interface::RouteRecord::RouteRecord",

		CanonicalName: "RouteRecord",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Type::RelayTLS::Type",

		CanonicalName: "TypeRelayTLS",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Route::Type::RelayTransport::Type",

		CanonicalName: "TypeRelayTransport",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::HostingRow::HostingRow",

		CanonicalName: "HostingRow",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::TransportRow::TransportRow",

		CanonicalName: "TransportRow",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Interface::VariantRow::VariantRow",

		CanonicalName: "VariantRow",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::BuildModeName::Type",

		CanonicalName: "TypeBuildModeName",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::ContentVariantName::Type",

		CanonicalName: "TypeContentVariantName",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Configuration::Variants::Type::VariantName::Type",

		CanonicalName: "TypeVariantName",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Debug::Server::Interface::CommandHooks::CommandHooks",

		CanonicalName: "CommandHooks",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Debug::Server::Type::LayerMode::Type",

		CanonicalName: "TypeLayerMode",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Hooks::Enabled::Type::HookName::Type",

		CanonicalName: "TypeHookName",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Drive::Function::Drive::Clock",

		CanonicalName: "Clock",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowDocument::EditorFlowDocument",

		CanonicalName: "EditorFlowDocument",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowEditor::EditorFlowEditor",

		CanonicalName: "EditorFlowEditor",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowState::EditorFlowState",

		CanonicalName: "EditorFlowState",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowTab::EditorFlowTab",

		CanonicalName: "EditorFlowTab",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Interface::EditorFlowTabGroup::EditorFlowTabGroup",

		CanonicalName: "EditorFlowTabGroup",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Type::DocumentLifecyclePhase::Type",

		CanonicalName: "TypeDocumentLifecyclePhase",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Contract::Type::EditorLifecyclePhase::Type",

		CanonicalName: "TypeEditorLifecyclePhase",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::EditorFlow::Editor::Function::ResolveEditorIDForURI::Clock",

		CanonicalName: "Clock",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadOwner",

		CanonicalName: "MainThreadOwner",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadStockReply",

		CanonicalName: "MainThreadStockReply",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMountainReply",

		CanonicalName: "MainThreadMountainReply",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadEventForwarding",

		CanonicalName: "MainThreadEventForwarding",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadSideEffect",

		CanonicalName: "MainThreadSideEffect",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadOrigin",

		CanonicalName: "MainThreadOrigin",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRefreshRoute",

		CanonicalName: "MainThreadRefreshRoute",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadProviderIDOwner",

		CanonicalName: "MainThreadProviderIDOwner",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadGuard",

		CanonicalName: "MainThreadGuard",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadParameterShape",

		CanonicalName: "MainThreadParameterShape",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadPayloadMapping",

		CanonicalName: "MainThreadPayloadMapping",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMethodRow",

		CanonicalName: "MainThreadMethodRow",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRawMethodContract",

		CanonicalName: "MainThreadRawMethodContract",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadShapeRow",

		CanonicalName: "MainThreadShapeRow",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadProtocolProvenanceRecord",

		CanonicalName: "MainThreadProtocolProvenanceRecord",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadPooledString",

		CanonicalName: "MainThreadPooledString",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadMethodRowValues",

		CanonicalName: "MainThreadMethodRowValues",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::MainThreadProtocol::MainThreadRawMethodContractValues",

		CanonicalName: "MainThreadRawMethodContractValues",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseAdapters::ReverseAdapterRow",

		CanonicalName: "ReverseAdapterRow",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseProtocol::ReverseProtocolProxyRow",

		CanonicalName: "ReverseProtocolProxyRow",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseProtocol::ReverseProtocolShapeRow",

		CanonicalName: "ReverseProtocolShapeRow",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Generated::ReverseRoutes::ReverseRouteRow",

		CanonicalName: "ReverseRouteRow",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Function::CreateHandshake::Timer",

		CanonicalName: "Timer",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::Handshake::Handshake",

		CanonicalName: "Handshake",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::HandshakeHooks::HandshakeHooks",

		CanonicalName: "HandshakeHooks",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Interface::HandshakeOptions::HandshakeOptions",

		CanonicalName: "HandshakeOptions",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Handshake::Type::Phase::Type",

		CanonicalName: "TypePhaseType",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Function::Product::BuildInitData::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Interface::InitDataLifecycle::InitDataLifecycle",

		CanonicalName: "InitDataLifecycle",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::InitData::Type::InitDataPhase::Type",

		CanonicalName: "TypeInitDataPhase",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Latency::Function::Measure::Clock",

		CanonicalName: "Clock",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Interface::Classification::Classification",

		CanonicalName: "Classification",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Interface::Ledger::Ledger",

		CanonicalName: "Ledger",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextShapeRow",

		CanonicalName: "MainContextShapeRow",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextMethodRow",

		CanonicalName: "MainContextMethodRow",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextShape",

		CanonicalName: "MainContextShape",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Inventory::MainContextMethod",

		CanonicalName: "MainContextMethod",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Classifier::Type",

		CanonicalName: "TypeClassifier",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Handler::Type",

		CanonicalName: "TypeHandlerType",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::Kind::Type",

		CanonicalName: "TypeKindTypeType",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::RelayHook::Type",

		CanonicalName: "TypeRelayHookType",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::MainContext::Type::TelemetryHook::Type",

		CanonicalName: "TypeTelemetryHook",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::ExtHostFrameOwnership::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::ExtHostFrameOwnership::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadMethodRow",

		CanonicalName: "MainThreadMethodRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadRawMethodContract",

		CanonicalName: "MainThreadRawMethodContract",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadEffectKind",

		CanonicalName: "MainThreadEffectKind",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::MainThreadEffect::MainThreadEffectExpectation",

		CanonicalName: "MainThreadEffectExpectation",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::SurfaceDescriptorRow",

		CanonicalName: "SurfaceDescriptorRow",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwner",

		CanonicalName: "MainThreadOwner",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwnershipOwner",

		CanonicalName: "MainThreadOwnershipOwner",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadClassification",

		CanonicalName: "MainThreadClassification",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadStockReply",

		CanonicalName: "MainThreadStockReply",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadMountainReply",

		CanonicalName: "MainThreadMountainReply",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadSideEffect",

		CanonicalName: "MainThreadSideEffect",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadEventForwarding",

		CanonicalName: "MainThreadEventForwarding",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOrigin",

		CanonicalName: "MainThreadOrigin",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadGuard",

		CanonicalName: "MainThreadGuard",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Ownership::SurfaceDescriptorOwnership::SurfaceDescriptorMeasurementRow",

		CanonicalName: "SurfaceDescriptorMeasurementRow",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Capture::WaitForEvents::Clock",

		CanonicalName: "Clock",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Capture::WaitForEvents::Timer",

		CanonicalName: "Timer",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Codec::EncodeResponse::RPCError",

		CanonicalName: "RPCError",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::Classify::FlowPlan",

		CanonicalName: "FlowPlan",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Clock",

		CanonicalName: "Clock",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Waiter",

		CanonicalName: "Waiter",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::Entry",

		CanonicalName: "Entry",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::CreateScheduler::SchedulerSnapshot",

		CanonicalName: "SchedulerSnapshot",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Flow::Interface::FlowRequest::FlowRequest",

		CanonicalName: "FlowRequest",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Method::RelayParameters::MainThreadPayloadMapping",

		CanonicalName: "MainThreadPayloadMapping",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Queue::CreatePendingPromise::Clock",

		CanonicalName: "Clock",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Queue::CreatePendingPromise::Timer",

		CanonicalName: "Timer",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::AcquireSession::SessionErrorListener",

		CanonicalName: "SessionErrorListener",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::CreateRelayFailure::RelayFailure",

		CanonicalName: "RelayFailure",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Function::Transport::SendRequest::Timer",

		CanonicalName: "Timer",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecodedRequest::DecodedRequest",

		CanonicalName: "DecodedRequest",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecodedResponse::DecodedResponse",

		CanonicalName: "DecodedResponse",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::DecorationProviderEntry::DecorationProviderEntry",

		CanonicalName: "DecorationProviderEntry",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::LocalCallResult::LocalCallResult",

		CanonicalName: "LocalCallResult",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::RelayOptions::RelayOptions",

		CanonicalName: "RelayOptions",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::TaskProviderEntry::TaskProviderEntry",

		CanonicalName: "TaskProviderEntry",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Interface::URIHandlerEntry::URIHandlerEntry",

		CanonicalName: "URIHandlerEntry",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Type::RelayHook::Type",

		CanonicalName: "TypeRelayHookTypeType",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Relay::Type::ShowTextDocumentResolver::Type",

		CanonicalName: "TypeShowTextDocumentResolver",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::AwaitRendererReply::Timer",

		CanonicalName: "Timer",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::AwaitRendererReply::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::CreateReplyError::ReplyRoutingError",

		CanonicalName: "ReplyRoutingError",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::DecodeRendererReply::ErrorWire",

		CanonicalName: "ErrorWire",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ReadExtHostFrameHeader::ExtHostFrameHeader",

		CanonicalName: "ExtHostFrameHeader",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResetReplyRouting::ReplyRoutingOptions",

		CanonicalName: "ReplyRoutingOptions",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResolveReplyDisposition::ReplyDisposition",

		CanonicalName: "ReplyDisposition",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::ResolveSurfaceReplyRoute::MainThreadOwnershipDecision",

		CanonicalName: "MainThreadOwnershipDecision",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::ErrorWire",

		CanonicalName: "ErrorWire",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::RendererFrameExtra",

		CanonicalName: "RendererFrameExtra",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Function::RouteRendererFrame::RendererFrameDecision",

		CanonicalName: "RendererFrameDecision",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ExtHostRequestContext::ExtHostRequestContext",

		CanonicalName: "ExtHostRequestContext",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::PendingRendererReply::PendingRendererReply",

		CanonicalName: "PendingRendererReply",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyEnvelope::ReplySource",

		CanonicalName: "ReplySource",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyEnvelope::ReplyEnvelope",

		CanonicalName: "ReplyEnvelope",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::ReplyOwner",

		CanonicalName: "ReplyOwner",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::StockReplyMode",

		CanonicalName: "StockReplyMode",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::MountainReplyMode",

		CanonicalName: "MountainReplyMode",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Interface::ReplyRoute::ReplyRoute",

		CanonicalName: "ReplyRoute",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Value::ReplyState::Clock",

		CanonicalName: "Clock",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reply::Value::ReplyState::ReplyRoutingState",

		CanonicalName: "ReplyRoutingState",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::LanguageFeatureRoute::LanguageFeatureRoute",

		CanonicalName: "LanguageFeatureRoute",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseCancellationToken::ReverseCancellationToken",

		CanonicalName: "ReverseCancellationToken",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseConfigurationMirror::ReverseConfigurationMirror",

		CanonicalName: "ReverseConfigurationMirror",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseDispatcher::ReverseDispatcher",

		CanonicalName: "ReverseDispatcher",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseEditorMirror::ReverseEditorMirror",

		CanonicalName: "ReverseEditorMirror",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseQuickInputMirror::ReverseQuickInputMirror",

		CanonicalName: "ReverseQuickInputMirror",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseQuickInputSession::ReverseQuickInputSession",

		CanonicalName: "ReverseQuickInputSession",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseRegistry::ReverseRegistry",

		CanonicalName: "ReverseRegistry",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseRoute::ReverseRoute",

		CanonicalName: "ReverseRoute",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseState::ReverseState",

		CanonicalName: "ReverseState",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseTaskMirror::ReverseTaskMirror",

		CanonicalName: "ReverseTaskMirror",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseTerminalMirror::ReverseTerminalMirror",

		CanonicalName: "ReverseTerminalMirror",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWebviewMirror::ReverseWebviewMirror",

		CanonicalName: "ReverseWebviewMirror",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWebviewRecord::ReverseWebviewRecord",

		CanonicalName: "ReverseWebviewRecord",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::ReverseWorkspaceMirror::ReverseWorkspaceMirror",

		CanonicalName: "ReverseWorkspaceMirror",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Interface::TaskFlowProviderRef::TaskFlowProviderRef",

		CanonicalName: "TaskFlowProviderRef",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Type::ReverseTerminalPhase::Type",

		CanonicalName: "TypeReverseTerminalPhase",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Contract::Type::ReverseWorkspacePhase::Type",

		CanonicalName: "TypeReverseWorkspacePhase",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Core::Dispatch::Function::CreateGeneratedRoutes::DecodeCodec",

		CanonicalName: "DecodeCodec",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Core::Registry::Function::CreateReverseRegistry::ReverseRegistryRow",

		CanonicalName: "ReverseRegistryRow",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Language::Feature::Function::RetryMissingDocument::Clock",

		CanonicalName: "Clock",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::SCM::History::Value::SCMHistoryMethodTable::SCMHistoryMethodRow",

		CanonicalName: "SCMHistoryMethodRow",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Reverse::Workbench::State::WorkbenchCallbackAliases::CallbackTable",

		CanonicalName: "CallbackTable",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Function::WaitForExtensionHostStorageFlush::Clock",

		CanonicalName: "Clock",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Function::WaitForExtensionHostStorageFlush::Timer",

		CanonicalName: "Timer",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::BridgeRuntime::BridgeRuntime",

		CanonicalName: "BridgeRuntime",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::ExtensionHostLifecycleSnapshotShape::ExtensionHostLifecycleSnapshotShape",

		CanonicalName: "ExtensionHostLifecycleSnapshotShape",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Interface::LifecycleCell::LifecycleCell",

		CanonicalName: "LifecycleCell",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::ReverseDefaults::Type::ExtensionHostLifecycleState::Type",

		CanonicalName: "TypeExtensionHostLifecycleState",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::CreateRunIdentity::CreateRunIdentityOptions",

		CanonicalName: "CreateRunIdentityOptions",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::InstallRunScopedExtensionHostLog::LoadModule",

		CanonicalName: "LoadModule",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::PrepareRunLog::CreateRunIdentityOptions",

		CanonicalName: "CreateRunIdentityOptions",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Function::RewriteExthostLoggerResource::RewriteOutcome",

		CanonicalName: "RewriteOutcome",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Interface::RunIdentity::RunIdentity",

		CanonicalName: "RunIdentity",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::Interface::RunLogRecord::RunLogRecord",

		CanonicalName: "RunLogRecord",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::RewriteOutcome",

		CanonicalName: "RewriteOutcome",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::RunLog::LoadModule",

		CanonicalName: "LoadModule",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::Clock",

		CanonicalName: "Clock",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::Timer",

		CanonicalName: "Timer",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::DocumentReadiness",

		CanonicalName: "DocumentReadiness",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::ExtHost::DocumentRelayReadiness::RelayedDocumentDelta",

		CanonicalName: "RelayedDocumentDelta",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::CoalesceSCMFrame::SCMRelayBatch",

		CanonicalName: "SCMRelayBatch",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::CoalesceSCMFrame::SCMFramePlan",

		CanonicalName: "SCMFramePlan",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::RelayNotificationToMountain::Clock",

		CanonicalName: "Clock",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Function::Notification::RelayNotificationToMountain::Timer",

		CanonicalName: "Timer",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedCancelOperation::DecodedCancelOperation",

		CanonicalName: "DecodedCancelOperation",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedEnvelope::DecodedEnvelope",

		CanonicalName: "DecodedEnvelope",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::DecodedNotification::DecodedNotification",

		CanonicalName: "DecodedNotification",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::ExtHostSink::ExtHostSink",

		CanonicalName: "ExtHostSink",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Interface::MountainRequestCancellationToken::MountainRequestCancellationToken",

		CanonicalName: "MountainRequestCancellationToken",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Type::MountainNotificationHandler::Type",

		CanonicalName: "TypeMountainNotificationHandler",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Type::MountainRequestHandler::Type",

		CanonicalName: "TypeMountainRequestHandler",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayFoldedCall",

		CanonicalName: "SCMRelayFoldedCall",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayBatch",

		CanonicalName: "SCMRelayBatch",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelaySnapshot",

		CanonicalName: "SCMRelaySnapshot",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Server::Value::SCMRelayState::SCMRelayStateShape",

		CanonicalName: "SCMRelayStateShape",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Interface::Listener::Listener",

		CanonicalName: "Listener",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Interface::TransportSelection::TransportSelection",

		CanonicalName: "TransportSelection",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Socket::Type::SocketSelection::Type",

		CanonicalName: "TypeSocketSelection",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Tiles::Interface::Tile::Tile",

		CanonicalName: "Tile",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Tiles::Type::Kind::Type",

		CanonicalName: "TypeKindTypeType",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::CreateFrameQuarantine::FrameQuarantineCollectorOption",

		CanonicalName: "FrameQuarantineCollectorOption",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameDiagnostic::FrameDiagnosticCode",

		CanonicalName: "FrameDiagnosticCode",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameDiagnostic::FrameDiagnostic",

		CanonicalName: "FrameDiagnostic",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameLimit::FrameLimit",

		CanonicalName: "FrameLimit",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineRecord",

		CanonicalName: "FrameQuarantineRecord",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineOption",

		CanonicalName: "FrameQuarantineOption",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantineSnapshot",

		CanonicalName: "FrameQuarantineSnapshot",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::FrameQuarantineRecord::FrameQuarantine",

		CanonicalName: "FrameQuarantine",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedRequestFrame",

		CanonicalName: "ValidatedRequestFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedEmptyFrame",

		CanonicalName: "ValidatedEmptyFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKVSBufferFrame",

		CanonicalName: "ValidatedReplyOKVSBufferFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKJSONFrame",

		CanonicalName: "ValidatedReplyOKJSONFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyOKJSONWithBuffersFrame",

		CanonicalName: "ValidatedReplyOKJSONWithBuffersFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedReplyErrErrorFrame",

		CanonicalName: "ValidatedReplyErrorErrorFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidatedExtHostFrame::ValidatedExtHostFrame",

		CanonicalName: "ValidatedExtHostFrame",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ParsedJSON",

		CanonicalName: "ParsedJSON",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::MethodResult",

		CanonicalName: "MethodResult",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ReadStringResult",

		CanonicalName: "ReadStringResult",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Protocol::Validation::ValidateExtHostFrame::ReadBufferResult",

		CanonicalName: "ReadBufferResult",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Telemetry::Configuration::Type::Configuration::Type",

		CanonicalName: "TypeConfigurationType",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Function::CaptureSpan::Timer",

		CanonicalName: "Timer",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Function::CaptureSpan::PendingSpan",

		CanonicalName: "PendingSpan",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Telemetry::OTLPBridge::Type::SpanAttributes::Type",

		CanonicalName: "TypeSpanAttributes",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Source::Utility::Land::Fix::Log::LogLevel",

		CanonicalName: "LogLevel",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::DropFileData.test::FakeVSBuffer",

		CanonicalName: "FakeVSBuffer",

		OldPath: P153,

		NewPath: Some(P493),

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::common::buffer::VSBuffer",

		CanonicalName: "VSBuffer",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::common::ipc.net::BufferedEmitter",

		CanonicalName: "BufferedEmitter",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::common::ipc.net::PersistentProtocol",

		CanonicalName: "PersistentProtocol",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::base::parts::ipc::node::ipc.net::NodeSocket",

		CanonicalName: "NodeSocket",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Fixtures::Rest::vs::workbench::services::extensions::common::rpcProtocol::RPCProtocol",

		CanonicalName: "RPCProtocol",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Latency.test::LiveServer",

		CanonicalName: "LiveServer",

		OldPath: P158,

		NewPath: Some(P494),

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Markers.test::Call",

		CanonicalName: "Call",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::MeasureOwnershipRouting.test::CapturedSink",

		CanonicalName: "CapturedSink",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReactorProtocolParity.test::Row",

		CanonicalName: "Row",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReactorProtocolParity.test::ManifestEntry",

		CanonicalName: "ManifestEntry",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::AuditedRoute",

		CanonicalName: "AuditedRoute",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::CallerEvidence",

		CanonicalName: "CallerEvidence",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::DynamicSender",

		CanonicalName: "DynamicSender",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::RustCall",

		CanonicalName: "RustCall",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseAudit.test::ResolvedMethod",

		CanonicalName: "ResolvedMethod",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRegistry.test::Row",

		CanonicalName: "Row",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRoutes.test::Row",

		CanonicalName: "Row",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ReverseRoutes.test::LiveRoute",

		CanonicalName: "LiveRoute",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::FrameLimit",

		CanonicalName: "FrameLimit",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::ValidateExtHostFrameResult",

		CanonicalName: "ValidateExtHostFrameResult",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Protocol::ValidateExtHostFrame.test::MixedArgument",

		CanonicalName: "MixedArgument",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::RelayIntegration.test::Captured",

		CanonicalName: "Captured",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::RelayIntegration.test::LiveServer",

		CanonicalName: "LiveServer",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Reverse.test::Call",

		CanonicalName: "Call",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::Reverse.test::Case",

		CanonicalName: "Case",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::ReverseDefaults.test::Call",

		CanonicalName: "Call",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::RunLog.test::FakeExtHostLoggerService",

		CanonicalName: "FakeExtHostLoggerService",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cocoon::Test::URIPathConsolidation.test::Call",

		CanonicalName: "Call",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::astro.config::BundledVariant",

		CanonicalName: "BundledVariant",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::env.d::ImportMetaEnv",

		CanonicalName: "ImportMetaEnv",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::External,

		Classification: "External_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::env.d::TauriWindow",

		CanonicalName: "TauriWindow",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::env.d::Window",

		CanonicalName: "Window",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::CSP::Type::ContentSecurityPolicyDirective::ContentSecurityPolicyDirective",

		CanonicalName: "ContentSecurityPolicyDirective",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::CSP::Type::ContentSecurityPolicyTable::ContentSecurityPolicyTable",

		CanonicalName: "ContentSecurityPolicyTable",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Generated::SkyChannels::SkyChannelName",

		CanonicalName: "SkyChannelName",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Generated::SkyChannels::SkyChannelRow",

		CanonicalName: "SkyChannelRow",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Polyfill::Host::Type::HostInvokeFn::HostInvokeFn",

		CanonicalName: "HostInvokeFunction",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Polyfill::Tauri::Function::TauriInvoke::InvokeFn",

		CanonicalName: "InvokeFunction",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Function::ReadRestBundle::RestBundleManifest",

		CanonicalName: "RestBundleManifest",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Group",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Type::RuntimeInfo::RestBundleRuntimeInfo",

		CanonicalName: "RestBundleRuntimeInfo",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::RestBundle::Type::State::RestBundleState",

		CanonicalName: "RestBundleState",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::BuildOpenArg::ServicesProbe",

		CanonicalName: "ServicesProbe",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::CelDispatchTracking::Invoke",

		CanonicalName: "Invoke",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::Cancellation::Cancellation",

		CanonicalName: "Cancellation",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::CancellationTokenLike::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::InvokeFn::InvokeFn",

		CanonicalName: "InvokeFunction",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Correlation::Type::InvokeLike::InvokeLike",

		CanonicalName: "InvokeLike",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::Timer",

		CanonicalName: "Timer",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelStatusbarEntryAccessor",

		CanonicalName: "CelStatusbarEntryAccessor",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelStatusbarService",

		CanonicalName: "CelStatusbarService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelCommandService",

		CanonicalName: "CelCommandService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelCommandRegistry",

		CanonicalName: "CelCommandRegistry",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelSearchService",

		CanonicalName: "CelSearchService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeView",

		CanonicalName: "CelTreeView",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelURICtor",

		CanonicalName: "CelURICtor",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelURI",

		CanonicalName: "CelURI",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannel",

		CanonicalName: "CelOutputChannel",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputService",

		CanonicalName: "CelOutputService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannelDescriptor",

		CanonicalName: "CelOutputChannelDescriptor",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelOutputChannelRegistry",

		CanonicalName: "CelOutputChannelRegistry",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelViewsService",

		CanonicalName: "CelViewsService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelDecorationsService",

		CanonicalName: "CelDecorationsService",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelServices",

		CanonicalName: "CelServices",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeViewOptions",

		CanonicalName: "CelTreeViewOptions",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::InstallSkyBridge::CelTreeViewDragAndDropController",

		CanonicalName: "CelTreeViewDragAndDropController",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind::RendererBridgeKind",

		CanonicalName: "RendererBridgeKind",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind::TransportSelectionLike",

		CanonicalName: "TransportSelectionLike",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::SelectRendererBridge::Route",

		CanonicalName: "Route",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::RendererBridgeKind",

		CanonicalName: "RendererBridgeKind",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Function::TransportSelectionLike",

		CanonicalName: "TransportSelectionLike",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallAccessibility::AccessibilityDependencies",

		CanonicalName: "AccessibilityDependencies",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallBootMarks::BootMark",

		CanonicalName: "BootMark",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::Invoke",

		CanonicalName: "Invoke",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::CommandsService",

		CanonicalName: "CommandsService",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::CommandRegistry",

		CanonicalName: "CommandRegistry",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallCommands::ServicesProbe",

		CanonicalName: "ServicesProbe",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentServiceLike",

		CanonicalName: "CommentServiceLike",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentControllerMirror",

		CanonicalName: "CommentControllerMirror",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentingRangesCacheEntry",

		CanonicalName: "CommentingRangesCacheEntry",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallComments::CommentingRangesSnapshot",

		CanonicalName: "CommentingRangesSnapshot",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallDeadChannelListeners::ServicesProbe",

		CanonicalName: "ServicesProbe",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallDebug::BreakpointRecord",

		CanonicalName: "BreakpointRecord",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::OutputShowDTO",

		CanonicalName: "OutputShowDTO",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::Invoke",

		CanonicalName: "Invoke",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::Workbench",

		CanonicalName: "Workbench",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::TextEntry",

		CanonicalName: "TextEntry",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorAndOutput::WorkspaceOperation",

		CanonicalName: "WorkspaceOperation",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorOperations::Debounce",

		CanonicalName: "Debounce",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallEditorOperations::Timer",

		CanonicalName: "Timer",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallFanOut::Handler",

		CanonicalName: "Handler",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallFanOut::Tracking",

		CanonicalName: "Tracking",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ThemeContribution",

		CanonicalName: "ThemeContribution",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ThemeRow",

		CanonicalName: "ThemeRow",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallIconThemes::ReadyServices",

		CanonicalName: "ReadyServices",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SkyLanguageFeatureRegistryKey",

		CanonicalName: "SkyLanguageFeatureRegistryKey",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SemanticTokenPhase",

		CanonicalName: "SemanticTokenPhase",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageFeatures::SemanticTokenState",

		CanonicalName: "SemanticTokenState",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallLanguageTokenization::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallNotebooks::NotebookModelBinding",

		CanonicalName: "NotebookModelBinding",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::ExecResult",

		CanonicalName: "ExecResult",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::Workbench",

		CanonicalName: "Workbench",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalInstanceLike",

		CanonicalName: "TerminalInstanceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalChildProcessLike",

		CanonicalName: "TerminalChildProcessLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalServiceLike",

		CanonicalName: "TerminalServiceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalLinkProviderServiceLike",

		CanonicalName: "TerminalLinkProviderServiceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalCompletionServiceLike",

		CanonicalName: "TerminalCompletionServiceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalQuickFixServiceLike",

		CanonicalName: "TerminalQuickFixServiceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalProfileServiceLike",

		CanonicalName: "TerminalProfileServiceLike",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::CancellableProgressEntry",

		CanonicalName: "CancellableProgressEntry",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallProgressTerminalWorkSpace::TerminalProviderPhase",

		CanonicalName: "TerminalProviderPhase",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::Timer",

		CanonicalName: "Timer",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarEntry",

		CanonicalName: "StatusbarEntry",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarAccessor",

		CanonicalName: "StatusbarAccessor",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::StatusbarService",

		CanonicalName: "StatusbarService",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallStatusbar::ServicesProbe",

		CanonicalName: "ServicesProbe",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTasksAndDecorations::Timer",

		CanonicalName: "Timer",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTasksAndDecorations::PendingDecoration",

		CanonicalName: "PendingDecoration",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::ServicesBag",

		CanonicalName: "ServicesBag",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::TaskStart",

		CanonicalName: "TaskStart",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTaskService::TaskLifecycleState",

		CanonicalName: "TaskLifecycleState",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::CancellationTokenLike",

		CanonicalName: "CancellationTokenLike",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::Handler",

		CanonicalName: "Handler",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTests::RevivedRange",

		CanonicalName: "RevivedRange",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTreeView::Interface::CelTreeViewDescriptor::CelTreeViewDescriptor",

		CanonicalName: "CelTreeViewDescriptor",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallTreeView::Type::CelServices::CelServices",

		CanonicalName: "CelServices",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::InputBoxOptionsLike",

		CanonicalName: "InputBoxOptionsLike",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::ShowSession",

		CanonicalName: "ShowSession",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::InputRequest",

		CanonicalName: "InputRequest",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallUIRequests::LiveSession",

		CanonicalName: "LiveSession",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallWebView::Timer",

		CanonicalName: "Timer",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::InstallWebView::PendingWebViewCreate",

		CanonicalName: "PendingWebViewCreate",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Interface::gRPCRendererClient::gRPCRendererClient",

		CanonicalName: "gRPCRendererClient",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Interface::RendererBridge::RendererBridge",

		CanonicalName: "RendererBridge",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::Timer",

		CanonicalName: "Timer",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationSource",

		CanonicalName: "NotificationSource",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationAction",

		CanonicalName: "NotificationAction",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotificationMessage",

		CanonicalName: "NotificationMessage",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::DialogButton",

		CanonicalName: "DialogButton",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::DialogPromptOptions",

		CanonicalName: "DialogPromptOptions",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyAction",

		CanonicalName: "NotifyAction",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyOptions",

		CanonicalName: "NotifyOptions",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::NotifyResult",

		CanonicalName: "NotifyResult",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ToastWorkbench",

		CanonicalName: "ToastWorkbench",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ResolveUIRequest",

		CanonicalName: "ResolveUIRequest",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Notification::ShowNotification",

		CanonicalName: "ShowNotification",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::DiagnosticEventCode",

		CanonicalName: "DiagnosticEventCode",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::ProgressLocation",

		CanonicalName: "ProgressLocation",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Progress::NativeProgressEntry",

		CanonicalName: "NativeProgressEntry",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Relay::Type::Handler::Handler",

		CanonicalName: "Handler",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ReplayEvents::Invoke",

		CanonicalName: "Invoke",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ReplayEvents::ReplaySummary",

		CanonicalName: "ReplaySummary",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::Clock",

		CanonicalName: "Clock",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::Timer",

		CanonicalName: "Timer",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ReadyEventTarget",

		CanonicalName: "ReadyEventTarget",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::GateApply",

		CanonicalName: "GateApply",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::QueueOverflow",

		CanonicalName: "QueueOverflow",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGateStats",

		CanonicalName: "ServiceGateStats",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGateOptions",

		CanonicalName: "ServiceGateOptions",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::ServiceGate",

		CanonicalName: "ServiceGate",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::WaitForServicesOptions",

		CanonicalName: "WaitForServicesOptions",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueueOptions",

		CanonicalName: "KeyedRetryQueueOptions",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueueStats",

		CanonicalName: "KeyedRetryQueueStats",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::KeyedRetryQueue",

		CanonicalName: "KeyedRetryQueue",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::ServiceReadiness::OnServicesReadyOptions",

		CanonicalName: "OnServicesReadyOptions",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelServicesProbe",

		CanonicalName: "CelServicesProbe",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTextFileServiceLike",

		CanonicalName: "CelTextFileServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelFileDialogServiceLike",

		CanonicalName: "CelFileDialogServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelDialogServiceLike",

		CanonicalName: "CelDialogServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelStatusbarEntryAccessor",

		CanonicalName: "CelStatusbarEntryAccessor",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelStatusbarServiceLike",

		CanonicalName: "CelStatusbarServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommandServiceLike",

		CanonicalName: "CelCommandServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommandRegistryLike",

		CanonicalName: "CelCommandRegistryLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffServiceLike",

		CanonicalName: "CelQuickDiffServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffRegistration",

		CanonicalName: "CelQuickDiffRegistration",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelQuickDiffProviderRegistration",

		CanonicalName: "CelQuickDiffProviderRegistration",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelSearchServiceLike",

		CanonicalName: "CelSearchServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputChannelLike",

		CanonicalName: "CelOutputChannelLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputServiceLike",

		CanonicalName: "CelOutputServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelOutputChannelRegistryLike",

		CanonicalName: "CelOutputChannelRegistryLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelViewsServiceLike",

		CanonicalName: "CelViewsServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelDecorationsServiceLike",

		CanonicalName: "CelDecorationsServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorServiceLike",

		CanonicalName: "CelEditorServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorGroupsServiceLike",

		CanonicalName: "CelEditorGroupsServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelEditorGroupLike",

		CanonicalName: "CelEditorGroupLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelLanguageFeatureRegistryLike",

		CanonicalName: "CelLanguageFeatureRegistryLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWorkspaceSymbolProviderRegistryLike",

		CanonicalName: "CelWorkspaceSymbolProviderRegistryLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelLanguageFeaturesServiceLike",

		CanonicalName: "CelLanguageFeaturesServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTreeViewDragAndDropControllerLike",

		CanonicalName: "CelTreeViewDragAndDropControllerLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTreeViewLike",

		CanonicalName: "CelTreeViewLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelURICtorLike",

		CanonicalName: "CelURICtorLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::InputBoxLike",

		CanonicalName: "InputBoxLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickItemLike",

		CanonicalName: "QuickPickItemLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickLike",

		CanonicalName: "QuickPickLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickInputButtonLike",

		CanonicalName: "QuickInputButtonLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::InputBoxOptions",

		CanonicalName: "InputBoxOptions",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::QuickPickOptions",

		CanonicalName: "QuickPickOptions",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::MessageActionPayload",

		CanonicalName: "MessageActionPayload",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::ShowMessageRequest",

		CanonicalName: "ShowMessageRequest",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalLinkProviderServiceLike",

		CanonicalName: "CelTerminalLinkProviderServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalCompletionServiceLike",

		CanonicalName: "CelTerminalCompletionServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalQuickFixServiceLike",

		CanonicalName: "CelTerminalQuickFixServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelTerminalProfileServiceLike",

		CanonicalName: "CelTerminalProfileServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookServiceLike",

		CanonicalName: "CelNotebookServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorServiceLike",

		CanonicalName: "CelNotebookEditorServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorWidgetLike",

		CanonicalName: "CelNotebookEditorWidgetLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookEditorModelResolverServiceLike",

		CanonicalName: "CelNotebookEditorModelResolverServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookRendererMessagingServiceLike",

		CanonicalName: "CelNotebookRendererMessagingServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookKernelLike",

		CanonicalName: "CelNotebookKernelLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelNotebookKernelServiceLike",

		CanonicalName: "CelNotebookKernelServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWebviewServiceLike",

		CanonicalName: "CelWebviewServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelWebviewElementLike",

		CanonicalName: "CelWebviewElementLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.d::CelCommentServiceLike",

		CanonicalName: "CelCommentServiceLike",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.Registry::CelServiceKeyName",

		CanonicalName: "CelServiceKeyName",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Services.Table::CelServiceEntry",

		CanonicalName: "CelServiceEntry",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredError::StructuredCoverageReport",

		CanonicalName: "StructuredCoverageReport",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredError::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::SurfaceDescriptorBridge::SurfaceDescriptorRow",

		CanonicalName: "SurfaceDescriptorRow",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::SurfaceDescriptorBridge::DescriptorBridge",

		CanonicalName: "DescriptorBridge",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Type::RendererBridgeInvoke::RendererBridgeInvoke",

		CanonicalName: "RendererBridgeInvoke",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::Type::RendererBridgeListen::RendererBridgeListen",

		CanonicalName: "RendererBridgeListen",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredBridgeError",

		CanonicalName: "StructuredBridgeError",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::Sky::Bridge::StructuredCoverageReport",

		CanonicalName: "StructuredCoverageReport",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Auto::Diagnose::Input::InputDiagnostic",

		CanonicalName: "InputDiagnostic",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandCatalogEntry",

		CanonicalName: "CommandCatalogEntry",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandCatalogModule",

		CanonicalName: "CommandCatalogModule",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::CommandHostShape",

		CanonicalName: "CommandHostShape",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Function::SmokeTest::Run::Command::Catalog::Smoke::Test::SmokeTestSummary",

		CanonicalName: "SmokeTestSummary",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Asset::Themes::ThemeRow",

		CanonicalName: "ThemeRow",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Asset::Themes::ThemeRowValues",

		CanonicalName: "ThemeRowValues",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Diagnostics::SkyDiagnosticsChanged",

		CanonicalName: "SkyDiagnosticsChanged",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureRegistryKey",

		CanonicalName: "SkyLanguageFeatureRegistryKey",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureProviderRow",

		CanonicalName: "SkyLanguageFeatureProviderRow",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::LanguageFeatures::SkyLanguageFeatureProviderRowValues",

		CanonicalName: "SkyLanguageFeatureProviderRowValues",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::MethodRows::SkyBridgeMethodRowValues",

		CanonicalName: "SkyBridgeMethodRowValues",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeOwner",

		CanonicalName: "SkyBridgeOwner",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeOrigin",

		CanonicalName: "SkyBridgeOrigin",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeGuard",

		CanonicalName: "SkyBridgeGuard",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeParameter",

		CanonicalName: "SkyBridgeParameter",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeMethodRow",

		CanonicalName: "SkyBridgeMethodRow",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeChannelRow",

		CanonicalName: "SkyBridgeChannelRow",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeAdaptersProvenanceRecord",

		CanonicalName: "SkyBridgeAdaptersProvenanceRecord",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::Bridge::SkyBridgeAdapters::Shared::SkyBridgeHandleMap",

		CanonicalName: "SkyBridgeHandleMap",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Account_AuthenticationAccount_Struct",

		CanonicalName: "Account_AuthenticationAccount_Struct",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Account_AuthenticationProviderOptions_Struct",

		CanonicalName: "Account_AuthenticationProviderOptions_Struct",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSession_Struct",

		CanonicalName: "Session_AuthenticationSession_Struct",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSessionOptions_Struct",

		CanonicalName: "Session_AuthenticationSessionOptions_Struct",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Authentication.d::Session_AuthenticationSessionChangeEvent_Struct",

		CanonicalName: "Session_AuthenticationSessionChangeEvent_Struct",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSessionStatus_Enum",

		CanonicalName: "Session_ChatSessionStatus_Enum",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatCopyKind_Enum",

		CanonicalName: "Session_ChatCopyKind_Enum",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatParticipant_Struct",

		CanonicalName: "Session_ChatParticipant_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSessionItem_Struct",

		CanonicalName: "Session_ChatSessionItem_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatSession_Struct",

		CanonicalName: "Session_ChatSession_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatRequest_Struct",

		CanonicalName: "Session_ChatRequest_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatResponse_Struct",

		CanonicalName: "Session_ChatResponse_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Session_ChatDebugEvent_Struct",

		CanonicalName: "Session_ChatDebugEvent_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatResource_Struct",

		CanonicalName: "Resource_ChatResource_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatCustomAgent_Struct",

		CanonicalName: "Resource_ChatCustomAgent_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatInstruction_Struct",

		CanonicalName: "Resource_ChatInstruction_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatSkill_Struct",

		CanonicalName: "Resource_ChatSkill_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatSlashCommand_Struct",

		CanonicalName: "Resource_ChatSlashCommand_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatHook_Struct",

		CanonicalName: "Resource_ChatHook_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatPlugin_Struct",

		CanonicalName: "Resource_ChatPlugin_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Resource_ChatStatusItem_Struct",

		CanonicalName: "Resource_ChatStatusItem_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatQuotaSnapshot_Struct",

		CanonicalName: "Quota_ChatQuotaSnapshot_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatRateLimitSnapshot_Struct",

		CanonicalName: "Quota_ChatRateLimitSnapshot_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatQuotaSnapshots_Struct",

		CanonicalName: "Quota_ChatQuotaSnapshots_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_RemoteAgentHost_Struct",

		CanonicalName: "Quota_RemoteAgentHost_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatMappedEditsRequest_Struct",

		CanonicalName: "Quota_ChatMappedEditsRequest_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Chat.d::Quota_ChatMappedEditsResult_Struct",

		CanonicalName: "Quota_ChatMappedEditsResult_Struct",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentMode_Enum",

		CanonicalName: "Thread_CommentMode_Enum",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadState_Enum",

		CanonicalName: "Thread_CommentThreadState_Enum",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadCollapsibleState_Enum",

		CanonicalName: "Thread_CommentThreadCollapsibleState_Enum",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadApplicability_Enum",

		CanonicalName: "Thread_CommentThreadApplicability_Enum",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThread_Struct",

		CanonicalName: "Thread_CommentThread_Struct",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadUpdate_Struct",

		CanonicalName: "Thread_CommentThreadUpdate_Struct",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Thread_CommentThreadChangeEvent_Struct",

		CanonicalName: "Thread_CommentThreadChangeEvent_Struct",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Content_CommentAuthorInformation_Struct",

		CanonicalName: "Content_CommentAuthorInformation_Struct",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Comments.d::Content_Comment_Struct",

		CanonicalName: "Content_Comment_Struct",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Initialization_Struct",

		CanonicalName: "Initialization_Struct",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::InspectResult_Struct",

		CanonicalName: "InspectResult_Struct",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Overrides_Struct",

		CanonicalName: "Overrides_Struct",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::ProviderScope_Enum",

		CanonicalName: "ProviderScope_Enum",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Scope_Enum",

		CanonicalName: "Scope_Enum",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Target_Enum",

		CanonicalName: "Target_Enum",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Configuration.d::Update_Struct",

		CanonicalName: "Update_Struct",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugConfigurationProviderTriggerKind_Enum",

		CanonicalName: "Session_DebugConfigurationProviderTriggerKind_Enum",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSession_Struct",

		CanonicalName: "Session_DebugSession_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSessionCustomEvent_Struct",

		CanonicalName: "Session_DebugSessionCustomEvent_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugSessionOptions_Struct",

		CanonicalName: "Session_DebugSessionOptions_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Session_DebugConsoleMessage_Struct",

		CanonicalName: "Session_DebugConsoleMessage_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugStackFrame_Struct",

		CanonicalName: "Inspect_DebugStackFrame_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugThread_Struct",

		CanonicalName: "Inspect_DebugThread_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugScope_Struct",

		CanonicalName: "Inspect_DebugScope_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Inspect_DebugVariable_Struct",

		CanonicalName: "Inspect_DebugVariable_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_Breakpoint_Struct",

		CanonicalName: "Breakpoint_Breakpoint_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_SourceBreakpoint_Struct",

		CanonicalName: "Breakpoint_SourceBreakpoint_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_FunctionBreakpoint_Struct",

		CanonicalName: "Breakpoint_FunctionBreakpoint_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Breakpoint_BreakpointEntry_Struct",

		CanonicalName: "Breakpoint_BreakpointEntry_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterExecutable_Struct",

		CanonicalName: "Adapter_DebugAdapterExecutable_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterServer_Struct",

		CanonicalName: "Adapter_DebugAdapterServer_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterNamedPipeServer_Struct",

		CanonicalName: "Adapter_DebugAdapterNamedPipeServer_Struct",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Debug.d::Adapter_DebugAdapterDescriptor_Enum",

		CanonicalName: "Adapter_DebugAdapterDescriptor_Enum",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Decoration.d::FileDecoration",

		CanonicalName: "FileDecoration",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::DiagnosticChangeEvent_Struct",

		CanonicalName: "DiagnosticChangeEvent_Struct",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::DiagnosticCollection_Struct",

		CanonicalName: "DiagnosticCollection_Struct",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::MarkerData_Struct",

		CanonicalName: "MarkerData_Struct",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Diagnostic.d::MarkerSeverity_Enum",

		CanonicalName: "MarkerSeverity_Enum",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Document.d::ModelContentChange_Struct",

		CanonicalName: "ModelContentChange_Struct",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Document.d::TextDocumentInfo_Struct",

		CanonicalName: "TextDocumentInfo_Struct",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::DTO.d::Struct",

		CanonicalName: "RuntimeDTO",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Mapping_Loss",

		CanonicalName: "Stat_Mapping_Loss",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Mapping_Field",

		CanonicalName: "Stat_Mapping_Field",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Stat_Struct",

		CanonicalName: "Stat_Struct",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Type_Bits_Record_Struct",

		CanonicalName: "Type_Bits_Record_Struct",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::FileSystem.d::Type_Enum",

		CanonicalName: "Type_Enum",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::HealthStatus_SeverityLevel_Enum",

		CanonicalName: "HealthStatus_SeverityLevel_Enum",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::MessageType_MessagePriority_Enum",

		CanonicalName: "MessageType_MessagePriority_Enum",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::IPC.d::Target_Enum",

		CanonicalName: "Target_Enum",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionContext_Struct",

		CanonicalName: "Completion_CompletionContext_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionContext_TriggerKind_Enum",

		CanonicalName: "Completion_CompletionContext_TriggerKind_Enum",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionItem_Struct",

		CanonicalName: "Completion_CompletionItem_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Completion_CompletionList_Struct",

		CanonicalName: "Completion_CompletionList_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_HoverResult_Struct",

		CanonicalName: "Span_HoverResult_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_MarkdownString_Struct",

		CanonicalName: "Span_MarkdownString_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Location_Struct",

		CanonicalName: "Span_Location_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Position_Struct",

		CanonicalName: "Span_Position_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_Range_Struct",

		CanonicalName: "Span_Range_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Span_TextEdit_Struct",

		CanonicalName: "Span_TextEdit_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_LanguageStatusItem_LanguageStatusSeverity_Enum",

		CanonicalName: "Language_LanguageStatusItem_LanguageStatusSeverity_Enum",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_LanguageStatusItem_Struct",

		CanonicalName: "Language_LanguageStatusItem_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_ProviderType_Enum",

		CanonicalName: "Language_ProviderType_Enum",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_SyntaxHighlightingTokenFontStyle_Enum",

		CanonicalName: "Language_SyntaxHighlighting_SyntaxHighlightingTokenFontStyle_Enum",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_Token_Struct",

		CanonicalName: "Language_SyntaxHighlighting_Token_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageFeature.d::Language_SyntaxHighlighting_Struct",

		CanonicalName: "Language_SyntaxHighlighting_Struct",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatMessageRole_Enum",

		CanonicalName: "Chat_LanguageModelChatMessageRole_Enum",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatMessage_Struct",

		CanonicalName: "Chat_LanguageModelChatMessage_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelChatTool_Struct",

		CanonicalName: "Chat_LanguageModelChatTool_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelToolCall_Struct",

		CanonicalName: "Chat_LanguageModelToolCall_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Chat_LanguageModelToolResult_Struct",

		CanonicalName: "Chat_LanguageModelToolResult_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_MCPStdioServerDefinition_Struct",

		CanonicalName: "Tool_MCPStdioServerDefinition_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_MCPHTTPServerDefinition_Struct",

		CanonicalName: "Tool_MCPHTTPServerDefinition_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelToolInformation_Struct",

		CanonicalName: "Tool_LanguageModelToolInformation_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelToolDefinition_Struct",

		CanonicalName: "Tool_LanguageModelToolDefinition_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::LanguageModel.d::Tool_LanguageModelProxy_Struct",

		CanonicalName: "Tool_LanguageModelProxy_Struct",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Localization.d::Bundle_Struct",

		CanonicalName: "Bundle_Struct",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Localization.d::Locale_Struct",

		CanonicalName: "Locale_Struct",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellKind_Enum",

		CanonicalName: "Cell_NotebookCellKind_Enum",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellExecutionState_Enum",

		CanonicalName: "Cell_NotebookCellExecutionState_Enum",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellData_Struct",

		CanonicalName: "Cell_NotebookCellData_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellOutput_Struct",

		CanonicalName: "Cell_NotebookCellOutput_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCellOutputItem_Struct",

		CanonicalName: "Cell_NotebookCellOutputItem_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Cell_NotebookCell_Struct",

		CanonicalName: "Cell_NotebookCell_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookControllerAffinity_Enum",

		CanonicalName: "Document_NotebookControllerAffinity_Enum",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookRange_Struct",

		CanonicalName: "Document_NotebookRange_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookData_Struct",

		CanonicalName: "Document_NotebookData_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Notebook.d::Document_NotebookDocument_Struct",

		CanonicalName: "Document_NotebookDocument_Struct",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Progress.d::ProgressLocation_Enum",

		CanonicalName: "ProgressLocation_Enum",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Progress.d::ProgressOptions_Struct",

		CanonicalName: "ProgressOptions_Struct",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Create_Struct",

		CanonicalName: "Create_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Group_Struct",

		CanonicalName: "Group_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::GroupUpdate_Struct",

		CanonicalName: "GroupUpdate_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::InputBox_Struct",

		CanonicalName: "InputBox_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Provider_Struct",

		CanonicalName: "Provider_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::QuickDiff_QuickDiffProvider_Struct",

		CanonicalName: "QuickDiff_QuickDiffProvider_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::QuickDiff_QuickDiffState_Struct",

		CanonicalName: "QuickDiff_QuickDiffState_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Resource_Struct",

		CanonicalName: "Resource_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::SourceControlManagement.d::Update_Struct",

		CanonicalName: "Update_Struct",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::StatusBar.d::Struct",

		CanonicalName: "StatusBarDTORow",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Storage.d::StorageChangeEvent_Struct",

		CanonicalName: "StorageChangeEvent_Struct",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Storage.d::StorageEntry_Struct",

		CanonicalName: "StorageEntry_Struct",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskScope_Enum",

		CanonicalName: "Option_TaskScope_Enum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskRevealKind_Enum",

		CanonicalName: "Option_TaskRevealKind_Enum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskPanelKind_Enum",

		CanonicalName: "Option_TaskPanelKind_Enum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskRunOn_Enum",

		CanonicalName: "Option_TaskRunOn_Enum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Option_TaskPresentationOptions_Struct",

		CanonicalName: "Option_TaskPresentationOptions_Struct",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_Task_Struct",

		CanonicalName: "Execution_Task_Struct",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_TaskExecution_Struct",

		CanonicalName: "Execution_TaskExecution_Struct",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Tasks.d::Execution_TaskProcess_Struct",

		CanonicalName: "Execution_TaskProcess_Struct",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestRunProfileKind_Enum",

		CanonicalName: "Item_TestRunProfileKind_Enum",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestResultState_Enum",

		CanonicalName: "Item_TestResultState_Enum",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestItem_Struct",

		CanonicalName: "Item_TestItem_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestRunRequest_Struct",

		CanonicalName: "Item_TestRunRequest_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestMessage_Struct",

		CanonicalName: "Item_TestMessage_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestMessageStackFrame_Struct",

		CanonicalName: "Item_TestMessageStackFrame_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Item_TestCoverageCount_Struct",

		CanonicalName: "Item_TestCoverageCount_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Run_TestRun_Struct",

		CanonicalName: "Run_TestRun_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Testing.d::Run_TestResult_Struct",

		CanonicalName: "Run_TestResult_Struct",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::TreeView.d::Item_Struct",

		CanonicalName: "Item_Struct",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::TreeView.d::Options_Struct",

		CanonicalName: "Options_Struct",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Dialog_Struct",

		CanonicalName: "Dialogs_Dialog_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_FileFilter_Struct",

		CanonicalName: "Dialogs_FileFilter_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Message_Struct",

		CanonicalName: "Dialogs_Message_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_Severity_Enum",

		CanonicalName: "Dialogs_Severity_Enum",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_OpenDialog_Struct",

		CanonicalName: "Dialogs_OpenDialog_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Dialogs_SaveDialog_Struct",

		CanonicalName: "Dialogs_SaveDialog_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_InputBox_Struct",

		CanonicalName: "Prompts_InputBox_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_QuickPickItem_Struct",

		CanonicalName: "Prompts_QuickPickItem_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::UserInterface.d::Prompts_QuickPick_Struct",

		CanonicalName: "Prompts_QuickPick_Struct",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Webview.d::Struct",

		CanonicalName: "WebviewDTORow",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationStatus_Struct",

		CanonicalName: "Link_LinkPresentationStatus_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationChanges_Struct",

		CanonicalName: "Link_LinkPresentationChanges_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationData_Struct",

		CanonicalName: "Link_LinkPresentationData_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Link_LinkPresentationRule_Struct",

		CanonicalName: "Link_LinkPresentationRule_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ShareProvider_Struct",

		CanonicalName: "Share_ShareProvider_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ShareableItem_Struct",

		CanonicalName: "Share_ShareableItem_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Share_ProfileContentHandler_Struct",

		CanonicalName: "Share_ProfileContentHandler_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditorSelectionChangeKind_Enum",

		CanonicalName: "Editor_TextEditorSelectionChangeKind_Enum",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditorRevealType_Enum",

		CanonicalName: "Editor_TextEditorRevealType_Enum",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Editor_TextEditor_Struct",

		CanonicalName: "Editor_TextEditor_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_BrowserTab_Struct",

		CanonicalName: "Session_BrowserTab_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_QuickPickSession_Struct",

		CanonicalName: "Session_QuickPickSession_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Session_InputBoxSession_Struct",

		CanonicalName: "Session_InputBoxSession_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_ColorThemeKind_Enum",

		CanonicalName: "State_ColorThemeKind_Enum",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_WindowState_Struct",

		CanonicalName: "State_WindowState_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_ColorTheme_Struct",

		CanonicalName: "State_ColorTheme_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::State_WindowStateSnapshot_Struct",

		CanonicalName: "State_WindowStateSnapshot_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabInputKind_Enum",

		CanonicalName: "Tab_TabInputKind_Enum",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_Tab_Struct",

		CanonicalName: "Tab_Tab_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabGroup_Struct",

		CanonicalName: "Tab_TabGroup_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Window.d::Tab_TabGroups_Struct",

		CanonicalName: "Tab_TabGroups_Struct",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileCreateEvent_Struct",

		CanonicalName: "FileEvent_FileCreateEvent_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileDeleteEvent_Struct",

		CanonicalName: "FileEvent_FileDeleteEvent_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileRenamePair_Struct",

		CanonicalName: "FileEvent_FileRenamePair_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::FileEvent_FileRenameEvent_Struct",

		CanonicalName: "FileEvent_FileRenameEvent_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_TextSearchRequestOptions_Struct",

		CanonicalName: "Match_TextSearchRequestOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_ColumnRange_Struct",

		CanonicalName: "Match_ColumnRange_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_CaptureGroup_Struct",

		CanonicalName: "Match_CaptureGroup_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_TextMatch_Struct",

		CanonicalName: "Match_TextMatch_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Match_FileMatch_Struct",

		CanonicalName: "Match_FileMatch_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffOptions_Struct",

		CanonicalName: "TextDiff_TextDiffOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffInnerChange_Struct",

		CanonicalName: "TextDiff_TextDiffInnerChange_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffChange_Struct",

		CanonicalName: "TextDiff_TextDiffChange_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffMove_Struct",

		CanonicalName: "TextDiff_TextDiffMove_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffComplete_Struct",

		CanonicalName: "TextDiff_TextDiffComplete_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::TextDiff_TextDiffResponse_Struct",

		CanonicalName: "TextDiff_TextDiffResponse_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFolder_Struct",

		CanonicalName: "Folder_WorkspaceFolder_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFoldersChangeEvent_Struct",

		CanonicalName: "Folder_WorkspaceFoldersChangeEvent_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceEditUndoStep_Struct",

		CanonicalName: "Folder_WorkspaceEditUndoStep_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_RemoteExecServer_Struct",

		CanonicalName: "Folder_RemoteExecServer_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Folder_WorkspaceFolderRef_Struct",

		CanonicalName: "Folder_WorkspaceFolderRef_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_Shared_SearchOptions_Struct",

		CanonicalName: "Search_Shared_SearchOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FindFiles2Options_Struct",

		CanonicalName: "Search_FileSearch_FindFiles2Options_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_ExcludeSettingOptions_Enum",

		CanonicalName: "Search_FileSearch_ExcludeSettingOptions_Enum",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FileSearchQuery_Struct",

		CanonicalName: "Search_FileSearch_FileSearchQuery_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_FileSearch_FileSearchOptions_Struct",

		CanonicalName: "Search_FileSearch_FileSearchOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchQuery_Struct",

		CanonicalName: "Search_TextSearch_TextSearchQuery_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchPreviewOptions_Struct",

		CanonicalName: "Search_TextSearch_TextSearchPreviewOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchOptions_Struct",

		CanonicalName: "Search_TextSearch_TextSearchOptions_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchResult_Struct",

		CanonicalName: "Search_TextSearch_TextSearchResult_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::DTO::Workspace.d::Search_TextSearch_TextSearchComplete_Struct",

		CanonicalName: "Search_TextSearch_TextSearchComplete_Struct",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::UpstreamLocale",

		CanonicalName: "UpstreamLocale",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::UpstreamLocaleRowValues",

		CanonicalName: "UpstreamLocaleRowValues",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::LocaleLabel",

		CanonicalName: "LocaleLabel",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::Locales::LocaleLabelRowValues",

		CanonicalName: "LocaleLabelRowValues",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSRow",

		CanonicalName: "PackageNLSRow",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSKey",

		CanonicalName: "PackageNLSKey",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Generated::NLS::PackageBundles::PackageNLSRowValues",

		CanonicalName: "PackageNLSRowValues",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::Node::Type::NodeShell::NodeShell",

		CanonicalName: "NodeShell",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::Node::NodeShell",

		CanonicalName: "NodeShell",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Derive::PackForRoute::Route",

		CanonicalName: "Route",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Derive::ShellForRoute::Route",

		CanonicalName: "Route",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::Embedder::Embedder",

		CanonicalName: "Embedder",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::PackName::PackName",

		CanonicalName: "PackName",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::ShellRow::ShellRow",

		CanonicalName: "ShellRow",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::Variant::Variant",

		CanonicalName: "Variant",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Shell::RouteShell::Type::WorkbenchType::WorkbenchType",

		CanonicalName: "WorkbenchType",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Types::Upstream::Platform.d::Platform",

		CanonicalName: "Platform",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Types::Upstream::URI.d::URIComponents",

		CanonicalName: "URIComponents",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Upstream_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Types::Upstream::URI.d::URI",

		CanonicalName: "URI",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::AdvanceWorkbenchLifecycle::Clock",

		CanonicalName: "Clock",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForHostInvoke::Clock",

		CanonicalName: "Clock",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForServices::Clock",

		CanonicalName: "Clock",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForServices::Timer",

		CanonicalName: "Timer",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Function::WaitForTauriInvoke::Clock",

		CanonicalName: "Clock",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Type::InstalledHost::InstalledHost",

		CanonicalName: "InstalledHost",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Boot::Type::InvokeFn::InvokeFn",

		CanonicalName: "InvokeFunction",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::BrowserProxy::Services::Proxy::MountainProxy",

		CanonicalName: "MountainProxy",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::BrowserProxy::Workbench::MountainProxyWindow",

		CanonicalName: "MountainProxyWindow",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::OTelBridge::Timer",

		CanonicalName: "Timer",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::OTelBridge::PendingSpan",

		CanonicalName: "PendingSpan",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::Electron::Traceparent::Bridge::Type::TraceContext::TraceContext",

		CanonicalName: "TraceContext",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Source::Workbench::TestHarness::vendor::mocha::Runner",

		CanonicalName: "Runner",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::AccessibilityParity.test::FakeElement",

		CanonicalName: "FakeElement",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::AlertFallback.test::FakeElement",

		CanonicalName: "FakeElement",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::FakeBridge::Class::FakeEmitter::FakeEmitter",

		CanonicalName: "FakeEmitter",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::FakeBridge::Interface::FakeBridge::FakeBridge",

		CanonicalName: "FakeBridge",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeDispatchedEvent::FakeDispatchedEvent",

		CanonicalName: "FakeDispatchedEvent",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeEventTarget::FakeEventTarget",

		CanonicalName: "FakeEventTarget",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::FakeBridge::Type::FakeTauriCall::FakeTauriCall",

		CanonicalName: "FakeTauriCall",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::Progress.test::ReportLike",

		CanonicalName: "ReportLike",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::Progress.test::TaskFn",

		CanonicalName: "TaskFunction",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Sky::Test::RendererBridge.test::gRPCRendererClient",

		CanonicalName: "gRPCRendererClient",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Defines::DefineKind",

		CanonicalName: "DefineKind",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::MappingRow::Interface",

		CanonicalName: "Interface",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::Route::Interface",

		CanonicalName: "Interface",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::RouteAxes::Interface",

		CanonicalName: "Interface",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Contract::RouteShape::Type",

		CanonicalName: "ContractRouteShape",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::CompileValue::Type",

		CanonicalName: "DimensionCompileValue",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::ExtensionHostValue::Type",

		CanonicalName: "DimensionExtensionHostValue",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::HostMode::Type",

		CanonicalName: "DimensionHostMode",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::ShellValue::Type",

		CanonicalName: "DimensionShellValue",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::TransportValue::Type",

		CanonicalName: "DimensionTransportValue",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WindowMode::Type",

		CanonicalName: "DimensionWindowMode",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WorkbenchValue::Type",

		CanonicalName: "DimensionWorkbenchValue",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Dimension::WorkspaceMode::Type",

		CanonicalName: "DimensionWorkspaceMode",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Plan::RendererPlanType::Interface",

		CanonicalName: "Interface",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::Route::Plan::TransportSelection::Interface",

		CanonicalName: "Interface",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogEntry::Interface",

		CanonicalName: "Interface",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogShape::Interface",

		CanonicalName: "Interface",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Configuration::RouteCatalog::Type::CatalogStatus::Type",

		CanonicalName: "TypeCatalogStatus",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileExistsError::Class",

		CanonicalName: "Class",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileNotFoundError::Class",

		CanonicalName: "Class",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::FileSystemProviderError::Class",

		CanonicalName: "Class",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::InvalidPathError::Class",

		CanonicalName: "Class",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::NotSupportedError::Class",

		CanonicalName: "Class",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::PermissionError::Class",

		CanonicalName: "Class",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Error::FileSystemProviderError::Class::UnknownFileSystemError::Class",

		CanonicalName: "Class",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::FileSystemProviderImplementation::WatchRegistration",

		CanonicalName: "WatchRegistration",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::FileSystemProviderImplementation::MountainFileSystemProvider",

		CanonicalName: "MountainFileSystemProvider",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::ParsedPattern",

		CanonicalName: "ParsedPattern",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchRegistrationOptions",

		CanonicalName: "WatchRegistrationOptions",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchRegistration",

		CanonicalName: "WatchRegistration",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Implementation::WatchRegistry::WatchFileChange",

		CanonicalName: "WatchFileChange",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Interface::FileSystemProvider::Interface",

		CanonicalName: "Interface",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Error::FileSystemError::Class",

		CanonicalName: "Class",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Error::FileSystemErrorCode::Enum",

		CanonicalName: "ErrorFileSystemErrorCode",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IDisposable::Interface",

		CanonicalName: "Interface",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IFileSystemProvider::Interface",

		CanonicalName: "Interface",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IFileWriteOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IStat::Interface",

		CanonicalName: "Interface",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::FileSystem::Type::FileSystemType::Interface::IWatchOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::CreateProcess::ISandboxConfiguration::Interface",

		CanonicalName: "Interface",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::CreateProcess::ISandboxNodeProcess::Interface",

		CanonicalName: "Interface",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::Platform::NavigatorLike",

		CanonicalName: "NavigatorLike",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::ProjectedEnvironmentDescriptor",

		CanonicalName: "ProjectedEnvironmentDescriptor",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::Clock",

		CanonicalName: "Clock",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::Install::Function::ResolveConfiguration::LandProduct",

		CanonicalName: "LandProduct",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::Clock",

		CanonicalName: "Clock",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::ForwardFrame",

		CanonicalName: "ForwardFrame",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::AcquireExtensionHostPort::PortSession",

		CanonicalName: "PortSession",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::ForwardFrame",

		CanonicalName: "ForwardFrame",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::PortSession",

		CanonicalName: "PortSession",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Function::MessagePort::ExtensionHostSession::ExtensionHostSession",

		CanonicalName: "ExtensionHostSession",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::ChannelEvent::LandEnvironmentDescriptor",

		CanonicalName: "LandEnvironmentDescriptor",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::ChannelEvent::ChannelEventBridgeEntry",

		CanonicalName: "ChannelEventBridgeEntry",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::CoverageUnavailable::CoverageUnavailableError::Class",

		CanonicalName: "Class",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::CoverageUnavailable::CoverageUnavailableReport::Interface",

		CanonicalName: "Interface",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::FileSystemError::FileSystemErrorMark::Interface",

		CanonicalName: "Interface",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::IPC::Generated::ChannelEvent::ChannelEventBridgeRow",

		CanonicalName: "ChannelEventBridgeRow",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Preload::Subscription",

		CanonicalName: "Subscription",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Registry::Tiles::Type::Kind::Type",

		CanonicalName: "TypeKindType",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Registry::Tiles::Type::Tile::Interface",

		CanonicalName: "Interface",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Class::CancelledError::Class",

		CanonicalName: "Class",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Function::RequestWithCancellation::Timer",

		CanonicalName: "Timer",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::Cancellation::Type",

		CanonicalName: "TypeCancellationType",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::CancellationTokenLike::Type",

		CanonicalName: "TypeCancellationTokenLike",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::InvokeFn::Type",

		CanonicalName: "TypeInvokeFunction",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::Correlation::Type::Outcome::Type",

		CanonicalName: "TypeOutcomeType",

		OldPath: P356,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::DisposableLeakTracker::Type::WarnLogger::Type",

		CanonicalName: "TypeWarnLogger",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Client::CreategRPCChannelClient::GenericResponse",

		CanonicalName: "GenericResponse",

		OldPath: P358,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCCallOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannel::Interface",

		CanonicalName: "Interface",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelClient::Interface",

		CanonicalName: "Interface",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelClientOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCChannelEvent::Interface",

		CanonicalName: "Interface",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCStreamHandlers::Interface",

		CanonicalName: "Interface",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCStreamSession::Interface",

		CanonicalName: "Interface",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCSubscription::Interface",

		CanonicalName: "Interface",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Channel::gRPCWatchEvent::Interface",

		CanonicalName: "Interface",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCBidiStream::Interface",

		CanonicalName: "Interface",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCRequestOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCServerStream::Interface",

		CanonicalName: "Interface",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCTransport::Interface",

		CanonicalName: "Interface",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCTransportStrategy::Type",

		CanonicalName: "TransportgRPCTransportStrategy",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Contract::Transport::gRPCUnaryResult::Interface",

		CanonicalName: "Interface",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Error::RendererRPCError::Class",

		CanonicalName: "Class",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Support::RequestSignal::Clock",

		CanonicalName: "Clock",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::gRPCChannelClient::Support::RequestSignal::Timer",

		CanonicalName: "Timer",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::Error::MistTimeoutError::Class",

		CanonicalName: "Class",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::State::Clock",

		CanonicalName: "Clock",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::MistWebSocketTransport::State::Timer",

		CanonicalName: "Timer",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::OfflineCache::Function::IsOffline::Route",

		CanonicalName: "Route",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::OfflineCache::Type::ServiceWorkerContainerLike::Interface",

		CanonicalName: "Interface",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Function::CreateRendererRegistry::Route",

		CanonicalName: "Route",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Function::DefaultRendererFactory::Route",

		CanonicalName: "Route",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererFactory::Type",

		CanonicalName: "TypeRendererFactory",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererRegistry::Interface",

		CanonicalName: "Interface",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererScope::Type",

		CanonicalName: "TypeRendererScope",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Scope_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::RendererRegistry::Type::RendererService::Type",

		CanonicalName: "TypeRendererService",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Function::ServerWebSocketFactory::Route",

		CanonicalName: "Route",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::ServerWebSocketClient::Interface",

		CanonicalName: "Interface",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::ServerWebSocketOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketConstructor::Type",

		CanonicalName: "TypeWebSocketConstructor",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketLike::Interface",

		CanonicalName: "Interface",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::ServerWebSocketClient::Type::WebSocketSocketAdapter::Interface",

		CanonicalName: "Interface",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Function::CreateTauriChannelProtocol::SealedBatch",

		CanonicalName: "SealedBatch",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::ChannelInvoke::Type",

		CanonicalName: "TypeChannelInvoke",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::ChannelListen::Type",

		CanonicalName: "TypeChannelListen",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelClient::Interface",

		CanonicalName: "Interface",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelHandle::Interface",

		CanonicalName: "Interface",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriChannelClient::Type::TauriChannelProtocol::Interface",

		CanonicalName: "Interface",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::Cancellation",

		CanonicalName: "Cancellation",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::InvokeFn",

		CanonicalName: "InvokeFunction",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Dispatch::TauriMountainDispatch::Class",

		CanonicalName: "Class",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Service::TauriChannel::Class",

		CanonicalName: "Class",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Service::TauriMainProcessService::Class",

		CanonicalName: "Class",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::State::Clock",

		CanonicalName: "Clock",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::State::Timer",

		CanonicalName: "Timer",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Type::IChannel::Interface",

		CanonicalName: "Interface",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Service::TauriMainProcessService::Type::VSCodeEvent::Interface",

		CanonicalName: "Interface",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::AsyncProxy::AnyCallback",

		CanonicalName: "AnyCallback",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::InputBoxLike::Interface",

		CanonicalName: "Interface",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::InputBoxOptionsLike::Interface",

		CanonicalName: "Interface",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickInputServiceLike::Interface",

		CanonicalName: "Interface",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickItemLike::Interface",

		CanonicalName: "Interface",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickLike::Interface",

		CanonicalName: "Interface",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::QuickInputRedirect::Interface::QuickPickOptionsLike::Interface",

		CanonicalName: "Interface",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::RedirectBus::Class",

		CanonicalName: "Class",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::SwallowMap::Class",

		CanonicalName: "Class",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::FlowDirection::Type",

		CanonicalName: "TypeFlowDirection",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::RedirectHandler::Interface",

		CanonicalName: "Interface",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::RedirectTarget::Type",

		CanonicalName: "TypeRedirectTarget",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::ShimEvent::Interface",

		CanonicalName: "Interface",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::ShimLevel::Type",

		CanonicalName: "TypeShimLevel",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowAction::Type",

		CanonicalName: "TypeSwallowAction",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowDecision::Interface",

		CanonicalName: "Interface",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Shim::Type::SwallowRule::Interface",

		CanonicalName: "Interface",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Connect::ConnectEndStream::Interface",

		CanonicalName: "Interface",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Connect::ConnectStreamError::Interface",

		CanonicalName: "Interface",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Frame::DrainedFrames::Interface",

		CanonicalName: "Interface",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Frame::FramedMessage::Interface",

		CanonicalName: "Interface",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::gRPCWeb::gRPCWebTrailers::Interface",

		CanonicalName: "Interface",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::CancelOperationRequest::Interface",

		CanonicalName: "Interface",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::Envelope::Interface",

		CanonicalName: "Interface",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericNotification::Interface",

		CanonicalName: "Interface",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Notification",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericRequest::Interface",

		CanonicalName: "Interface",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::GenericResponse::Interface",

		CanonicalName: "Interface",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Message::Type::RPCError::Interface",

		CanonicalName: "Interface",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Status::gRPCError::Class",

		CanonicalName: "Class",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Support::FieldVisitor::Interface",

		CanonicalName: "Interface",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::Codec::Support::Writer::Writer",

		CanonicalName: "Writer",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatch::Interface",

		CanonicalName: "Interface",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatchOptions::Interface",

		CanonicalName: "Interface",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Transport::MountainDispatch::MountainDispatchSubscription::Interface",

		CanonicalName: "Interface",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Error::ConfigurationNotReadyError::Class",

		CanonicalName: "Class",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Error::IPCChannelError::Class",

		CanonicalName: "Class",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Error::SandboxNotReadyError::Class",

		CanonicalName: "Class",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::IPCMessagePort::Interface",

		CanonicalName: "Interface",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::IPCRenderer::Interface",

		CanonicalName: "Interface",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::ISandboxConfiguration::ISandboxConfiguration::Interface",

		CanonicalName: "Interface",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::ISandboxConfiguration::Workspace::Interface",

		CanonicalName: "Interface",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::ProcessEnvironment::Interface",

		CanonicalName: "Interface",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxContext::Interface",

		CanonicalName: "Interface",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxGlobals::Interface",

		CanonicalName: "Interface",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxNodeProcess::ProcessMemoryInfo::Interface",

		CanonicalName: "Interface",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::SandboxNodeProcess::SandboxNodeProcess::Interface",

		CanonicalName: "Interface",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::WebFrame::Interface",

		CanonicalName: "Interface",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Interface::WebUtils::Interface",

		CanonicalName: "Interface",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::path.d::ParsedPath",

		CanonicalName: "ParsedPath",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::path.d::IPath",

		CanonicalName: "IPath",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::IProcessEnvironment",

		CanonicalName: "IProcessEnvironment",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::INodeProcess",

		CanonicalName: "INodeProcess",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::platform.d::PlatformName",

		CanonicalName: "PlatformName",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::URI",

		CanonicalName: "URI",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::UriComponents",

		CanonicalName: "UriComponents",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Reviewed_Unchanged_Upstream_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::base::common::uri.d::UriDto",

		CanonicalName: "UriDto",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Reviewed_Unchanged_Upstream_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILocalizeInfo",

		CanonicalName: "ILocalizeInfo",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILocalizedString",

		CanonicalName: "ILocalizedString",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::INLSLanguagePackConfiguration",

		CanonicalName: "INLSLanguagePackConfiguration",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::INLSConfiguration",

		CanonicalName: "INLSConfiguration",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILanguagePack",

		CanonicalName: "ILanguagePack",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Rest::Generated::nls.d::ILanguagePacks",

		CanonicalName: "ILanguagePacks",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Generated,

		Classification: "Generated_RegenerateProjection_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Type::IPCMessage::Interface",

		CanonicalName: "Interface",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Type::IPCRendererEvent::Type",

		CanonicalName: "TypeIPCRendererEvent",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Upstream::FileSystemProviderErrorCode.d::FileSystemProviderErrorCode",

		CanonicalName: "FileSystemProviderErrorCode",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Upstream::FileSystemProviderErrorCode.d::FileType",

		CanonicalName: "FileType",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Upstream::Glob.d::IGlobOptions",

		CanonicalName: "IGlobOptions",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Types::Upstream::Glob.d::ParsedPattern",

		CanonicalName: "ParsedPattern",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierRemoteProcedureCallValue",

		CanonicalName: "TierRemoteProcedureCallValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierHTTPProxyValue",

		CanonicalName: "TierHTTPProxyValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierLoggerValue",

		CanonicalName: "TierLoggerValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFileSystemValue",

		CanonicalName: "TierFileSystemValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFindFilesValue",

		CanonicalName: "TierFindFilesValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierGlobValue",

		CanonicalName: "TierGlobValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierFileWatcherValue",

		CanonicalName: "TierFileWatcherValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSchemeAssetsValue",

		CanonicalName: "TierSchemeAssetsValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierConfigurationValue",

		CanonicalName: "TierConfigurationValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDiagnosticsValue",

		CanonicalName: "TierDiagnosticsValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierClipboardValue",

		CanonicalName: "TierClipboardValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierOpenExternalValue",

		CanonicalName: "TierOpenExternalValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDocumentMirrorValue",

		CanonicalName: "TierDocumentMirrorValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionActivationValue",

		CanonicalName: "TierExtensionActivationValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionScanValue",

		CanonicalName: "TierExtensionScanValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierModuleCacheValue",

		CanonicalName: "TierModuleCacheValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTelemetryValue",

		CanonicalName: "TierTelemetryValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierIPCValue",

		CanonicalName: "TierIPCValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTerminalValue",

		CanonicalName: "TierTerminalValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSCMValue",

		CanonicalName: "TierSCMValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierDebugValue",

		CanonicalName: "TierDebugValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierLanguageFeaturesValue",

		CanonicalName: "TierLanguageFeaturesValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierSearchValue",

		CanonicalName: "TierSearchValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierOutputChannelValue",

		CanonicalName: "TierOutputChannelValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierNativeHostValue",

		CanonicalName: "TierNativeHostValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTreeViewValue",

		CanonicalName: "TierTreeViewValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierStorageValue",

		CanonicalName: "TierStorageValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierModelValue",

		CanonicalName: "TierModelValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierTasksValue",

		CanonicalName: "TierTasksValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierAuthValue",

		CanonicalName: "TierAuthValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierEncryptionValue",

		CanonicalName: "TierEncryptionValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierExtensionHostValue",

		CanonicalName: "TierExtensionHostValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::TierWebSocketValue",

		CanonicalName: "TierWebSocketValue",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::LandTierGlobals",

		CanonicalName: "LandTierGlobals",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::ImportMeta",

		CanonicalName: "ImportMeta",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Utility::Tier::LandTierEnvironment",

		CanonicalName: "LandTierEnvironment",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Environment",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::Clock",

		CanonicalName: "Clock",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::Timer",

		CanonicalName: "Timer",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WatchFileChange",

		CanonicalName: "WatchFileChange",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::ProviderRegistrationResult",

		CanonicalName: "ProviderRegistrationResult",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchDiagnostics",

		CanonicalName: "WorkbenchDiagnostics",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchInitState",

		CanonicalName: "WorkbenchInitState",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchIntegrationConfig",

		CanonicalName: "WorkbenchIntegrationConfiguration",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkspaceContext",

		CanonicalName: "WorkspaceContext",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeWorkspace",

		CanonicalName: "VSCodeWorkspace",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeWorkSpaceFolder",

		CanonicalName: "VSCodeWorkSpaceFolder",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeFileSystemProvider",

		CanonicalName: "VSCodeFileSystemProvider",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::VSCodeAPI",

		CanonicalName: "VSCodeAPI",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchFileServiceLike",

		CanonicalName: "WorkbenchFileServiceLike",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Implementation::WorkbenchIntegrationImplementation::WorkbenchFileChange",

		CanonicalName: "WorkbenchFileChange",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Interface::WorkbenchIntegrationService::Interface",

		CanonicalName: "Interface",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::ProviderRegistrationResult::Interface",

		CanonicalName: "Interface",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkbenchDiagnostics::Interface",

		CanonicalName: "Interface",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkbenchIntegrationConfig::Interface",

		CanonicalName: "Interface",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Configuration::WorkspaceContext::Interface",

		CanonicalName: "Interface",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Error::WorkbenchIntegrationError::Class",

		CanonicalName: "Class",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::Error::WorkbenchIntegrationErrorCode::Enum",

		CanonicalName: "ErrorWorkbenchIntegrationErrorCode",

		OldPath: P469,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::State::WorkbenchInitState::Interface",

		CanonicalName: "Interface",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Source::Workbench::Type::WorkbenchIntegrationType::State::WorkbenchState::Enum",

		CanonicalName: "StateWorkbenchState",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::DisposableLeakTracker.test::Leaky",

		CanonicalName: "Leaky",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::ExtensionHostPort.test::FakePort",

		CanonicalName: "FakePort",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::ExtensionHostPort.test::FakeMessageChannel",

		CanonicalName: "FakeMessageChannel",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::gRPCChannelClient.test::gRPCTransport",

		CanonicalName: "gRPCTransport",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::gRPCChannelClient.test::FakeTransportState",

		CanonicalName: "FakeTransportState",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::MistTransport.test::FakeSocket",

		CanonicalName: "FakeSocket",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::gRPCChannelClient",

		CanonicalName: "gRPCChannelClient",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::gRPCStreamSession",

		CanonicalName: "gRPCStreamSession",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::FakeStream",

		CanonicalName: "FakeStream",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::NativeH2Transport.test::FakeSession",

		CanonicalName: "FakeSession",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::ServerWebSocketClient.test::FakeWebSocket",

		CanonicalName: "FakeWebSocket",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::ServerWebSocketClient.test::TestWebSocket",

		CanonicalName: "TestWebSocket",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::ShimInterceptors.test::FakeXHR",

		CanonicalName: "FakeXHR",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::VinegRPCRoute.test::Route",

		CanonicalName: "Route",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Wind::Test::WebSocketTier.test::FakeSocket",

		CanonicalName: "FakeSocket",

		OldPath: P480,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Source::Telemetry::Bridge::CaptureEvent::Properties",

		CanonicalName: "Properties",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Source::Worker::CSS::Load::Window",

		CanonicalName: "Window",

		OldPath: P482,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Source::Worker::Policy::WorkerApplication::Interface",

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
		ID: "Worker::Source::Worker::Policy::Window",

		CanonicalName: "Window",

		OldPath: P484,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Source::Worker::Register::Window",

		CanonicalName: "Window",

		OldPath: P485,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Test::Register.test::Deferred",

		CanonicalName: "Deferred",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Test::Register.test::LoadOptions",

		CanonicalName: "LoadOptions",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Interface,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Test::Worker.test::Handler",

		CanonicalName: "Handler",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Test::Worker.test::FakeCache",

		CanonicalName: "FakeCache",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Storage",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Worker::Test::Worker.test::FakeCaches",

		CanonicalName: "FakeCaches",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::lanes::browser::UsageError",

		CanonicalName: "UsageError",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::lanes::browser::CLIUsageError",

		CanonicalName: "CLIUsageError",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::lib::browser-cdp::CdpConnection",

		CanonicalName: "CdpConnection",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::lib::browser-repl::ReplClient",

		CanonicalName: "ReplClient",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::lib::manifest::ManifestError",

		CanonicalName: "ManifestError",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Test::run::UsageError",

		CanonicalName: "UsageError",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
];
