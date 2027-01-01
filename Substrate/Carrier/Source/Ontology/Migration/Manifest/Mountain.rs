//! # Carrier::Ontology::Migration::Manifest::Mountain: Element/Mountain declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Element/Mountain.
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
	"Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs";

const P1: &str =
	"Element/Mountain/Composition/Configuration/Source/Model/Cache/Tests.rs";

const P2: &str =
	"Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs";

const P3: &str = "Element/Mountain/Composition/Configuration/Source/Registry/SettleRegistries/Reactor/Tests.rs";

const P4: &str = "Element/Mountain/Composition/Configuration/Source/Registry/SettleRegistries/Reactor.rs";

const P5: &str =
	"Element/Mountain/Composition/Configuration/Source/Tauri/Asset_Plan.rs";

const P6: &str =
	"Element/Mountain/Composition/Configuration/Source/Tauri/Asset_Proactor.rs";

const P7: &str = "Element/Mountain/Composition/Configuration/Source/Tauri/Embedded_Assets.rs";

const P8: &str = "Element/Mountain/Configuration/Build/Discover.rs";

const P9: &str = "Element/Mountain/Configuration/Build/Reactor/Manifest.rs";

const P10: &str = "Element/Mountain/Configuration/Build/Reactor.rs";

const P11: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/CustomDocumentStateDTO.rs";

const P12: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/DocumentStateDTO/ApplyOutcome.rs";

const P13: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/DocumentStateDTO.rs";

const P14: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCModelContentChangeDTO.rs";

const P15: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Document/RPCRangeDTO.rs";

const P16: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ExtensionDescriptionStateDTO.rs";

const P17: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Extension/ProviderRegistrationDTO.rs";

const P18: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/OutputChannelStateDTO.rs";

const P19: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TerminalStateDTO/ProcessKillerHandle.rs";

const P20: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TerminalStateDTO/PTYMasterHandle.rs";

const P21: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TerminalStateDTO.rs";

const P22: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/TreeViewStateDTO.rs";

const P23: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WebviewStateDTO.rs";

const P24: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Surface/WindowStateDTO.rs";

const P25: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/MergedConfigurationStateDTO.rs";

const P26: &str = "Element/Mountain/Configuration/Source/ApplicationState/DTO/Workspace/WorkSpaceFolderStateDTO.rs";

const P27: &str = "Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CacheBlob.rs";

const P28: &str = "Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/LoadFromCache/CachedEntry.rs";

const P29: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState/SharedApplicationState.rs";

const P30: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState.rs";

const P31: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Event.rs";

const P32: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/FlushHook.rs";

const P33: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Kind.rs";

const P34: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Registry.rs";

const P35: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Scope.rs";

const P36: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Subscription.rs";

const P37: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/Reactor/Command.rs";

const P38: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/Reactor/ConfigurationReactor.rs";

const P39: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/Reactor/Handle.rs";

const P40: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/Command.rs";

const P41: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/Handle.rs";

const P42: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/MementoReactor.rs";

const P43: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/Snapshot.rs";

const P44: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/ReactorMemento/Test/SetGetValueClearReplaceParity.rs";

const P45: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState.rs";

const P46: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/CommandRegistryCommand.rs";

const P47: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/CommandRegistryHandle.rs";

const P48: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/CommandRegistryReactor.rs";

const P49: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/RegistrySnapshot.rs";

const P50: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/StateCommand.rs";

const P51: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/StateHandle.rs";

const P52: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry/Reactor/StateReactor.rs";

const P53: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ExtensionRegistry.rs";

const P54: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/Reactor/Command.rs";

const P55: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/Reactor/Handle.rs";

const P56: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/Reactor/ProviderRegistrationReactor.rs";

const P57: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/Reactor/Snapshot.rs";

const P58: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs";

const P59: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ScannedExtensions/Reactor/Command.rs";

const P60: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ScannedExtensions/Reactor/Handle.rs";

const P61: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ScannedExtensions/Reactor/ScannedExtensionsReactor.rs";

const P62: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ScannedExtensions/Reactor/Snapshot.rs";

const P63: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ScannedExtensions.rs";

const P64: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/State.rs";

const P65: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics/Reactor/Command.rs";

const P66: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics/Reactor/DiagnosticsReactor.rs";

const P67: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics/Reactor/Handle.rs";

const P68: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics/Reactor/Snapshot.rs";

const P69: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Diagnostics.rs";

const P70: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers/Reactor/Command.rs";

const P71: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers/Reactor/Handle.rs";

const P72: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers/Reactor/MarkersReactor.rs";

const P73: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers/Reactor/Snapshot.rs";

const P74: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs";

const P75: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationData.rs";

const P76: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/EntryCommand.rs";

const P77: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/EntryHandle.rs";

const P78: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/EntryReactor.rs";

const P79: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/EntrySnapshot.rs";

const P80: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/TypeKeyCommand.rs";

const P81: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/TypeKeyHandle.rs";

const P82: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/TypeKeyReactor.rs";

const P83: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState/Reactor/TypeKeySnapshot.rs";

const P84: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Decorations/DecorationsState.rs";

const P85: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Documents/Reactor/Command.rs";

const P86: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Documents/Reactor/DocumentReactor.rs";

const P87: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Documents/Reactor/Handle.rs";

const P88: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Documents.rs";

const P89: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/KeybindingEntry.rs";

const P90: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/Keybindings.rs";

const P91: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/KeybindingState.rs";

const P92: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/Reactor/Command.rs";

const P93: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/Reactor/Handle.rs";

const P94: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/Reactor/KeybindingsReactor.rs";

const P95: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/Reactor/Snapshot.rs";

const P96: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/ResolvedKeybindingCache.rs";

const P97: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/ResolvedKeybindingStamp.rs";

const P98: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/History.rs";

const P99: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/NavigationHistoryState.rs";

const P100: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/Reactor/Command.rs";

const P101: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/Reactor/Handle.rs";

const P102: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/Reactor/NavigationHistoryReactor.rs";

const P103: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/NavigationHistory/Reactor/Snapshot.rs";

const P104: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/WorkingCopy/Reactor/Command.rs";

const P105: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/WorkingCopy/Reactor/Handle.rs";

const P106: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/WorkingCopy/Reactor/WorkingCopyReactor.rs";

const P107: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/WorkingCopy.rs";

const P108: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/ExtensionMetadata/Reactor/Command.rs";

const P109: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/ExtensionMetadata/Reactor/ExtensionMetadataReactor.rs";

const P110: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/ExtensionMetadata/Reactor/Handle.rs";

const P111: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/ExtensionMetadata/Reactor/Snapshot.rs";

const P112: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/ExtensionMetadata/Reactor/Test/MergeReplaceRemoveClearParity.rs";

const P113: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/BreakpointEntry.rs";

const P114: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugAdapterDescriptorFactoryRegistration.rs";

const P115: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugConfigurationProviderRegistration.rs";

const P116: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugSessionEntry.rs";

const P117: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs";

const P118: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/PendingCommand.rs";

const P119: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/PendingHandle.rs";

const P120: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/PendingReactor.rs";

const P121: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/PendingSnapshot.rs";

const P122: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/RegistryCommand.rs";

const P123: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/RegistryHandle.rs";

const P124: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/RegistryReactor.rs";

const P125: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/RegistrySnapshot.rs";

const P126: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/SessionCommand.rs";

const P127: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/SessionHandle.rs";

const P128: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/SessionReactor.rs";

const P129: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/Reactor/SessionSnapshot.rs";

const P130: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Phase.rs";

const P131: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Reactor/Command.rs";

const P132: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Reactor/Handle.rs";

const P133: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Reactor/LifecycleReactor.rs";

const P134: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Reactor/Snapshot.rs";

const P135: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase/Reactor/Transition.rs";

const P136: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/LifecyclePhase.rs";

const P137: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/IDCounter.rs";

const P138: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/Command.rs";

const P139: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/Handle.rs";

const P140: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/IDCounterCommand.rs";

const P141: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/IDCounterHandle.rs";

const P142: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/IDCounterReactor.rs";

const P143: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/RegistryReactor.rs";

const P144: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/Snapshot.rs";

const P145: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Registry.rs";

const P146: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/State.rs";

const P147: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core.rs";

const P148: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ChatState.rs";

const P149: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/EditorState.rs";

const P150: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/LanguageModelState.rs";

const P151: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/NotebookState.rs";

const P152: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs";

const P153: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs";

const P154: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks/Reactor/Command.rs";

const P155: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks/Reactor/TasksHandle.rs";

const P156: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks/Reactor/TasksReactor.rs";

const P157: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks/Reactor/TasksSnapshot.rs";

const P158: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Tasks.rs";

const P159: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/ExternalURIOpenerRegistration.rs";

const P160: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/ExternalURIOpenersReactor/Command.rs";

const P161: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/ExternalURIOpenersReactor/Handle.rs";

const P162: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/ExternalURIOpenersReactor/Reactor.rs";

const P163: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/ExternalURIOpenersReactor/Snapshot.rs";

const P164: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/LanguageProviderCancellations/Command.rs";

const P165: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/LanguageProviderCancellations/Handle.rs";

const P166: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/LanguageProviderCancellations/Reactor.rs";

const P167: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/LanguageProviderCancellations/Snapshot.rs";

const P168: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/CancelOutcome.rs";

const P169: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/Command.rs";

const P170: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/Handle.rs";

const P171: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/Reactor.rs";

const P172: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State/SearchReactor/Snapshot.rs";

const P173: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/State.rs";

const P174: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/OutputChannels/Reactor/Command.rs";

const P175: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/OutputChannels/Reactor/Handle.rs";

const P176: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/OutputChannels/Reactor/OutputChannelsReactor.rs";

const P177: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/OutputChannels/Reactor/Snapshot.rs";

const P178: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/OutputChannels.rs";

const P179: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/AutoReplyRule.rs";

const P180: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/Terminals.rs";

const P181: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState/Reactor/Command.rs";

const P182: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState/Reactor/Handle.rs";

const P183: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState/Reactor/Snapshot.rs";

const P184: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState/Reactor/StartOutcome.rs";

const P185: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState/Reactor/TerminalRegistryReactor.rs";

const P186: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals/TerminalState.rs";

const P187: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/TreeViews/Reactor/Command.rs";

const P188: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/TreeViews/Reactor/Handle.rs";

const P189: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/TreeViews/Reactor/Snapshot.rs";

const P190: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/TreeViews/Reactor/TreeViewsReactor.rs";

const P191: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/TreeViews.rs";

const P192: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewPerformance.rs";

const P193: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewProviderRegistration.rs";

const P194: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewRuntime.rs";

const P195: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState/Reactor/Command.rs";

const P196: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState/Reactor/Handle.rs";

const P197: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState/Reactor/Snapshot.rs";

const P198: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState/Reactor/WebviewsReactor.rs";

const P199: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs";

const P200: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/TestProviderState/Reactor/Command.rs";

const P201: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/TestProviderState/Reactor/Handle.rs";

const P202: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/TestProviderState/Reactor/Snapshot.rs";

const P203: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/TestProviderState/Reactor/TestProviderReactor.rs";

const P204: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/TestProviderState.rs";

const P205: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/UIState/Reactor/Command.rs";

const P206: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/UIState/Reactor/Handle.rs";

const P207: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/UIState/Reactor/UIStateReactor.rs";

const P208: &str =
	"Element/Mountain/Configuration/Source/ApplicationState/State/UIState.rs";

const P209: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/Reactor/Command.rs";

const P210: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/Reactor/Handle.rs";

const P211: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/Reactor/Snapshot.rs";

const P212: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/Reactor/WorkspaceStateReactor.rs";

const P213: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/WindowFocusTransition.rs";

const P214: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState/Workspace.rs";

const P215: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkspaceState.rs";

const P216: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/Cache/CacheEntry.rs";

const P217: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/DNSPort.rs";

const P218: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/ServiceRegistry/LocalService.rs";

const P219: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/ServiceRegistry/ServiceRegistry.rs";

const P220: &str = "Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/FolderQuery.rs";

const P221: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/CertificateInfo.rs";

const P222: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/CertificateManager.rs";

const P223: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/CertValidityResult.rs";

const P224: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/CertificateManager/ServerCertData.rs";

const P225: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSHealthStatus.rs";

const P226: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSResolutionResult.rs";

const P227: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/DNSServerInfo.rs";

const P228: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ForwardAllowList.rs";

const P229: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ZoneInfo.rs";

const P230: &str = "Element/Mountain/Configuration/Source/Binary/Build/Support/DNSCommands/DTO/ZoneRecord.rs";

const P231: &str =
	"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Alerts.rs";

const P232: &str =
	"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Callbacks.rs";

const P233: &str = "Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Alert.rs";

const P234: &str = "Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Snapshot/Configuration.rs";

const P235: &str = "Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Snapshot/Documents.rs";

const P236: &str =
	"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Reply.rs";

const P237: &str =
	"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Request.rs";

const P238: &str = "Element/Mountain/Configuration/Source/Binary/Host/DeepLink/Parse/Outcome.rs";

const P239: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Forward/SendFailure.rs";

const P240: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/Guard.rs";

const P241: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/ReadFailure.rs";

const P242: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/Record.rs";

const P243: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Lock/State/Owned.rs";

const P244: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Startup/Claim.rs";

const P245: &str = "Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Startup/ClaimOutcome.rs";

const P246: &str = "Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse/Outcome.rs";

const P247: &str = "Element/Mountain/Configuration/Source/Binary/Initialize/StateBuild/StateBuildConfig.rs";

const P248: &str = "Element/Mountain/Configuration/Source/Binary/IPC/Workspace/VineSubscribeCommand/NotificationFramePayload.rs";

const P249: &str = "Element/Mountain/Configuration/Source/Binary/IPC/Workspace/WorkSpaceFolderCommand/WorkSpaceFolderPayload.rs";

const P250: &str =
	"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Outcome.rs";

const P251: &str = "Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run/RuntimeConfig.rs";

const P252: &str =
	"Element/Mountain/Configuration/Source/Binary/Main/Entry/State/Prepared.rs";

const P253: &str = "Element/Mountain/Configuration/Source/Boundary/Summary.rs";

const P254: &str =
	"Element/Mountain/Configuration/Source/CLI/LaunchOverrides.rs";

const P255: &str = "Element/Mountain/Configuration/Source/CLI/Root.rs";

const P256: &str = "Element/Mountain/Configuration/Source/CLI/Run/Outcome.rs";

const P257: &str = "Element/Mountain/Configuration/Source/CLI/Verb.rs";

const P258: &str =
	"Element/Mountain/Configuration/Source/Command/Composition.rs";

const P259: &str =
	"Element/Mountain/Configuration/Source/Command/Relay/CommandRelay.rs";

const P260: &str =
	"Element/Mountain/Configuration/Source/Command/Relay/SkyCommandRelay.rs";

const P261: &str = "Element/Mountain/Configuration/Source/Environment/Core/MountainEnvironment/Types/MountainEnvironment.rs";

const P262: &str = "Element/Mountain/Configuration/Source/Environment/Core/Utility/EnhanceShellEnvironment/State/Probe.rs";

const P263: &str = "Element/Mountain/Configuration/Source/Environment/Core/Utility/ProcessMetrics/CPUPercent.rs";

const P264: &str = "Element/Mountain/Configuration/Source/Environment/Interface/OutputProvider/ChannelContent/Types/ChannelsState.rs";

const P265: &str = "Element/Mountain/Configuration/Source/Environment/Interface/OutputProvider/ChannelVisibility/Types/ChannelsState.rs";

const P266: &str = "Element/Mountain/Configuration/Source/Environment/Interface/TreeViewProvider/StatePersistence/TreeViewsState.rs";

const P267: &str = "Element/Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider/Types/UserInterfaceRequest.rs";

const P268: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Cache/State/Entry.rs";

const P269: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Messaging/Types/WebviewMessage.rs";

const P270: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Messaging/Types/WebviewMessageContext.rs";

const P271: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Types/WebviewMessageContext.rs";

const P272: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/WebviewLifecycleState.rs";

const P273: &str = "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/WebviewMessage.rs";

const P274: &str = "Element/Mountain/Configuration/Source/Environment/Language/KeybindingProvider/State/KeybindingRule.rs";

const P275: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/DataTransfer/Guard/RequestGuard.rs";

const P276: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/DataTransfer/State/FileKey.rs";

const P277: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Dispatch/InvokeProvider/State/CancelOnDrop.rs";

const P278: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/InlineList.rs";

const P279: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/Kind.rs";

const P280: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/Phase.rs";

const P281: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/Provider.rs";

const P282: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/Registry.rs";

const P283: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Lifecycle/Types/Session.rs";

const P285: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Code.rs";

const P286: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/CodeSpec.rs";

const P287: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Languages.rs";

const P288: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Python.rs";

const P289: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Shell.rs";

const P290: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Sink.rs";

const P291: &str = "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Theme.rs";

const P292: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Config.rs";

const P293: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Event.rs";

const P294: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Invocation.rs";

const P295: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Metrics.rs";

const P296: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Outcome.rs";

const P297: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Policy.rs";

const P298: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/Runtime.rs";

const P299: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Proactor/State.rs";

const P300: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/APIDescriptor.rs";

const P301: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs";

const P302: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Descriptor.rs";

const P303: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Gap.rs";

const P304: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/ProtocolDescriptor.rs";

const P305: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/RegistrationWire.rs";

const P306: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Summary.rs";

const P307: &str = "Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Test.rs";

const P308: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Cache.rs";

const P309: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Export.rs";

const P310: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Filter.rs";

const P311: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/History/Entry.rs";

const P312: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/History.rs";

const P313: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Suppression/Rule.rs";

const P314: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/DiagnosticProvider/Suppression.rs";

const P315: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Discovery/HostProbe.rs";

const P316: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Types/Injection.rs";

const P317: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalEnvironmentCollection/Types/ExtensionCollection.rs";

const P318: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalEnvironmentCollection/Types/Mutator.rs";

const P319: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalEnvironmentCollection/Types/MutatorType.rs";

const P320: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider/TerminalDataEvent.rs";

const P321: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Extensions/ExtensionTerminal.rs";

const P322: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Output/ReplayRouter.rs";

const P323: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Output/ReplayShard.rs";

const P324: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestControllerState.rs";

const P325: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestResult.rs";

const P326: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestRun.rs";

const P327: &str = "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/TestRunStatus.rs";

const P328: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Queue/State/Entry.rs";

const P329: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/BestEffortMetrics.rs";

const P330: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Config.rs";

const P331: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Gap.rs";

const P332: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/GapKind.rs";

const P333: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Job.rs";

const P334: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Lane.rs";

const P335: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Proactor.rs";

const P336: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/State.rs";

const P337: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Test/Support.rs";

const P338: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Transport.rs";

const P339: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/VineTransport.rs";

const P340: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/WorkerGuard.rs";

const P341: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Types/DedupEntry.rs";

const P342: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Types/PriorityState.rs";

const P343: &str = "Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Types/PriorityWaiter.rs";

const P344: &str = "Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/Compression/OpenOutcome.rs";

const P345: &str = "Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/Debouncer/CountingWriter.rs";

const P346: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CommandProvider/Contract/ImplExecutor.rs";

const P347: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CommandProvider/Types/CommandHandler.rs";

const P348: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/Loading/State/CachedSettingsValue.rs";

const P349: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/Runtime/Change.rs";

const P350: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/Runtime/Layers.rs";

const P351: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/Runtime/Scope.rs";

const P352: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/Runtime/Validate.rs";

const P353: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue/PendingFdConfigurationSave.rs";

const P354: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Registry/ProviderCapabilitiesOf.rs";

const P355: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Types/CustomEditorDocumentState.rs";

const P356: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Types/CustomEditorEdit.rs";

const P357: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Types/CustomEditorNavigationState.rs";

const P358: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Types/CustomEditorPhase.rs";

const P359: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileSystemProvider/Registry/Types/Registration.rs";

const P360: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileSystemProvider/Registry/Types/State.rs";

const P361: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherIgnore/IgnoreSegments.rs";

const P362: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Deferred/DeferredWatcher.rs";

const P363: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Filters/WatchFilter.rs";

const P364: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Watchers/DedupKey.rs";

const P365: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Watchers/WatcherEntry.rs";

const P366: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Watchers/WatcherState.rs";

const P367: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Contract/ImplSearch/Reactor.rs";

const P368: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchLane.rs";

const P369: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchTopK.rs";

const P370: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/CaptureGroup.rs";

const P371: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/ColumnRange.rs";

const P372: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/FileMatch.rs";

const P373: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/PerFileSink.rs";

const P374: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/SearchResults.rs";

const P375: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextMatch.rs";

const P376: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchOptions.rs";

const P377: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Types/TextSearchQuery.rs";

const P378: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Cache/FindFilesCacheEntry.rs";

const P379: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Cache/FindFilesCacheKey.rs";

const P380: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Contract/ImplWorkspaceProvider.rs";

const P381: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/ParseWorkspaceFile.rs";

const P382: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Search/Session/SearchInvocation.rs";

const P383: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Search/Session/SearchSessionGuard.rs";

const P384: &str = "Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/ToWorkspaceFolders/Folder.rs";

const P385: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/Gallery/Options/Query_Options.rs";

const P386: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/Gallery/Version/Candidate/Version_Candidate.rs";

const P387: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/Scanner/Test/ManifestProjectionParity.rs";

const P388: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Contract/InstallError.rs";

const P389: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Contract/InstallOutcome.rs";

const P390: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Contract/ManifestFacts.rs";

const P391: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Contract/SignatureReport.rs";

const P392: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Verify/Cms_SignedData.rs";

const P393: &str = "Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Verify/Signature_Manifest.rs";

const P394: &str = "Element/Mountain/Configuration/Source/ExtHostRPC/MainThreadCommandsShape/$executeCommand.rs";

const P395: &str =
	"Element/Mountain/Configuration/Source/FactTable/Contract/Trait.rs";

const P396: &str =
	"Element/Mountain/Configuration/Source/FactTable/Shapes/Constant_Row.rs";

const P397: &str =
	"Element/Mountain/Configuration/Source/FactTable/Shapes/Lifecycle_Row.rs";

const P398: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Rest/AgentDirectories.rs";

const P399: &str =
	"Element/Mountain/Configuration/Source/FactTable/Tables/Rest/Constants.rs";

const P400: &str =
	"Element/Mountain/Configuration/Source/FactTable/Tables/Rest/Lifecycle.rs";

const P401: &str = "Element/Mountain/Configuration/Source/FactTable/Tables/Rest/TauriConfig.rs";

const P402: &str =
	"Element/Mountain/Configuration/Source/FeatureAvailability/Fallback.rs";

const P403: &str =
	"Element/Mountain/Configuration/Source/FeatureAvailability/Report.rs";

const P404: &str =
	"Element/Mountain/Configuration/Source/FeatureAvailability/Select.rs";

const P405: &str = "Element/Mountain/Configuration/Source/FileSystem/Struct.rs";

const P406: &str = "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CachedMessage.rs";

const P407: &str = "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CollaborationPermissions.rs";

const P408: &str = "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/CollaborationSession.rs";

const P409: &str =
	"Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/Features.rs";

const P410: &str = "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/MessageCache.rs";

const P411: &str = "Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/PerformanceStats.rs";

const P412: &str =
	"Element/Mountain/Configuration/Source/IPC/Cancellation/State/Admission.rs";

const P413: &str =
	"Element/Mountain/Configuration/Source/IPC/Cancellation/State/Eviction.rs";

const P414: &str =
	"Element/Mountain/Configuration/Source/IPC/Cancellation/State/InFlight.rs";

const P415: &str =
	"Element/Mountain/Configuration/Source/IPC/Cancellation/State/Registry.rs";

const P416: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Contract/ChannelFrame.rs";

const P417: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Contract/ChannelReply.rs";

const P418: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Contract/Shared.rs";

const P419: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Dispatch/Command.rs";

const P420: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Protocol/Shape/Frame.rs";

const P421: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Published.rs";

const P422: &str =
	"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Reply.rs";

const P423: &str =
	"Element/Mountain/Configuration/Source/IPC/ChannelServer/Server/Begin.rs";

const P424: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Server/CallKind.rs";

const P425: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/Server/Listener.rs";

const P426: &str =
	"Element/Mountain/Configuration/Source/IPC/ChannelServer/Server/Server.rs";

const P427: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/StorageChannel/Outcome.rs";

const P428: &str = "Element/Mountain/Configuration/Source/IPC/ChannelServer/VQL/Model/Value.rs";

const P429: &str = "Element/Mountain/Configuration/Source/IPC/CommandDescriptor/CommandDescriptor.rs";

const P430: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/Context.rs";

const P431: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/Row.rs";

const P432: &str = "Element/Mountain/Configuration/Source/IPC/Common/ConnectionStatus/ConnectionState.rs";

const P433: &str =
	"Element/Mountain/Configuration/Source/IPC/Common/ConnectionStatus.rs";

const P434: &str = "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/HealthIssue.rs";

const P435: &str = "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/HealthMonitor.rs";

const P436: &str = "Element/Mountain/Configuration/Source/IPC/Common/HealthStatus/SeverityLevel.rs";

const P437: &str = "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCCommand/Enum.rs";

const P438: &str = "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCCommand.rs";

const P439: &str = "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCMessage.rs";

const P440: &str = "Element/Mountain/Configuration/Source/IPC/Common/MessageType/IPCResponse.rs";

const P441: &str = "Element/Mountain/Configuration/Source/IPC/Common/MessageType/MessagePriority.rs";

const P442: &str = "Element/Mountain/Configuration/Source/IPC/Common/PerformanceMetrics/PerformanceMetrics.rs";

const P443: &str = "Element/Mountain/Configuration/Source/IPC/Common/PerformanceMetrics/ThroughputMetrics.rs";

const P444: &str = "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceEndpoint.rs";

const P445: &str = "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceInfo.rs";

const P446: &str = "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServicePerformance.rs";

const P447: &str = "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceRegistry.rs";

const P448: &str = "Element/Mountain/Configuration/Source/IPC/Common/ServiceInfo/ServiceState.rs";

const P449: &str = "Element/Mountain/Configuration/Source/IPC/ConfigurationBridge/ConfigurationStatus.rs";

const P450: &str =
	"Element/Mountain/Configuration/Source/IPC/ConfigurationBridge.rs";

const P451: &str =
	"Element/Mountain/Configuration/Source/IPC/DevLog/Dedup/DedupState.rs";

const P452: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Actor.rs";

const P453: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Command.rs";

const P454: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Config.rs";

const P455: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Event.rs";

const P456: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Handle.rs";

const P457: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Outcome.rs";

const P458: &str =
	"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Status.rs";

const P459: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorCodecs/Codecs.rs";

const P460: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorCodecs/DescriptorArg.rs";

const P461: &str = "Element/Mountain/Configuration/Source/IPC/ReactorCodecs/DescriptorCodec.rs";

const P462: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorCodecs/MethodCodec.rs";

const P463: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorCodecs/ParamCodec.rs";

const P464: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorCodecs/Summary.rs";

const P471: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Providers.rs";

const P472: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Runtime.rs";

const P473: &str = "Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/UIState.rs";

const P474: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/ArgKind.rs";

const P475: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/ArgSource.rs";

const P476: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/ArgSpec.rs";

const P477: &str = "Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/CancelPolicy.rs";

const P478: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/Lane.rs";

const P479: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorDescriptor/ResultKind.rs";

const P486: &str = "Element/Mountain/Configuration/Source/IPC/ReactorObservation/Attributes.rs";

const P487: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorObservation/Discard.rs";

const P488: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorObservation/Failure.rs";

const P489: &str = "Element/Mountain/Configuration/Source/IPC/ReactorObservation/FailureRing.rs";

const P490: &str = "Element/Mountain/Configuration/Source/IPC/ReactorObservation/Invocation.rs";

const P491: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorObservation/Report.rs";

const P492: &str = "Element/Mountain/Configuration/Source/IPC/ReactorObservation/SpanAttributes.rs";

const P493: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorParity/Case.rs";

const P494: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorParity/Catalog.rs";

const P495: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorParity/Entry.rs";

const P496: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorParity/Source.rs";

const P497: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorParity/Summary.rs";

const P498: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Canonical.rs";

const P499: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorSchema/Provenance.rs";

const P500: &str =
	"Element/Mountain/Configuration/Source/IPC/SkyEmit/Coalesce.rs";

const P501: &str =
	"Element/Mountain/Configuration/Source/IPC/SkyEmit/EmitMeasured.rs";

const P502: &str = "Element/Mountain/Configuration/Source/IPC/SkyEmit/Test.rs";

const P503: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthIssue.rs";

const P504: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthIssueType.rs";

const P505: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/HealthMonitor.rs";

const P506: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceInfo.rs";

const P507: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceMetrics.rs";

const P508: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceRegistry.rs";

const P509: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/ServiceStatus.rs";

const P510: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Health/SeverityLevel.rs";

const P511: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/ComprehensiveStatusReport.rs";

const P512: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/ConnectionStatus.rs";

const P513: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/IPCStatusReport.rs";

const P514: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/MessageStats.rs";

const P515: &str = "Element/Mountain/Configuration/Source/IPC/StatusReporter/Report/PerformanceMetrics.rs";

const P516: &str =
	"Element/Mountain/Configuration/Source/IPC/StatusReporter/Reporter.rs";

const P517: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Compression/MessageCompressor.rs";

const P518: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Connection/ConnectionHandle.rs";

const P519: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Connection/ConnectionHealthChecker.rs";

const P520: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Connection/ConnectionPool.rs";

const P521: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Connection/ConnectionStats.rs";

const P522: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/EncryptedMessage.rs";

const P523: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Permission.rs";

const P524: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/PermissionManager.rs";

const P525: &str =
	"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/Role.rs";

const P526: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecureMessageChannel.rs";

const P527: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityContext.rs";

const P528: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEvent.rs";

const P529: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecurityEventType.rs";

const P530: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/ConnectionStatus.rs";

const P531: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/ListenerCallback.rs";

const P532: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/TauriIPCMessage.rs";

const P533: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/TauriIPCServer/Dispatch/Fanout.rs";

const P534: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/TauriIPCServer/Dispatch/IncomingMessage/Test.rs";

const P535: &str = "Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Server/TauriIPCServer.rs";

const P536: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/ChangeType.rs";

const P537: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/DocumentChange.rs";

const P538: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/DocumentSynchronization.rs";

const P539: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/SynchronizedDocument.rs";

const P540: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/SyncState.rs";

const P541: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Document/SyncStatus.rs";

const P542: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/GridLayout.rs";

const P543: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/LayoutState.rs";

const P544: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/RealTimeUpdate.rs";

const P545: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/RealTimeUpdateManager.rs";

const P546: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/UIStateSynchronization.rs";

const P547: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/ViewState.rs";

const P548: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/DocumentSync/Command.rs";

const P549: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/DocumentSync/DocumentSyncReactor.rs";

const P550: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/DocumentSync/Handle.rs";

const P551: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/PerformanceStats/Command.rs";

const P552: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/PerformanceStats/Handle.rs";

const P553: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/PerformanceStats/PerformanceStatsReactor.rs";

const P554: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/RealtimeUpdates/Command.rs";

const P555: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/RealtimeUpdates/Handle.rs";

const P556: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/RealtimeUpdates/RealtimeUpdatesReactor.rs";

const P557: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/UIState/Command.rs";

const P558: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/UIState/Handle.rs";

const P559: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Reactor/UIState/UIStateReactor.rs";

const P560: &str = "Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync.rs";

const P561: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/NLSConfiguration.rs";

const P562: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/ProductConfiguration.rs";

const P563: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration/Versions.rs";

const P564: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/MountainSandboxConfiguration.rs";

const P565: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FilesToWait.rs";

const P566: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FileToDiff.rs";

const P567: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/FileToOpenOrCreate.rs";

const P568: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/Logger.rs";

const P569: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/OSInfo.rs";

const P570: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/Types/Profiles.rs";

const P571: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindConfigurationService.rs";

const P572: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindDesktopConfiguration.rs";

const P573: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindEnvironmentService.rs";

const P574: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindFileService.rs";

const P575: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindServiceAdapter.rs";

const P576: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceAdapters/WindStorageService.rs";

const P577: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/ForwardToCocoon.rs";

const P578: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs";

const P579: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tab/TabSnapshot.rs";

const P580: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Routing/RouteTier.rs";

const P581: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Secrets/Operations/SecretsWorkbench.rs";

const P582: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/ExtensionInstall/Fn.rs";

const P583: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/ExtensionInstall/Signature_Plan.rs";

const P584: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Acquire/Contract/Guard.rs";

const P585: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Contract/ExtensionState.rs";

const P586: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Contract/Waiter.rs";

const P587: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Reactor/Command.rs";

const P588: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Reactor/LockReactor.rs";

const P589: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Reactor/Router.rs";

const P590: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Grove/Lifecycle/Registered.rs";

const P591: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Config.rs";

const P592: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Event.rs";

const P593: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Key.rs";

const P594: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Metrics.rs";

const P595: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Outcome.rs";

const P596: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Policy.rs";

const P597: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Runtime.rs";

const P598: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/State.rs";

const P599: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Test.rs";

const P600: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Ticket.rs";

const P601: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/InstallProactor/Work.rs";

const P602: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/Descriptor/FileOpenFd/Contract/FdTable.rs";

const P603: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeDialog/DialogFilter.rs";

const P604: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Clipboard/ClipboardPNG/Chunk_View.rs";

const P605: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Info/GetSystemIdleTime.rs";

const P606: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Info/HostProbe/Thermal_State.rs";

const P607: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/HostMisc/Proxy/Windows_Proxy_Settings.rs";

const P608: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Power/PowerSaveBlocker/On_Battery.rs";

const P609: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Power/PowerSaveBlocker.rs";

const P610: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs";

const P611: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Open/OpenExternal/Contract/OpenerCandidate.rs";

const P612: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Open/OpenExternal/Contract/OpenerEvaluation.rs";

const P613: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Process/MCP/Registry.rs";

const P614: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Diagnostic/BootMarks/Contract/Pending.rs";

const P615: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Actor.rs";

const P616: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Command.rs";

const P617: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Event.rs";

const P618: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Handle.rs";

const P619: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Limits.rs";

const P620: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Outcome.rs";

const P621: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Snapshot.rs";

const P622: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Status.rs";

const P623: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/Update/Shared/Air.rs";

const P624: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataProfiles/Registry.rs";

const P625: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Workspace/ManagedSettings/Normalize/Contract/Encode.rs";

const P626: &str = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Workspace/ManagedSettings/State/Policy/Kind.rs";

const P627: &str = "Element/Mountain/Configuration/Source/Library/Tables/TauriSecurity/Verify.rs";

const P628: &str = "Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/ForwardCocoonLogs.rs";

const P629: &str = "Element/Mountain/Configuration/Source/ProcessManagement/NodeResolver/Contract/NodeSource.rs";

const P630: &str = "Element/Mountain/Configuration/Source/ProcessManagement/NodeResolver/Contract/ResolvedNode.rs";

const P631: &str = "Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement/Lifecycle/ServerState.rs";

const P632: &str = "Element/Mountain/Configuration/Source/Route/Dimension/ExtensionHost/Enum.rs";

const P633: &str =
	"Element/Mountain/Configuration/Source/Route/Dimension/Shell/Enum.rs";

const P634: &str =
	"Element/Mountain/Configuration/Source/Route/Dimension/Transport/Enum.rs";

const P635: &str =
	"Element/Mountain/Configuration/Source/Route/Dimension/Workbench/Enum.rs";

const P636: &str = "Element/Mountain/Configuration/Source/Route/Record.rs";

const P638: &str = "Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/ChannelSession.rs";

const P639: &str = "Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/Dispatcher/SkyEmitHandler.rs";

const P640: &str = "Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Dispatcher/Route.rs";

const P641: &str = "Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/SpawnChannelReadPump.rs";

const P642: &str =
	"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService.rs";

const P643: &str =
	"Element/Mountain/Configuration/Source/RPC/ReactorRPC/Classify.rs";

const P644: &str =
	"Element/Mountain/Configuration/Source/RPC/ReactorRPC/Observe.rs";

const P645: &str =
	"Element/Mountain/Configuration/Source/RPC/ReactorRPC/Snapshot.rs";

const P646: &str =
	"Element/Mountain/Configuration/Source/RPC/Service/Commands/Command.rs";

const P647: &str = "Element/Mountain/Configuration/Source/RPC/Service/Commands/CommandValidation.rs";

const P648: &str = "Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationScope.rs";

const P649: &str = "Element/Mountain/Configuration/Source/RPC/Service/Configuration/ConfigurationUpdate.rs";

const P650: &str = "Element/Mountain/Configuration/Source/RPC/Service/Telemetry/ServiceMetrics.rs";

const P651: &str = "Element/Mountain/Configuration/Source/RPC/Service/Telemetry/TelemetryService.rs";

const P652: &str =
	"Element/Mountain/Configuration/Source/RPC/Service/Telemetry/TraceSpan.rs";

const P653: &str =
	"Element/Mountain/Configuration/Source/RPC/Service/Terminals.rs";

const P654: &str = "Element/Mountain/Configuration/Source/RPC/Service/Vine/VineConnectionInfo.rs";

const P655: &str = "Element/Mountain/Configuration/Source/RPC/Service/Vine/VineServiceStatus.rs";

const P656: &str = "Element/Mountain/Configuration/Source/RPC/Service/Workspace/TextDocumentInfo.rs";

const P657: &str = "Element/Mountain/Configuration/Source/RPC/Service/Workspace/WorkspaceFolder.rs";

const P658: &str = "Element/Mountain/Configuration/Source/RPC/Service/Workspace/WorkspaceService.rs";

const P659: &str =
	"Element/Mountain/Configuration/Source/RunTime/ApplicationRunTime.rs";

const P660: &str = "Element/Mountain/Configuration/Source/RunTime/Execute/ReactorLanes/Handle.rs";

const P661: &str = "Element/Mountain/Configuration/Source/RunTime/Execute/ReactorLanes/Lane.rs";

const P662: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Event.rs";

const P663: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Flow.rs";

const P664: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Machine.rs";

const P665: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Phase.rs";

const P666: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Record.rs";

const P667: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Refusal.rs";

const P668: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Run.rs";

const P669: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Snapshot.rs";

const P670: &str =
	"Element/Mountain/Configuration/Source/RunTime/Lifecycle/State.rs";

const P671: &str =
	"Element/Mountain/Configuration/Source/Shim/SwallowMap/RedirectTarget.rs";

const P672: &str =
	"Element/Mountain/Configuration/Source/Shim/SwallowMap/SwallowAction.rs";

const P673: &str =
	"Element/Mountain/Configuration/Source/Surface/Projection.rs";

const P674: &str = "Element/Mountain/Configuration/Source/TileSet/Layer.rs";

const P675: &str = "Element/Mountain/Configuration/Source/TileSet/Manual.rs";

const P676: &str = "Element/Mountain/Configuration/Source/TileSet/Override.rs";

const P677: &str = "Element/Mountain/Configuration/Source/TileSet/RPC.rs";

const P678: &str = "Element/Mountain/Configuration/Source/TileSet/Trait.rs";

const P679: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CommandInvocation.rs";

const P680: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Configuration/Request/ConfigurationRequest.rs";

const P681: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher/Provider/ProviderWatch.rs";

const P682: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors/SnippetContext.rs";

const P683: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels/SettingsSearch/Cancellation/SettingsSearchState.rs";

const P684: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/DocumentDiff/DocumentDiffMoves.rs";

const P685: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/Power/PowerNotify/SubscribeParameters.rs";

const P686: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/Power/PowerSnapshot.rs";

const P687: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/Power/Probes/IsOnBatteryPower.rs";

const P688: &str = "Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/Power/Probes/SystemIdleSeconds.rs";

const P689: &str = "Element/Mountain/Configuration/Source/Track/Effect/MappedEffectType/MappedEffect.rs";

const P690: &str = "Element/Mountain/Configuration/Source/Track/Evaluation.rs";

const P691: &str = "Element/Mountain/Configuration/Source/Track/Predicate.rs";

const P692: &str = "Element/Mountain/Configuration/Source/Transport/RendererAdapter/Contract/gRPCEmitter.rs";

const P693: &str = "Element/Mountain/Configuration/Source/Transport/RendererAdapter/Contract/RendererTransport.rs";

const P694: &str = "Element/Mountain/Configuration/Source/Transport/RendererAdapter/Operations/EmitOn.rs";

const P695: &str = "Element/Mountain/Configuration/Source/Transport/RendererAdapter/Transport/gRPCRendererTransport.rs";

const P696: &str = "Element/Mountain/Configuration/Source/Transport/RendererAdapter/Transport/TauriRendererTransport.rs";

const P697: &str = "Element/Mountain/Configuration/Source/Vine/Server/gRPCWeb/Service/gRPCWeb/ImplService.rs";

const P698: &str = "Element/Mountain/Configuration/Source/Vine/Server/gRPCWeb/Service/gRPCWeb.rs";

const P699: &str = "Element/Mountain/Configuration/Source/Vine/Server/gRPCWeb/Service/gRPCWebBody.rs";

const P700: &str = "Element/Mountain/Configuration/Source/Vine/Server/gRPCWeb/Service/gRPCWebLayer.rs";

const P701: &str = "Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/CocoonSession.rs";

const P702: &str = "Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/MountainVinegRPCService.rs";

const P703: &str = "Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/SpawnCocoonChannelReadPump.rs";

const P704: &str = "Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/VineIPCProvider.rs";

const P705: &str = "Element/Mountain/Configuration/Source/Vine/Server/RendererService/Contract/ConnectionStream.rs";

const P706: &str = "Element/Mountain/Configuration/Source/Vine/Server/RendererService/Contract/RendererConnection.rs";

const P707: &str = "Element/Mountain/Configuration/Source/Vine/Server/RendererService/Service/RendererService.rs";

const P708: &str = "Element/Mountain/Configuration/Source/Vine/Server/RendererService/Session/Admission.rs";

const P709: &str = "Element/Mountain/Configuration/Source/Vine/Server/RendererService/Session/Controller.rs";

const P710: &str = "Element/Mountain/Configuration/Source/Vine/Server/VineHostImpl/TauriRendererEmitter.rs";

const P711: &str = "Element/Mountain/Configuration/Source/VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize/Contract/CompareOperand.rs";

const P712: &str = "Element/Mountain/Configuration/Source/VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize/Contract/CompareOperator.rs";

const P713: &str = "Element/Mountain/Configuration/Source/VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize/Contract/Token.rs";

const P714: &str = "Element/Mountain/Configuration/Source/VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize/Contract/WhenExpression.rs";

const P715: &str = "Element/Mountain/Configuration/Source/VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize/Parse/Parser.rs";

const P716: &str = "Element/Mountain/Configuration/Source/VSCode/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId/Resolve.rs";

const P717: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/authentication/getAccounts.rs";

const P718: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/authentication/getSession.rs";

const P719: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/commands/executeCommand.rs";

const P720: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/commands/getCommands.rs";

const P721: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/debug/breakpoints.rs";

const P722: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/appHost.rs";

const P723: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/appName.rs";

const P724: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/appRoot.rs";

const P725: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/asExternalUri.rs";

const P726: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/isAppPortable.rs";

const P727: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/isNewAppInstall.rs";

const P728: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/language.rs";

const P729: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/logLevel.rs";

const P730: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/machineId.rs";

const P731: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/remoteName.rs";

const P732: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/sessionId.rs";

const P733: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/shell.rs";

const P734: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/uiKind.rs";

const P735: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/env/uriScheme.rs";

const P736: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/extensions/all.rs";

const P737: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/languages/setLanguageConfiguration.rs";

const P738: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/languages/setTextDocumentLanguage.rs";

const P739: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/scm/createSourceControl.rs";

const P740: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/tasks/taskExecutions.rs";

const P741: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/createOutputChannel.rs";

const P742: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/createTreeView.rs";

const P743: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/createWebviewPanel.rs";

const P744: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showErrorMessage.rs";

const P745: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showInformationMessage.rs";

const P746: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/showInputBox.rs";

const P747: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showNotebookDocument.rs";

const P748: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/showOpenDialog.rs";

const P749: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/showQuickPick.rs";

const P750: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/showSaveDialog.rs";

const P751: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showTextDocument.rs";

const P752: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showWarningMessage.rs";

const P753: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/window/showWorkspaceFolderPick.rs";

const P754: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/window/withProgress.rs";

const P755: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/applyEdit.rs";

const P756: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/findFiles.rs";

const P757: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/workspace/getConfiguration.rs";

const P758: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/isTrusted.rs";

const P759: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/name.rs";

const P760: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/workspace/openTextDocument.rs";

const P761: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/rootPath.rs";

const P762: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/save.rs";

const P763: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI/workspace/saveAll.rs";

const P764: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/workspace/updateWorkspaceFolders.rs";

const P765: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/workspace/workspaceFile.rs";

const P766: &str = "Element/Mountain/Configuration/Source/VSCodeAPI/workspace/workspaceFolders.rs";

const P767: &str = "Element/Mountain/Lower/Configuration/Source/CLI/Root.rs";

const P768: &str = "Element/Mountain/Lower/Configuration/Source/CLI/Verb.rs";

const P769: &str =
	"Element/Mountain/Lower/Configuration/Source/Lowering/Contract/Context.rs";

const P770: &str = "Element/Mountain/Lower/Configuration/Source/Model/Expression/Arithmetic.rs";

const P771: &str = "Element/Mountain/Lower/Configuration/Source/Model/Expression/Comparison.rs";

const P772: &str = "Element/Mountain/Lower/Configuration/Source/Model/Expression/Expression.rs";

const P773: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Expression/Intrinsic.rs";

const P774: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Expression/Logic.rs";

const P775: &str = "Element/Mountain/Lower/Configuration/Source/Model/Expression/RecordField.rs";

const P776: &str = "Element/Mountain/Lower/Configuration/Source/Model/Operation/Instruction.rs";

const P777: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Operation/Kind.rs";

const P778: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Operation/Operation.rs";

const P779: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Field.rs";

const P780: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Module.rs";

const P781: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Parameter.rs";

const P782: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Projection.rs";

const P783: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Service.rs";

const P784: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Type.rs";

const P785: &str =
	"Element/Mountain/Lower/Configuration/Source/Model/Shape/Variant.rs";

const P786: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Delegation/Delegate.rs";

const P787: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Delegation/Realization.rs";

const P788: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Delegation/Stat/Found/Struct.rs";

const P789: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Contract/Struct.rs";

const P790: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Read/Collector/Struct.rs";

const P791: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Read/Located/Struct.rs";

const P792: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/FileType/Struct.rs";

const P793: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Literal/Collector/Struct.rs";

const P794: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Literal/Struct.rs";

const P795: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Policy/Collector/Struct.rs";

const P796: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Policy/Struct.rs";

const P797: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Priority/Struct.rs";

const P798: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Wire/Capability/Struct.rs";

const P799: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Wire/Codec/Found/Struct.rs";

const P800: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Wire/Dispatch/Collector/Struct.rs";

const P801: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Wire/Encoding/Found/Struct.rs";

const P802: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Wire/Event/Collector/Struct.rs";

const P803: &str = "Element/Mountain/Lower/Configuration/Source/Track/Declaration/Claims/Table.rs";

const P804: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Model/Domain.rs";

const P805: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Model/Finding.rs";

const P806: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Model/Provider.rs";

const P807: &str = "Element/Mountain/Lower/Configuration/Source/Track/Model/Reachability/Struct.rs";

const P808: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Model/Record.rs";

const P809: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Model/Step.rs";

const P810: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Pipeline/Emit/Struct.rs";

const P811: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Predicate/Enum.rs";

const P812: &str =
	"Element/Mountain/Lower/Configuration/Source/Track/Predicate/Evaluation.rs";

const P813: &str = "Element/Mountain/Test/App/FunctionalSmoke.mjs";

const P814: &str = "Element/Mountain/Test/ChannelServer/Server/Server_Batch_Order_And_Replies.rs";

const P815: &str =
	"Element/Mountain/Test/FeatureGates/Support/Reactor_Table.rs";

const P816: &str = "Element/Mountain/Test/Repl/Support/Connection.rs";

const P817: &str = "Element/Mountain/Test/Repl/Support/Endpoint.rs";

const P818: &str = "Element/Mountain/Test/Route/Branches/Variant_Campaign_Features_And_Runtime_Paths.rs";

const P819: &str =
	"Element/Mountain/Test/RouteSmoke/Support/ChildGuard/Struct.rs";

const P820: &str =
	"Element/Mountain/Test/RPC_Route_Gate/Support/FixtureLookup/Struct.rs";

const P821: &str = "Element/Mountain/Configuration/Source/Wiring/Descriptor.rs";

const P822: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Event.rs";

const P823: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/ConfigurationState/MementoChange/Target.rs";

const P824: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Editor/Keybindings/ResolvedKeybindingStamp.rs";

const P825: &str = "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugSessionEntry.rs";

const P826: &str = "Element/Mountain/Configuration/Source/Binary/Host/DeepLink/Parse/Target.rs";

const P827: &str =
	"Element/Mountain/Configuration/Source/IPC/Cancellation/State/Target.rs";

const P828: &str = "Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/Domain.rs";

const P829: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command/File.rs";

const P830: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Command.rs";

const P831: &str = "Element/Mountain/Configuration/Source/IPC/CommandRuntime/Decode/DecodedValue.rs";

const P832: &str = "Element/Mountain/Configuration/Source/IPC/CommandRuntime/ExecutionContext.rs";

const P833: &str = "Element/Mountain/Configuration/Source/IPC/CommandRuntime/Proactor/Completion.rs";

const P834: &str = "Element/Mountain/Configuration/Source/IPC/CommandRuntime/Proactor/Event.rs";

const P835: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Proactor.rs";

const P836: &str =
	"Element/Mountain/Configuration/Source/IPC/CommandRuntime/Slice.rs";

const P837: &str =
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Runtime.rs";

const P838: &str =
	"Element/Mountain/Configuration/Source/RPC/ReactorRPC/Snapshot.rs";

const P839: &str = "Element/Mountain/Configuration/Source/Wiring/Descriptor.rs";

const P840: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Contract/Struct.rs";

const P841: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Read/Collector/Struct.rs";

const P842: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Feature/Read/Located/Struct.rs";

const P843: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/FileType/Struct.rs";

const P844: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Literal/Collector/Struct.rs";

const P845: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Literal/Struct.rs";

const P846: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Policy/Collector/Struct.rs";

const P847: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Policy/Struct.rs";

const P848: &str = "Element/Mountain/Lower/Configuration/Source/Protocol/Source/Priority/Struct.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Composition::Fact::Agent::Fn::Row",

		CanonicalName: "Row",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Model::Cache::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Pipeline::Run::Trace",

		CanonicalName: "Trace",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Tests::Temp",

		CanonicalName: "Temp",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Place",

		CanonicalName: "Place",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Slot",

		CanonicalName: "Slot",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Output",

		CanonicalName: "Output",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Record",

		CanonicalName: "Record",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Context",

		CanonicalName: "Context",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Context",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Registry::SettleRegistries::Reactor::Delta",

		CanonicalName: "Delta",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::File",

		CanonicalName: "File",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Skip",

		CanonicalName: "Skip",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Ready",

		CanonicalName: "Ready",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Plan::Copy_Outcome",

		CanonicalName: "Copy_Outcome",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Mode",

		CanonicalName: "Mode",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Lane",

		CanonicalName: "Lane",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Phase",

		CanonicalName: "Phase",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::File_Outcome_Kind",

		CanonicalName: "File_Outcome_Kind",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::File_Record",

		CanonicalName: "File_Record",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Report",

		CanonicalName: "Report",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Failure",

		CanonicalName: "Failure",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Record",

		CanonicalName: "Record",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job_Record",

		CanonicalName: "Job_Record",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Options",

		CanonicalName: "Options",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Counters",

		CanonicalName: "Counters",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job_View",

		CanonicalName: "Job_View",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Event",

		CanonicalName: "Event",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Command",

		CanonicalName: "Command",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Task_Result",

		CanonicalName: "Task_Result",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Flight_Kind",

		CanonicalName: "Flight_Kind",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Flight",

		CanonicalName: "Flight",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Job",

		CanonicalName: "Job",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Start_Reply",

		CanonicalName: "Start_Reply",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Forward",

		CanonicalName: "Forward",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Owner",

		CanonicalName: "Owner",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Handle",

		CanonicalName: "Handle",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Asset_Proactor::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Composition::Tauri::Embedded_Assets::Summary",

		CanonicalName: "Summary",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Build::Discover::Found",

		CanonicalName: "Found",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Build::Discover::Tree",

		CanonicalName: "Tree",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Build::Reactor::Manifest::Entry",

		CanonicalName: "Entry",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Configuration::Build::Reactor::Unit",

		CanonicalName: "Unit",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct",

		CanonicalName: "DocumentCustomDocumentStateDTO",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum",

		CanonicalName: "DocumentStateDTOApplyOutcome",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::DocumentStateDTO::Struct",

		CanonicalName: "DocumentDocumentStateDTO",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::RPCModelContentChangeDTO::Struct",

		CanonicalName: "DocumentRPCModelContentChangeDTORowType",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Document::RPCRangeDTO::Struct",

		CanonicalName: "DocumentRPCRangeDTORowType",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct",

		CanonicalName: "ExtensionExtensionDescriptionStateDTO",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct",

		CanonicalName: "ExtensionProviderRegistrationDTO",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct",

		CanonicalName: "SurfaceOutputChannelStateDTO",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::ProcessKillerHandle::Type",

		CanonicalName: "TerminalStateDTOProcessKillerHandle",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::PTYMasterHandle::Type",

		CanonicalName: "TerminalStateDTOPTYMasterHandle",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TerminalStateDTO::Struct",

		CanonicalName: "SurfaceTerminalStateDTO",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct",

		CanonicalName: "SurfaceTreeViewStateDTO",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::WebviewStateDTO::Struct",

		CanonicalName: "SurfaceWebviewStateDTO",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Surface::WindowStateDTO::Struct",

		CanonicalName: "SurfaceWindowStateDTORowType",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct",

		CanonicalName: "WorkspaceMergedConfigurationStateDTO",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct",

		CanonicalName: "WorkspaceWorkSpaceFolderStateDTORowType",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CacheBlob::Struct",

		CanonicalName: "LoadFromCacheCacheBlob",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::Internal::ExtensionScanner::LoadFromCache::CachedEntry::Struct",

		CanonicalName: "LoadFromCacheCachedEntry",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ApplicationState::SharedApplicationState::Type",

		CanonicalName: "ApplicationStateSharedApplicationState",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ApplicationState::Struct",

		CanonicalName: "StateApplicationState",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::Struct",

		CanonicalName: "MementoChangeEventRow",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::FlushHook::Type",

		CanonicalName: "MementoChangeFlushHook",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Kind::Enum",

		CanonicalName: "MementoChangeKindEnum",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::ValueCallback",

		CanonicalName: "ValueCallback",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::TargetCallback",

		CanonicalName: "TargetCallback",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::ValueListener",

		CanonicalName: "ValueListener",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::TargetListener",

		CanonicalName: "TargetListener",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Registry::Struct",

		CanonicalName: "MementoChangeRegistryRow",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Scope::Enum",

		CanonicalName: "MementoChangeScopeEnum",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Subscription::Struct",

		CanonicalName: "MementoChangeSubscription",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::ConfigurationReactor::ConfigurationReactor",

		CanonicalName: "ConfigurationReactor",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Command::Command",

		CanonicalName: "Command",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::MementoReactor::MementoReactor",

		CanonicalName: "MementoReactor",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Snapshot::Type",

		CanonicalName: "ReactorMementoSnapshotType",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::SetGetValueClearReplaceParity::Reference",

		CanonicalName: "Reference",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::Struct",

		CanonicalName: "StateConfigurationState",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryCommand::CommandRegistryCommand",

		CanonicalName: "CommandRegistryCommand",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryHandle::CommandRegistryHandle",

		CanonicalName: "CommandRegistryHandle",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryReactor::CommandRegistryReactor",

		CanonicalName: "CommandRegistryReactor",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::RegistrySnapshot::RegistrySnapshot",

		CanonicalName: "RegistrySnapshot",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateCommand::StateCommand",

		CanonicalName: "StateCommand",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateHandle::StateHandle",

		CanonicalName: "StateHandle",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateReactor::StateReactor",

		CanonicalName: "StateReactor",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct",

		CanonicalName: "ExtensionStateExtensionRegistryRow",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct#2",

		CanonicalName: "ExtensionStateExtensionRegistryRow",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::ProviderRegistrationReactor::ProviderRegistrationReactor",

		CanonicalName: "ProviderRegistrationReactor",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Struct",

		CanonicalName: "ExtensionStateProviderRegistrationRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ProviderRegistration::Struct#2",

		CanonicalName: "ExtensionStateProviderRegistrationRow",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::ScannedExtensionsReactor::ScannedExtensionsReactor",

		CanonicalName: "ScannedExtensionsReactor",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Struct",

		CanonicalName: "ExtensionStateScannedExtensionsRow",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::ScannedExtensions::Struct#2",

		CanonicalName: "ExtensionStateScannedExtensionsRow",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ExtensionState::State::Struct",

		CanonicalName: "ExtensionStateStateRow",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::DiagnosticsReactor::DiagnosticsReactor",

		CanonicalName: "DiagnosticsReactor",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct",

		CanonicalName: "DiagnosticsDiagnostics",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::MarkersReactor::MarkersReactor",

		CanonicalName: "MarkersReactor",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct",

		CanonicalName: "DiagnosticsMarkers",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationData::Struct",

		CanonicalName: "DecorationsDecorationDataRowType",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryCommand::Command",

		CanonicalName: "Command",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryReactor::EntryReactor",

		CanonicalName: "EntryReactor",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntrySnapshot::Type",

		CanonicalName: "ReactorEntrySnapshot",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyCommand::Command",

		CanonicalName: "Command",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyReactor::TypeKeyReactor",

		CanonicalName: "TypeKeyReactor",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeySnapshot::Type",

		CanonicalName: "ReactorTypeKeySnapshot",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct",

		CanonicalName: "DecorationsDecorationsState",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::DocumentReactor::DocumentReactor",

		CanonicalName: "DocumentReactor",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Documents::Struct",

		CanonicalName: "EditorDocuments",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingEntry::Struct",

		CanonicalName: "KeybindingsKeybindingEntry",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Keybindings::Struct",

		CanonicalName: "KeybindingsKeybindings",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct",

		CanonicalName: "KeybindingsKeybindingStateRow",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct#2",

		CanonicalName: "KeybindingsKeybindingStateRow",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::KeybindingsReactor::KeybindingsReactor",

		CanonicalName: "KeybindingsReactor",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingCache::Struct",

		CanonicalName: "KeybindingsResolvedKeybindingCache",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::Struct",

		CanonicalName: "KeybindingsResolvedKeybindingStamp",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct",

		CanonicalName: "NavigationHistoryHistory",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct",

		CanonicalName: "NavigationHistoryNavigationHistoryStateRow",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct#2",

		CanonicalName: "NavigationHistoryNavigationHistoryStateRow",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::NavigationHistoryReactor::NavigationHistoryReactor",

		CanonicalName: "NavigationHistoryReactor",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::WorkingCopyReactor::WorkingCopyReactor",

		CanonicalName: "WorkingCopyReactor",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct",

		CanonicalName: "EditorWorkingCopy",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::ExtensionMetadataReactor::ExtensionMetadataReactor",

		CanonicalName: "ExtensionMetadataReactor",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::MergeReplaceRemoveClearParity::Reference",

		CanonicalName: "Reference",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Relation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct",

		CanonicalName: "DebugBreakpointEntryRowType",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::Struct",

		CanonicalName: "DebugDebugAdapterDescriptorFactoryRegistration",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::Struct",

		CanonicalName: "DebugDebugConfigurationProviderRegistration",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct",

		CanonicalName: "DebugDebugSessionEntry",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct",

		CanonicalName: "DebugDebugStateRow",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct#2",

		CanonicalName: "DebugDebugStateRow",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingCommand::PendingCommand",

		CanonicalName: "PendingCommand",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingReactor::PendingReactor",

		CanonicalName: "PendingReactor",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingSnapshot::PendingSnapshot",

		CanonicalName: "PendingSnapshot",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryCommand::RegistryCommand",

		CanonicalName: "RegistryCommand",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryReactor::RegistryReactor",

		CanonicalName: "RegistryReactor",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistrySnapshot::RegistrySnapshot",

		CanonicalName: "RegistrySnapshot",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionCommand::SessionCommand",

		CanonicalName: "SessionCommand",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionReactor::SessionReactor",

		CanonicalName: "SessionReactor",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionSnapshot::SessionSnapshot",

		CanonicalName: "SessionSnapshot",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::Type",

		CanonicalName: "LifecyclePhasePhaseType",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::LifecycleReactor::LifecycleReactor",

		CanonicalName: "LifecycleReactor",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Transition::Transition",

		CanonicalName: "Transition",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct",

		CanonicalName: "RuntimeLifecyclePhaseRow",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct#2",

		CanonicalName: "RuntimeLifecyclePhaseRow",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct",

		CanonicalName: "CoreIDCounterRow",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct#2",

		CanonicalName: "CoreIDCounterRow",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Legacy",

		CanonicalName: "Legacy",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::Change",

		CanonicalName: "Change",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::EntryChange",

		CanonicalName: "EntryChange",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterCommand::Command",

		CanonicalName: "Command",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterHandle::Handle",

		CanonicalName: "Handle",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::IDCounterReactor::IDCounterReactor",

		CanonicalName: "IDCounterReactor",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::RegistryReactor::RegistryReactor",

		CanonicalName: "RegistryReactor",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct",

		CanonicalName: "CoreRegistryRowType",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct#2",

		CanonicalName: "CoreRegistryRowType",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy",

		CanonicalName: "Legacy",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State::Struct",

		CanonicalName: "CoreStateRow",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedRegistry",

		CanonicalName: "SharedRegistry",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedRegistry#2",

		CanonicalName: "SharedRegistry",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedIDCounter",

		CanonicalName: "SharedIDCounter",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::SharedIDCounter#2",

		CanonicalName: "SharedIDCounter",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct",

		CanonicalName: "FeaturesChatState",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Struct",

		CanonicalName: "FeaturesEditorState",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct",

		CanonicalName: "FeaturesLanguageModelState",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Struct",

		CanonicalName: "FeaturesNotebookState",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct",

		CanonicalName: "FeaturesServiceState",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Struct",

		CanonicalName: "TestingTestingState",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksHandle::TasksHandle",

		CanonicalName: "TasksHandle",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksReactor::TasksReactor",

		CanonicalName: "TasksReactor",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksSnapshot::TasksSnapshot",

		CanonicalName: "TasksSnapshot",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Struct",

		CanonicalName: "RuntimeTasksRow",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Tasks::Struct#2",

		CanonicalName: "RuntimeTasksRow",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::Struct",

		CanonicalName: "StateExternalURIOpenerRegistration",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Reactor::ExternalURIOpenersReactor",

		CanonicalName: "ExternalURIOpenersReactor",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Command::Command",

		CanonicalName: "Command",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Reactor::LanguageProviderCancellationsReactor",

		CanonicalName: "LanguageProviderCancellationsReactor",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::CancelOutcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Reactor::SearchReactor",

		CanonicalName: "SearchReactor",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::SearchReactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::State::Struct",

		CanonicalName: "FeatureStateStateRow",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::OutputChannelsReactor::OutputChannelsReactor",

		CanonicalName: "OutputChannelsReactor",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct",

		CanonicalName: "SurfaceOutputChannels",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::Struct",

		CanonicalName: "TerminalsAutoReplyRule",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::Terminals::Struct",

		CanonicalName: "TerminalsTerminals",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::StartOutcome::Struct",

		CanonicalName: "ReactorStartOutcome",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::TerminalRegistryReactor::TerminalRegistryReactor",

		CanonicalName: "TerminalRegistryReactor",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct",

		CanonicalName: "TerminalsTerminalState",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Snapshot::Type",

		CanonicalName: "ReactorSnapshotTypeType",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::TreeViewsReactor::TreeViewsReactor",

		CanonicalName: "TreeViewsReactor",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::TreeViews::Struct",

		CanonicalName: "SurfaceTreeViews",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewPerformance::Struct",

		CanonicalName: "WebviewsWebviewPerformance",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct",

		CanonicalName: "WebviewsWebviewProviderRegistration",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct",

		CanonicalName: "WebviewsWebviewRuntime",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::WebviewsReactor::WebviewsReactor",

		CanonicalName: "WebviewsReactor",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct",

		CanonicalName: "WebviewsWebviewState",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Reactor::TestProviderReactor::TestProviderReactor",

		CanonicalName: "TestProviderReactor",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::TestProviderState::Struct",

		CanonicalName: "StateTestProviderState",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Reactor::UIStateReactor::UIStateReactor",

		CanonicalName: "UIStateReactor",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::UIState::Struct",

		CanonicalName: "StateUIState",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Snapshot::Struct",

		CanonicalName: "ReactorSnapshotRowType",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::WorkspaceStateReactor::WorkspaceStateReactor",

		CanonicalName: "WorkspaceStateReactor",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::WindowFocusTransition::Struct",

		CanonicalName: "WorkspaceStateWindowFocusTransition",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Workspace::Struct",

		CanonicalName: "WorkspaceStateWorkspace",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Struct",

		CanonicalName: "WorkspaceStateWorkspaceStateRow",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::WorkspaceState::WorkspaceState::Struct#2",

		CanonicalName: "WorkspaceStateWorkspaceStateRow",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::Scheme::Cache::CacheEntry::Struct",

		CanonicalName: "CacheCacheEntry",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::Scheme::DNSPort::Struct",

		CanonicalName: "SchemeDNSPort",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::ServiceRegistry::LocalService::Struct",

		CanonicalName: "ServiceRegistryLocalService",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Struct",

		CanonicalName: "ServiceRegistryServiceRegistry",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Builder::WindowBuild::FolderQuery::Initial",

		CanonicalName: "Initial",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertificateInfo::Struct",

		CanonicalName: "CertificateManagerCertificateInfo",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertificateManager::Struct",

		CanonicalName: "CertificateManagerCertificateManager",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::CertValidityResult::Struct",

		CanonicalName: "CertificateManagerCertValidityResult",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::CertificateManager::ServerCertData::Struct",

		CanonicalName: "CertificateManagerServerCertData",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSHealthStatus::Struct",

		CanonicalName: "DTODNSHealthStatus",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSResolutionResult::Struct",

		CanonicalName: "DTODNSResolutionResult",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::DNSServerInfo::Struct",

		CanonicalName: "DTODNSServerInfo",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ForwardAllowList::Struct",

		CanonicalName: "DTOForwardAllowList",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ZoneInfo::Struct",

		CanonicalName: "DTOZoneInfo",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Build::Support::DNSCommands::DTO::ZoneRecord::Struct",

		CanonicalName: "DTOZoneRecord",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Alerts::Record",

		CanonicalName: "Record",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Callbacks::Slot",

		CanonicalName: "Slot",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Alert::Options",

		CanonicalName: "Options",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Snapshot::Configuration::Layer",

		CanonicalName: "Layer",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Forms::Snapshot::Documents::Live",

		CanonicalName: "Live",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Reply::Failure",

		CanonicalName: "Failure",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DebugREPL::Request::Struct",

		CanonicalName: "DebugREPLRequestRow",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DeepLink::Parse::Outcome::Struct",

		CanonicalName: "ParseOutcomeRowType",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Forward::SendFailure::Enum",

		CanonicalName: "ForwardSendFailure",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::Guard::Struct",

		CanonicalName: "LockGuard",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::ReadFailure::Enum",

		CanonicalName: "LockReadFailure",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::Record::Struct",

		CanonicalName: "LockRecordRow",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Lock::State::Owned::Struct",

		CanonicalName: "StateOwned",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Startup::Claim::Recovery",

		CanonicalName: "Recovery",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Statement",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::SingleInstance::Startup::ClaimOutcome::Enum",

		CanonicalName: "StartupClaimOutcome",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Initialize::CLIParse::Outcome::Struct",

		CanonicalName: "CLIParseOutcomeRow",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Initialize::StateBuild::StateBuildConfig::Struct",

		CanonicalName: "StateBuildConfiguration",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::IPC::Workspace::VineSubscribeCommand::NotificationFramePayload::Struct",

		CanonicalName: "VineSubscribeCommandNotificationFramePayload",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::Struct",

		CanonicalName: "WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::Parse::Outcome::Struct",

		CanonicalName: "ParseOutcomeRowType",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::Parse::Run::RuntimeConfig::Config",

		CanonicalName: "Configuration",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Main::Entry::State::Prepared::Struct",

		CanonicalName: "StatePrepared",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Boundary::Summary::Struct",

		CanonicalName: "BoundarySummaryRow",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::CLI::LaunchOverrides::Struct",

		CanonicalName: "CLILaunchOverrides",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P255,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::CLI::Run::Outcome::Enum",

		CanonicalName: "RunOutcomeEnum",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Command::Composition::Relay",

		CanonicalName: "Relay",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Command::Composition::Relay#2",

		CanonicalName: "Relay",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Composite",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Command::Relay::CommandRelay::Trait",

		CanonicalName: "RelayCommandRelay",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Command::Relay::SkyCommandRelay::Struct",

		CanonicalName: "RelaySkyCommandRelay",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::Struct",

		CanonicalName: "TypesMountainEnvironment",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Core::Utility::EnhanceShellEnvironment::State::Probe::Struct",

		CanonicalName: "StateProbe",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Core::Utility::ProcessMetrics::CPUPercent::FileTime",

		CanonicalName: "FileTime",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelContent::Types::ChannelsState::Type",

		CanonicalName: "TypesChannelsStateTypeType",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelContent::Types::ChannelsState::Type#2",

		CanonicalName: "TypesChannelsStateTypeType",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState::Type",

		CanonicalName: "TypesChannelsStateTypeType",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::OutputProvider::ChannelVisibility::Types::ChannelsState::Type#2",

		CanonicalName: "TypesChannelsStateTypeType",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::TreeViewProvider::StatePersistence::TreeViewsState::Type",

		CanonicalName: "StatePersistenceTreeViewsState",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::UserInterfaceProvider::Types::UserInterfaceRequest::Struct",

		CanonicalName: "TypesUserInterfaceRequest",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Cache::State::Entry::Struct",

		CanonicalName: "StateEntryRowType",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessage::Struct",

		CanonicalName: "TypesWebviewMessage",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Messaging::Types::WebviewMessageContext::Struct",

		CanonicalName: "TypesWebviewMessageContextRow",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::Types::WebviewMessageContext::Struct",

		CanonicalName: "TypesWebviewMessageContextRowType",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::WebviewLifecycleState::Enum",

		CanonicalName: "WebviewProviderWebviewLifecycleState",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Interface::WebviewProvider::WebviewMessage::Struct",

		CanonicalName: "WebviewProviderWebviewMessageRow",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::KeybindingProvider::State::KeybindingRule::Struct",

		CanonicalName: "StateKeybindingRule",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Guard::RequestGuard::Struct",

		CanonicalName: "GuardRequestGuardRow",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::DataTransfer::State::FileKey::Type",

		CanonicalName: "StateFileKey",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::State::CancelOnDrop::Struct",

		CanonicalName: "StateCancelOnDrop",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::InlineList::Struct",

		CanonicalName: "TypesInlineList",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Kind::Enum",

		CanonicalName: "TypesKindEnum",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Phase::Enum",

		CanonicalName: "TypesPhaseEnum",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Provider::Struct",

		CanonicalName: "TypesProvider",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Registry::Struct",

		CanonicalName: "TypesRegistryRow",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Types::Session::Struct",

		CanonicalName: "TypesSession",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Code::Declaration",

		CanonicalName: "Declaration",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Code::State",

		CanonicalName: "State",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::CodeSpec::Spec",

		CanonicalName: "Spec",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Languages::Language",

		CanonicalName: "Language",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Python::Declaration",

		CanonicalName: "Declaration",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Python::State",

		CanonicalName: "State",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Shell::Declaration",

		CanonicalName: "Declaration",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Shell::State",

		CanonicalName: "State",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Sink::Sink",

		CanonicalName: "Sink",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Theme::Style",

		CanonicalName: "Style",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::LanguageFeatureProvider::SyntaxHighlighting::Theme::Scope",

		CanonicalName: "Scope",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Config::Config",

		CanonicalName: "Configuration",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Event::CompletionEvent",

		CanonicalName: "CompletionEvent",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Target",

		CanonicalName: "Target",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation",

		CanonicalName: "Invocation",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::ProtocolInvocation",

		CanonicalName: "ProtocolInvocation",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::InvokerFuture",

		CanonicalName: "InvokerFuture",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::Invoker",

		CanonicalName: "Invoker",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Invocation::ProtocolInvoker",

		CanonicalName: "ProtocolInvoker",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Metrics::Metrics",

		CanonicalName: "Metrics",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::ProviderError",

		CanonicalName: "ProviderError",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::ProviderGap",

		CanonicalName: "ProviderGap",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime",

		CanonicalName: "Runtime",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::Runtime::Pending",

		CanonicalName: "Pending",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderReply",

		CanonicalName: "ProviderReply",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderFailure",

		CanonicalName: "ProviderFailure",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::State",

		CanonicalName: "State",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Proactor::State::ProviderProactor",

		CanonicalName: "ProviderProactor",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::APIDescriptor::APIDescriptor",

		CanonicalName: "APIDescriptor",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Catalog::Catalog",

		CanonicalName: "Catalog",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Catalog::KindBuilder",

		CanonicalName: "KindBuilder",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Descriptor::Descriptor",

		CanonicalName: "Descriptor",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Gap::Gap",

		CanonicalName: "Gap",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::ProtocolDescriptor::ProtocolMethod",

		CanonicalName: "ProtocolMethod",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::ProtocolDescriptor::ProtocolDescriptor",

		CanonicalName: "ProtocolDescriptor",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::RegistrationWire::RegistrationWire",

		CanonicalName: "RegistrationWire",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Providers::Summary::Summary",

		CanonicalName: "Summary",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Language::ReactorProviders::Test::DropFlag",

		CanonicalName: "DropFlag",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Cache::State",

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
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Export::Format",

		CanonicalName: "Format",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Filter::Spec",

		CanonicalName: "Spec",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Filter::HistoryQuery",

		CanonicalName: "HistoryQuery",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::History::Entry::Struct",

		CanonicalName: "HistoryEntryRowType",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::History::State",

		CanonicalName: "State",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Suppression::Rule::Struct",

		CanonicalName: "SuppressionRuleRow",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::DiagnosticProvider::Suppression::RegistryState",

		CanonicalName: "RegistryState",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::Terminal::Discovery::HostProbe::HostProbe",

		CanonicalName: "HostProbe",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::Terminal::Types::Injection::Struct",

		CanonicalName: "TypesInjection",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::ExtensionCollection::Struct",

		CanonicalName: "TypesExtensionCollection",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::Mutator::Struct",

		CanonicalName: "TypesMutator",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalEnvironmentCollection::Types::MutatorType::Enum",

		CanonicalName: "TypesMutatorType",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::TerminalDataEvent::Struct",

		CanonicalName: "ImplTerminalProviderTerminalDataEvent",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Extensions::ExtensionTerminal::Struct",

		CanonicalName: "ExtensionsExtensionTerminal",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayRouter::ShardHandle",

		CanonicalName: "ShardHandle",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayRouter::ReplayRouter",

		CanonicalName: "ReplayRouter",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::TerminalReplay",

		CanonicalName: "TerminalReplay",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Partition",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayCommand",

		CanonicalName: "ReplayCommand",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayEvent",

		CanonicalName: "ReplayEvent",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TerminalProvider::Output::ReplayShard::ReplayShard",

		CanonicalName: "ReplayShard",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Partition",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestControllerState::Struct",

		CanonicalName: "TestProviderTestControllerState",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestResult::Struct",

		CanonicalName: "TestProviderTestResultRowType",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestRun::Struct",

		CanonicalName: "TestProviderTestRun",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Runtime::TestProvider::TestRunStatus::Enum",

		CanonicalName: "TestProviderTestRunStatusEnumType",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Queue::State::Entry::Struct",

		CanonicalName: "StateEntryRowType",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::BestEffortMetrics::BestEffortMetrics",

		CanonicalName: "BestEffortMetrics",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Config::Config",

		CanonicalName: "Configuration",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Gap::Gap",

		CanonicalName: "Gap",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::GapKind::GapKind",

		CanonicalName: "GapKind",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Job::Job",

		CanonicalName: "Job",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Lane::Lane",

		CanonicalName: "Lane",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Proactor::Proactor",

		CanonicalName: "Proactor",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::State::State",

		CanonicalName: "State",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Support::FakeError",

		CanonicalName: "FakeError",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test::Support::FakeTransport",

		CanonicalName: "FakeTransport",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::Transport::Transport",

		CanonicalName: "Transport",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::VineTransport::VineTransport",

		CanonicalName: "VineTransport",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::ReactorBestEffort::WorkerGuard::WorkerGuard",

		CanonicalName: "WorkerGuard",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::DedupEntry::Struct",

		CanonicalName: "TypesDedupEntry",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::PriorityState::Struct",

		CanonicalName: "TypesPriorityState",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::IPCProvider::Types::PriorityWaiter::Struct",

		CanonicalName: "TypesPriorityWaiter",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::StorageProvider::Compression::OpenOutcome::Enum",

		CanonicalName: "CompressionOpenOutcome",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Transport::StorageProvider::Debouncer::CountingWriter::Struct",

		CanonicalName: "DebouncerCountingWriter",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Gap",

		CanonicalName: "Gap",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::State",

		CanonicalName: "State",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Contract::ImplExecutor::RelayRendererCommandTest::StubRelay",

		CanonicalName: "StubRelay",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CommandProvider::Types::CommandHandler::Enum",

		CanonicalName: "TypesCommandHandler",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Loading::State::CachedSettingsValue::Struct",

		CanonicalName: "StateCachedSettingsValue",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Change::Change",

		CanonicalName: "Change",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Layers::Layers",

		CanonicalName: "Layers",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Scope::Scope",

		CanonicalName: "Scope",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Scope",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::Runtime::Validate::Issue",

		CanonicalName: "Issue",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::ConfigurationProvider::UpdateValue::PendingFdConfigurationSave::PendingEntry",

		CanonicalName: "PendingEntry",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Registry::ProviderCapabilitiesOf::Struct",

		CanonicalName: "RegistryProviderCapabilitiesOf",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorDocumentState::Struct",

		CanonicalName: "TypesCustomEditorDocumentState",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorEdit::Struct",

		CanonicalName: "TypesCustomEditorEdit",

		OldPath: P356,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorNavigationState::Struct",

		CanonicalName: "TypesCustomEditorNavigationState",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorNavigationState::Change",

		CanonicalName: "Change",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase::Enum",

		CanonicalName: "TypesCustomEditorPhase",

		OldPath: P358,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct",

		CanonicalName: "TypesRegistration",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileSystemProvider::Registry::Types::State::Struct",

		CanonicalName: "TypesStateRow",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherIgnore::IgnoreSegments::Cached",

		CanonicalName: "Cached",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Deferred::DeferredWatcher::Struct",

		CanonicalName: "DeferredDeferredWatcher",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Filters::WatchFilter::Struct",

		CanonicalName: "FiltersWatchFilter",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::DedupKey::Type",

		CanonicalName: "WatchersDedupKey",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherEntry::Struct",

		CanonicalName: "WatchersWatcherEntry",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::FileWatcherProvider::State::Watchers::WatcherState::Struct",

		CanonicalName: "WatchersWatcherState",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::GapKind",

		CanonicalName: "GapKind",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Gap",

		CanonicalName: "Gap",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::State",

		CanonicalName: "State",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Contract::ImplSearch::Reactor::Degradation::Recorder",

		CanonicalName: "Recorder",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchLane::SearchLane",

		CanonicalName: "SearchLane",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK::Struct",

		CanonicalName: "HelpersSearchTopK",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK::Retained",

		CanonicalName: "Retained",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::CaptureGroup::Struct",

		CanonicalName: "TypesCaptureGroupRowType",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Group_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::ColumnRange::Struct",

		CanonicalName: "TypesColumnRangeRowType",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::FileMatch::Struct",

		CanonicalName: "TypesFileMatchRowType",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::PerFileSink::Struct",

		CanonicalName: "TypesPerFileSink",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::SearchResults::Struct",

		CanonicalName: "TypesSearchResultsRow",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::SearchResults::Struct#2",

		CanonicalName: "TypesSearchResultsRow",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextMatch::Struct",

		CanonicalName: "TypesTextMatchRowType",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextSearchOptions::Struct",

		CanonicalName: "TypesTextSearchOptionsRowType",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::SearchProvider::Types::TextSearchQuery::Struct",

		CanonicalName: "TypesTextSearchQueryRowType",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheEntry::Struct",

		CanonicalName: "CacheFindFilesCacheEntry",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Cache::FindFilesCacheKey::Struct",

		CanonicalName: "CacheFindFilesCacheKey",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::SingleFlightRole",

		CanonicalName: "SingleFlightRole",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceProvider::LeaderGuard",

		CanonicalName: "LeaderGuard",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::ParseWorkspaceFile::Struct",

		CanonicalName: "WorkspaceProviderParseWorkspaceFile",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchInvocation::Struct",

		CanonicalName: "SessionSearchInvocation",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::Search::Session::SearchSessionGuard::Struct",

		CanonicalName: "SessionSearchSessionGuard",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Folder::Struct",

		CanonicalName: "ToWorkspaceFoldersFolder",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::Gallery::Options::Query_Options::Struct",

		CanonicalName: "OptionsQuery_Options",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate::Struct",

		CanonicalName: "CandidateVersion_Candidate",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::Scanner::Test::ManifestProjectionParity::Case",

		CanonicalName: "Case",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::InstallError::Enum",

		CanonicalName: "ContractInstallError",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::InstallOutcome::Struct",

		CanonicalName: "ContractInstallOutcome",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::ManifestFacts::Struct",

		CanonicalName: "ContractManifestFacts",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::SignatureReport::Trust",

		CanonicalName: "Trust",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Contract::SignatureReport::Struct",

		CanonicalName: "ContractSignatureReport",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Cms_SignedData::Signer",

		CanonicalName: "Signer",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Cms_SignedData::Tlv",

		CanonicalName: "Tlv",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Manifest::Entry",

		CanonicalName: "Entry",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Manifest::Struct",

		CanonicalName: "VerifySignature_Manifest",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ExtHostRPC::MainThreadCommandsShape::$executeCommand::Struct",

		CanonicalName: "executeCommand",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Contract::Trait::Trait",

		CanonicalName: "FactTableContract",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Shapes::Constant_Row::Struct",

		CanonicalName: "ShapesConstant_Row",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Shapes::Lifecycle_Row::Struct",

		CanonicalName: "ShapesLifecycle_Row",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::AgentDirectories::Struct",

		CanonicalName: "RestAgentDirectories",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::Constants::Struct",

		CanonicalName: "RestConstants",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::Lifecycle::Struct",

		CanonicalName: "RestLifecycle",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FactTable::Tables::Rest::TauriConfig::Struct",

		CanonicalName: "TauriConfiguration",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::NoticeFields",

		CanonicalName: "NoticeFields",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::Notice",

		CanonicalName: "Notice",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Status",

		CanonicalName: "Status",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatus",

		CanonicalName: "CapabilityStatus",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Counts",

		CanonicalName: "Counts",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::Report",

		CanonicalName: "Report",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::Selection",

		CanonicalName: "Selection",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FileSystem::Struct::Struct",

		CanonicalName: "MountainFileSystem",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CachedMessage::Struct",

		CanonicalName: "AdvancedFeaturesCachedMessage",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CollaborationPermissions::Struct",

		CanonicalName: "AdvancedFeaturesCollaborationPermissions",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::CollaborationSession::Struct",

		CanonicalName: "AdvancedFeaturesCollaborationSession",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::Features::Struct",

		CanonicalName: "AdvancedFeaturesFeatures",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::MessageCache::Struct",

		CanonicalName: "AdvancedFeaturesMessageCache",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::AdvancedFeatures::PerformanceStats::Struct",

		CanonicalName: "AdvancedFeaturesPerformanceStats",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Admission::Struct",

		CanonicalName: "StateAdmission",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Evicted",

		CanonicalName: "Evicted",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Report",

		CanonicalName: "Report",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Candidate",

		CanonicalName: "Candidate",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Gap",

		CanonicalName: "Gap",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::State",

		CanonicalName: "State",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Eviction::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::InFlight::Struct",

		CanonicalName: "StateInFlight",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Registry::Type",

		CanonicalName: "StateRegistryType",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::ChannelFrame::Struct",

		CanonicalName: "ContractChannelFrame",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::ChannelReply::Struct",

		CanonicalName: "ContractChannelReply",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Contract::Shared::Type",

		CanonicalName: "ContractShared",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Dispatch::Command::Request",

		CanonicalName: "Request",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Protocol::Shape::Frame::Enum",

		CanonicalName: "ShapeFrame",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Registry::Published::Struct",

		CanonicalName: "RegistryPublished",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Registry::Reply::Struct",

		CanonicalName: "RegistryReplyRow",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Begin::Enum",

		CanonicalName: "ServerBegin",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::CallKind::Enum",

		CanonicalName: "ServerCallKind",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Listener::Struct",

		CanonicalName: "ServerListener",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::Server::Server::Struct",

		CanonicalName: "ServerServer",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::StorageChannel::Outcome::Struct",

		CanonicalName: "StorageChannelOutcomeRow",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ChannelServer::VQL::Model::Value::Enum",

		CanonicalName: "ModelValueEnum",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::CommandDescriptor::Struct",

		CanonicalName: "CommandDescriptor",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["CommandDescriptorContext", "CommandDescriptorRow"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::Context::Enum",

		CanonicalName: "CommandDescriptorContext",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandDescriptor::Row::Struct",

		CanonicalName: "CommandDescriptorRow",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &["CommandDescriptorContext"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ConnectionStatus::ConnectionState::Enum",

		CanonicalName: "ConnectionStatusConnectionState",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ConnectionStatus::Struct",

		CanonicalName: "CommonConnectionStatus",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::HealthIssue::Enum",

		CanonicalName: "HealthStatusHealthIssue",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::HealthMonitor::Struct",

		CanonicalName: "HealthStatusHealthMonitor",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::HealthStatus::SeverityLevel::Enum",

		CanonicalName: "HealthStatusSeverityLevelEnumType",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCCommand::Enum::Enum",

		CanonicalName: "MessageTypeIPCCommandEnum",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCCommand::Struct",

		CanonicalName: "MessageTypeIPCCommandRow",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCMessage::Struct",

		CanonicalName: "MessageTypeIPCMessage",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::IPCResponse::Struct",

		CanonicalName: "MessageTypeIPCResponse",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::MessageType::MessagePriority::Enum",

		CanonicalName: "MessageTypeMessagePriorityEnumType",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::PerformanceMetrics::PerformanceMetrics::Struct",

		CanonicalName: "PerformanceMetricsPerformanceMetrics",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::Struct",

		CanonicalName: "PerformanceMetricsThroughputMetrics",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceEndpoint::Struct",

		CanonicalName: "ServiceInfoServiceEndpoint",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceInfo::Struct",

		CanonicalName: "ServiceInfoServiceInfo",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServicePerformance::Struct",

		CanonicalName: "ServiceInfoServicePerformance",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceRegistry::Struct",

		CanonicalName: "ServiceInfoServiceRegistryRow",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Common::ServiceInfo::ServiceState::Enum",

		CanonicalName: "ServiceInfoServiceStateEnum",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ConfigurationBridge::ConfigurationStatus::Struct",

		CanonicalName: "ConfigurationBridgeConfigurationStatus",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ConfigurationBridge::Struct",

		CanonicalName: "IPCConfigurationBridge",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::DevLog::Dedup::DedupState::Record::Struct",

		CanonicalName: "DedupStateRecordRow",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::PendingUpdate",

		CanonicalName: "PendingUpdate",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::ActiveItem",

		CanonicalName: "ActiveItem",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Actor::NotificationProgressActor",

		CanonicalName: "NotificationProgressActor",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Command::Command",

		CanonicalName: "Command",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Config::Config",

		CanonicalName: "Configuration",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Event::EmitKind",

		CanonicalName: "EmitKind",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Event::Event",

		CanonicalName: "Event",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Handle::Emitter",

		CanonicalName: "Emitter",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::BeginOutcome",

		CanonicalName: "BeginOutcome",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::UpdateOutcome",

		CanonicalName: "UpdateOutcome",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::EndOutcome",

		CanonicalName: "EndOutcome",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Outcome::ShutdownOutcome",

		CanonicalName: "ShutdownOutcome",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::ActiveSummary",

		CanonicalName: "ActiveSummary",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::Metrics",

		CanonicalName: "Metrics",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::HistoryKind",

		CanonicalName: "HistoryKind",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::HistoryEntry",

		CanonicalName: "HistoryEntry",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::NotificationProgress::Status::Status",

		CanonicalName: "Status",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::Codecs::Codecs",

		CanonicalName: "Codecs",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorArg::DescriptorArgSource",

		CanonicalName: "DescriptorArgumentSource",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorArg::DescriptorArg",

		CanonicalName: "DescriptorArgument",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorCodec::Validation",

		CanonicalName: "Validation",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::DescriptorCodec::DescriptorCodec",

		CanonicalName: "DescriptorCodec",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::MethodCodec::MethodCodec",

		CanonicalName: "MethodCodec",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::MethodCodec::CallCodec",

		CanonicalName: "CallCodec",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::ParamCodec::ParamCodec",

		CanonicalName: "ParamCodec",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorCodecs::Summary::Summary",

		CanonicalName: "Summary",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Providers::Active::DropFlag",

		CanonicalName: "DropFlag",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Runtime::TempDir",

		CanonicalName: "TempDirectory",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::State::UIState::Pending",

		CanonicalName: "Pending",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgKind::Enum",

		CanonicalName: "ArgumentKind",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgSource::Enum",

		CanonicalName: "ArgumentSource",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ArgSpec::Struct",

		CanonicalName: "ArgumentSpec",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::CancelPolicy::Enum",

		CanonicalName: "ReactorDescriptorCancelPolicy",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::Lane::Enum",

		CanonicalName: "ReactorDescriptorLaneEnum",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorDescriptor::ResultKind::Enum",

		CanonicalName: "ReactorDescriptorResultKind",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Attributes::State",

		CanonicalName: "State",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Attributes::AttributesReport",

		CanonicalName: "AttributesReport",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Discard::DiscardReport",

		CanonicalName: "DiscardReport",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Failure::Failure",

		CanonicalName: "Failure",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::FailureRing::FailureRing",

		CanonicalName: "FailureRing",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Token",

		CanonicalName: "Token",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Receipt",

		CanonicalName: "Receipt",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Invocation::Pending",

		CanonicalName: "Pending",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::Report::Report",

		CanonicalName: "Report",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorObservation::SpanAttributes::SpanAttributes",

		CanonicalName: "SpanAttributes",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Case::Case",

		CanonicalName: "Case",

		OldPath: P493,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Catalog::Catalog",

		CanonicalName: "Catalog",

		OldPath: P494,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Entry::Entry",

		CanonicalName: "Entry",

		OldPath: P495,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Source::Source",

		CanonicalName: "Source",

		OldPath: P496,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Summary::SourceCount",

		CanonicalName: "SourceCount",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorParity::Summary::Summary",

		CanonicalName: "Summary",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Canonical::Compiled",

		CanonicalName: "Compiled",

		OldPath: P498,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Canonical::Canonical",

		CanonicalName: "Canonical",

		OldPath: P498,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Sources",

		CanonicalName: "Sources",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Record",

		CanonicalName: "Record",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorSchema::Provenance::Provenance",

		CanonicalName: "Provenance",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Emit",

		CanonicalName: "Emit",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Envelope",

		CanonicalName: "Envelope",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Coalesce::Pending",

		CanonicalName: "Pending",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Gap",

		CanonicalName: "Gap",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::State",

		CanonicalName: "State",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::EmitMeasured::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::SkyEmit::Test::Test::CountedPayload",

		CanonicalName: "CountedPayload",

		OldPath: P502,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthIssue::Struct",

		CanonicalName: "HealthHealthIssueRow",

		OldPath: P503,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthIssueType::Enum",

		CanonicalName: "HealthHealthIssueType",

		OldPath: P504,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::HealthMonitor::Struct",

		CanonicalName: "HealthHealthMonitorRow",

		OldPath: P505,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceInfo::Struct",

		CanonicalName: "HealthServiceInfoRow",

		OldPath: P506,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceMetrics::Struct",

		CanonicalName: "HealthServiceMetrics",

		OldPath: P507,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceRegistry::Struct",

		CanonicalName: "HealthServiceRegistryRow",

		OldPath: P508,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::ServiceStatus::Enum",

		CanonicalName: "HealthServiceStatus",

		OldPath: P509,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Health::SeverityLevel::Enum",

		CanonicalName: "HealthSeverityLevelEnum",

		OldPath: P510,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::ComprehensiveStatusReport::Struct",

		CanonicalName: "ReportComprehensiveStatusReport",

		OldPath: P511,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::ConnectionStatus::Struct",

		CanonicalName: "ReportConnectionStatusRow",

		OldPath: P512,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::IPCStatusReport::Struct",

		CanonicalName: "ReportIPCStatusReport",

		OldPath: P513,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::MessageStats::Struct",

		CanonicalName: "ReportMessageStats",

		OldPath: P514,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Report::PerformanceMetrics::Struct",

		CanonicalName: "ReportPerformanceMetricsRow",

		OldPath: P515,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::StatusReporter::Reporter::Struct",

		CanonicalName: "StatusReporterReporter",

		OldPath: P516,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Compression::MessageCompressor::Struct",

		CanonicalName: "CompressionMessageCompressor",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionHandle::Struct",

		CanonicalName: "ConnectionConnectionHandle",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionHealthChecker::Struct",

		CanonicalName: "ConnectionConnectionHealthChecker",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionPool::Struct",

		CanonicalName: "ConnectionConnectionPool",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Connection::ConnectionStats::Struct",

		CanonicalName: "ConnectionConnectionStats",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::EncryptedMessage::Struct",

		CanonicalName: "SecurityEncryptedMessage",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::Permission::Struct",

		CanonicalName: "SecurityPermission",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::PermissionManager::Struct",

		CanonicalName: "SecurityPermissionManager",

		OldPath: P524,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::Role::Struct",

		CanonicalName: "SecurityRoleRow",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecureMessageChannel::Struct",

		CanonicalName: "SecuritySecureMessageChannel",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityContext::Struct",

		CanonicalName: "SecuritySecurityContext",

		OldPath: P527,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityEvent::Struct",

		CanonicalName: "SecuritySecurityEvent",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Security::SecurityEventType::Enum",

		CanonicalName: "SecuritySecurityEventType",

		OldPath: P529,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ConnectionStatus::Struct",

		CanonicalName: "ServerConnectionStatusRow",

		OldPath: P530,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ListenerCallback::Type",

		CanonicalName: "ServerListenerCallbackType",

		OldPath: P531,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::ListenerCallback::Type#2",

		CanonicalName: "ServerListenerCallbackType",

		OldPath: P531,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct",

		CanonicalName: "ServerTauriIPCMessage",

		OldPath: P532,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::GapKind",

		CanonicalName: "GapKind",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Gap",

		CanonicalName: "Gap",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::State",

		CanonicalName: "State",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout::Diagnostics::Recorder",

		CanonicalName: "Recorder",

		OldPath: P533,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage::Test::SharedPayload::Listeners",

		CanonicalName: "Listeners",

		OldPath: P534,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::IncomingMessage::Test::DefaultPath::Listeners",

		CanonicalName: "Listeners",

		OldPath: P534,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::MessageQueue",

		CanonicalName: "MessageQueue",

		OldPath: P535,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::TauriIPCServer::Server::TauriIPCServer::Struct",

		CanonicalName: "ServerTauriIPCServer",

		OldPath: P535,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::ChangeType::Enum",

		CanonicalName: "DocumentChangeType",

		OldPath: P536,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::DocumentChange::Struct",

		CanonicalName: "DocumentDocumentChange",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::DocumentSynchronization::Struct",

		CanonicalName: "DocumentDocumentSynchronization",

		OldPath: P538,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SynchronizedDocument::Struct",

		CanonicalName: "DocumentSynchronizedDocument",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SyncState::Enum",

		CanonicalName: "DocumentSyncState",

		OldPath: P540,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::Document::SyncStatus::Struct",

		CanonicalName: "DocumentSyncStatus",

		OldPath: P541,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::GridLayout::Struct",

		CanonicalName: "UIGridLayout",

		OldPath: P542,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::LayoutState::Struct",

		CanonicalName: "UILayoutState",

		OldPath: P543,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::RealTimeUpdate::Struct",

		CanonicalName: "UIRealTimeUpdate",

		OldPath: P544,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::RealTimeUpdateManager::Struct",

		CanonicalName: "UIRealTimeUpdateManager",

		OldPath: P545,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::UIStateSynchronization::Struct",

		CanonicalName: "UIUIStateSynchronization",

		OldPath: P546,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::ViewState::Struct",

		CanonicalName: "UIViewState",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Command::Command",

		CanonicalName: "Command",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::DocumentSyncReactor::DocumentSyncReactor",

		CanonicalName: "DocumentSyncReactor",

		OldPath: P549,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P550,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Command::Command",

		CanonicalName: "Command",

		OldPath: P551,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P552,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::PerformanceStatsReactor::PerformanceStatsReactor",

		CanonicalName: "PerformanceStatsReactor",

		OldPath: P553,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Command::Command",

		CanonicalName: "Command",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P555,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::RealtimeUpdatesReactor::RealtimeUpdatesReactor",

		CanonicalName: "RealtimeUpdatesReactor",

		OldPath: P556,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Command::Command",

		CanonicalName: "Command",

		OldPath: P557,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P558,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::UIState::UIStateReactor::UIStateReactor",

		CanonicalName: "UIStateReactor",

		OldPath: P559,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Struct",

		CanonicalName: "UIWindAdvancedSync",

		OldPath: P560,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::NLSConfiguration::Struct",

		CanonicalName: "MountainSandboxConfigurationNLSConfiguration",

		OldPath: P561,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::ProductConfiguration::Struct",

		CanonicalName: "MountainSandboxConfigurationProductConfiguration",

		OldPath: P562,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::Versions::Struct",

		CanonicalName: "MountainSandboxConfigurationVersions",

		OldPath: P563,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::MountainSandboxConfiguration::Struct",

		CanonicalName: "WindServiceAdaptersMountainSandboxConfiguration",

		OldPath: P564,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FilesToWait::Struct",

		CanonicalName: "TypesFilesToWait",

		OldPath: P565,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FileToDiff::Struct",

		CanonicalName: "TypesFileToDiff",

		OldPath: P566,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::FileToOpenOrCreate::Struct",

		CanonicalName: "TypesFileToOpenOrCreate",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::Logger::Struct",

		CanonicalName: "TypesLogger",

		OldPath: P568,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::OSInfo::Struct",

		CanonicalName: "TypesOSInfo",

		OldPath: P569,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::Types::Profiles::Struct",

		CanonicalName: "TypesProfiles",

		OldPath: P570,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindConfigurationService::Struct",

		CanonicalName: "WindServiceAdaptersWindConfigurationService",

		OldPath: P571,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindDesktopConfiguration::Struct",

		CanonicalName: "WindServiceAdaptersWindDesktopConfiguration",

		OldPath: P572,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindEnvironmentService::Struct",

		CanonicalName: "WindServiceAdaptersWindEnvironmentService",

		OldPath: P573,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindFileService::Struct",

		CanonicalName: "WindServiceAdaptersWindFileService",

		OldPath: P574,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindServiceAdapter::Struct",

		CanonicalName: "WindServiceAdaptersWindServiceAdapter",

		OldPath: P575,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceAdapters::WindStorageService::Struct",

		CanonicalName: "WindServiceAdaptersWindStorageService",

		OldPath: P576,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Kind",

		CanonicalName: "Kind",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Gap",

		CanonicalName: "Gap",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::State",

		CanonicalName: "State",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Accounting::Recorder",

		CanonicalName: "Recorder",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFamilyTier",

		CanonicalName: "DomainFamilyTier",

		OldPath: P578,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPathTier",

		CanonicalName: "DomainFastPathTier",

		OldPath: P578,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Tab::TabSnapshot::Struct",

		CanonicalName: "TabTabSnapshot",

		OldPath: P579,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::DispatchMatch::Tier::Routing::RouteTier::Enum",

		CanonicalName: "RoutingRouteTier",

		OldPath: P580,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Editor::Secrets::Operations::SecretsWorkbench::Test::FakeProvider",

		CanonicalName: "FakeProvider",

		OldPath: P581,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Fn::InstallPlan",

		CanonicalName: "InstallPlan",

		OldPath: P582,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Signature_Plan::Plan",

		CanonicalName: "Plan",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Contract::Guard::Struct",

		CanonicalName: "ContractGuardRow",

		OldPath: P584,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::ExtensionState::Struct",

		CanonicalName: "ContractExtensionState",

		OldPath: P585,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Contract::Waiter::Struct",

		CanonicalName: "ContractWaiterRow",

		OldPath: P586,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command::Grant",

		CanonicalName: "Grant",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command::Command",

		CanonicalName: "Command",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::LockReactor::Waiter",

		CanonicalName: "Waiter",

		OldPath: P588,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::LockReactor::LockReactor",

		CanonicalName: "LockReactor",

		OldPath: P588,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Router::RouterCommand",

		CanonicalName: "RouterCommand",

		OldPath: P589,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Router::RouterReactor",

		CanonicalName: "RouterReactor",

		OldPath: P589,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered::Struct",

		CanonicalName: "LifecycleRegistered",

		OldPath: P590,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Config::Config",

		CanonicalName: "Configuration",

		OldPath: P591,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::CompletionEvent",

		CanonicalName: "CompletionEvent",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::LedgerEntry",

		CanonicalName: "LedgerEntry",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::LastSettlement",

		CanonicalName: "LastSettlement",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::FlightView",

		CanonicalName: "FlightView",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Event::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P592,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Key::Kind",

		CanonicalName: "Kind",

		OldPath: P593,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Key::FlightKey",

		CanonicalName: "FlightKey",

		OldPath: P593,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Metrics::Metrics",

		CanonicalName: "Metrics",

		OldPath: P594,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Stage",

		CanonicalName: "Stage",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Failure",

		CanonicalName: "Failure",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::InstallGap",

		CanonicalName: "InstallGap",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::OutcomeLabel",

		CanonicalName: "OutcomeLabel",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Semantic",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome::Outcome",

		CanonicalName: "Outcome",

		OldPath: P595,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Policy::Policy",

		CanonicalName: "Policy",

		OldPath: P596,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::CancelOutcome",

		CanonicalName: "CancelOutcome",

		OldPath: P597,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::CancelReport",

		CanonicalName: "CancelReport",

		OldPath: P597,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Runtime::Runtime",

		CanonicalName: "Runtime",

		OldPath: P597,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Shared_State",

		CanonicalName: "Shared_State",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Flight",

		CanonicalName: "Flight",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Decision",

		CanonicalName: "Decision",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::Coordinator",

		CanonicalName: "Coordinator",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::State::InstallProactor",

		CanonicalName: "InstallProactor",

		OldPath: P598,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Test::Gate",

		CanonicalName: "Gate",

		OldPath: P599,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Ticket::Ticket",

		CanonicalName: "Ticket",

		OldPath: P600,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Box_Future",

		CanonicalName: "Box_Future",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Prepare_Handler",

		CanonicalName: "Prepare_Handler",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Commit_Handler",

		CanonicalName: "Commit_Handler",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Work",

		CanonicalName: "Work",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work::Reply",

		CanonicalName: "Reply",

		OldPath: P601,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Contract::FdTable::Struct",

		CanonicalName: "ContractFdTable",

		OldPath: P602,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeDialog::DialogFilter::DialogFilter",

		CanonicalName: "DialogFilter",

		OldPath: P603,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardPNG::Chunk_View::Struct",

		CanonicalName: "ClipboardPNGChunk_View",

		OldPath: P604,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::LastInputInfo",

		CanonicalName: "LastInputInfo",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::ScreenSaverInfo",

		CanonicalName: "ScreenSaverInfo",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::OpenDisplayFn",

		CanonicalName: "OpenDisplayFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::DefaultRootWindowFn",

		CanonicalName: "DefaultRootWindowFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::AllocInfoFn",

		CanonicalName: "AllocInfoFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::QueryInfoFn",

		CanonicalName: "QueryInfoFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::CloseDisplayFn",

		CanonicalName: "CloseDisplayFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetSystemIdleTime::X11::FreeFn",

		CanonicalName: "FreeFunction",

		OldPath: P605,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_FullWord",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Thermal_State::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		OldPath: P606,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Settings",

		CanonicalName: "Settings",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Credentials",

		CanonicalName: "Credentials",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Windows_Proxy_Settings::Pac_URL_Kind",

		CanonicalName: "Pac_URL_Kind",

		OldPath: P607,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::On_Battery::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		OldPath: P608,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker::Blocker",

		CanonicalName: "Blocker",

		OldPath: P609,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Router::Point",

		CanonicalName: "Point",

		OldPath: P610,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerCandidate::Struct",

		CanonicalName: "ContractOpenerCandidate",

		OldPath: P611,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Contract::OpenerEvaluation::Struct",

		CanonicalName: "ContractOpenerEvaluation",

		OldPath: P612,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Process::MCP::Registry::Struct",

		CanonicalName: "MCPRegistryRow",

		OldPath: P613,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Contract::Pending::Type",

		CanonicalName: "ContractPendingType",

		OldPath: P614,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Actor::Entry",

		CanonicalName: "Entry",

		OldPath: P615,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Actor::GitProcessActor",

		CanonicalName: "GitProcessActor",

		OldPath: P615,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Command::Command",

		CanonicalName: "Command",

		OldPath: P616,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Event::Event",

		CanonicalName: "Event",

		OldPath: P617,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P618,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Handle::Worker",

		CanonicalName: "Worker",

		OldPath: P618,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Limits::Limits",

		CanonicalName: "Limits",

		OldPath: P619,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::BeginOutcome",

		CanonicalName: "BeginOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::StartedOutcome",

		CanonicalName: "StartedOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::WorkerOutcome",

		CanonicalName: "WorkerOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::TerminalOutcome",

		CanonicalName: "TerminalOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CompleteOutcome",

		CanonicalName: "CompleteOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CancelOutcome",

		CanonicalName: "CancelOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::CancelTokenOutcome",

		CanonicalName: "CancelTokenOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome::ShutdownOutcome",

		CanonicalName: "ShutdownOutcome",

		OldPath: P620,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P621,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::EntryState",

		CanonicalName: "EntryState",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::EntryStatus",

		CanonicalName: "EntryStatus",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::Metrics",

		CanonicalName: "Metrics",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::LedgerKind",

		CanonicalName: "LedgerKind",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::LedgerEntry",

		CanonicalName: "LedgerEntry",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status::Status",

		CanonicalName: "Status",

		OldPath: P622,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::UserData::Update::Shared::Air::Check_Answer",

		CanonicalName: "Check_Answer",

		OldPath: P623,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Registry::Struct",

		CanonicalName: "UserDataProfilesRegistryRow",

		OldPath: P624,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Contract::Encode::Enum",

		CanonicalName: "ContractEncode",

		OldPath: P625,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Kind::Enum",

		CanonicalName: "PolicyKindEnum",

		OldPath: P626,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Library::Tables::TauriSecurity::Verify::Drift",

		CanonicalName: "Drift",

		OldPath: P627,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ProcessManagement::CocoonManagement::Launch::ForwardCocoonLogs::Struct",

		CanonicalName: "LaunchForwardCocoonLogs",

		OldPath: P628,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ProcessManagement::NodeResolver::Contract::NodeSource::Enum",

		CanonicalName: "ContractNodeSource",

		OldPath: P629,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ProcessManagement::NodeResolver::Contract::ResolvedNode::Struct",

		CanonicalName: "ContractResolvedNode",

		OldPath: P630,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ProcessManagement::ServerManagement::Lifecycle::ServerState::Struct",

		CanonicalName: "LifecycleServerState",

		OldPath: P631,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Route::Dimension::ExtensionHost::Enum::Enum",

		CanonicalName: "DimensionExtensionHost",

		OldPath: P632,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Route::Dimension::Shell::Enum::Enum",

		CanonicalName: "DimensionShell",

		OldPath: P633,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Route::Dimension::Transport::Enum::Enum",

		CanonicalName: "DimensionTransportEnum",

		OldPath: P634,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Route::Dimension::Workbench::Enum::Enum",

		CanonicalName: "DimensionWorkbench",

		OldPath: P635,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Route::Record::Struct",

		CanonicalName: "RouteRecordRow",

		OldPath: P636,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::Struct",

		CanonicalName: "ProtocolChannelSession",

		OldPath: P638,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::RequestGuard",

		CanonicalName: "RequestGuard",

		OldPath: P638,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::ChannelSession::NotificationGuard",

		CanonicalName: "NotificationGuard",

		OldPath: P638,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::GenericNotification::Dispatcher::SkyEmitHandler::Type",

		CanonicalName: "DispatcherSkyEmitHandler",

		OldPath: P639,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::GenericRequest::Dispatcher::Route::Enum",

		CanonicalName: "DispatcherRoute",

		OldPath: P640,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::SpawnChannelReadPump::Boundary::Counters",

		CanonicalName: "Counters",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Protocol::SpawnChannelReadPump::Boundary::BoundarySnapshot",

		CanonicalName: "BoundarySnapshot",

		OldPath: P641,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Cocoon::CocoonService::Struct",

		CanonicalName: "CocoonCocoonService",

		OldPath: P642,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Classify::Kind",

		CanonicalName: "Kind",

		OldPath: P643,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Classify::Classification",

		CanonicalName: "Classification",

		OldPath: P643,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Observe::Outcome",

		CanonicalName: "Outcome",

		OldPath: P644,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Observe::Registry",

		CanonicalName: "Registry",

		OldPath: P644,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshot",

		CanonicalName: "DiagnosticsSnapshot",

		OldPath: P645,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Commands::Command::Struct",

		CanonicalName: "CommandsCommandRow",

		OldPath: P646,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Commands::CommandValidation::Struct",

		CanonicalName: "CommandsCommandValidation",

		OldPath: P647,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Configuration::ConfigurationScope::Enum",

		CanonicalName: "ConfigurationConfigurationScopeEnumType",

		OldPath: P648,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Configuration::ConfigurationUpdate::Struct",

		CanonicalName: "ConfigurationConfigurationUpdateRowType",

		OldPath: P649,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::ServiceMetrics::Struct",

		CanonicalName: "TelemetryServiceMetricsRow",

		OldPath: P650,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::TelemetryService::Struct",

		CanonicalName: "TelemetryTelemetryService",

		OldPath: P651,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Telemetry::TraceSpan::Struct",

		CanonicalName: "TelemetryTraceSpan",

		OldPath: P652,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Terminals::Struct",

		CanonicalName: "ServiceTerminalsRow",

		OldPath: P653,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Vine::VineConnectionInfo::Struct",

		CanonicalName: "VineVineConnectionInfo",

		OldPath: P654,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Vine::VineServiceStatus::Enum",

		CanonicalName: "VineVineServiceStatus",

		OldPath: P655,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::TextDocumentInfo::Struct",

		CanonicalName: "WorkspaceTextDocumentInfoRowType",

		OldPath: P656,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolderRowType",

		OldPath: P657,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::Service::Workspace::WorkspaceService::Struct",

		CanonicalName: "WorkspaceWorkspaceService",

		OldPath: P658,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::ApplicationRunTime::Struct",

		CanonicalName: "RunTimeApplicationRunTime",

		OldPath: P659,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Execute::ReactorLanes::Handle::Handle",

		CanonicalName: "Handle",

		OldPath: P660,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Execute::ReactorLanes::Lane::Enum",

		CanonicalName: "ReactorLanesLaneEnum",

		OldPath: P661,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Event::Event",

		CanonicalName: "Event",

		OldPath: P662,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Flow::Flow",

		CanonicalName: "Flow",

		OldPath: P663,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Machine::Machine",

		CanonicalName: "Machine",

		OldPath: P664,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Phase::Phase",

		CanonicalName: "Phase",

		OldPath: P665,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Record::Record",

		CanonicalName: "Record",

		OldPath: P666,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Refusal::Refusal",

		CanonicalName: "Refusal",

		OldPath: P667,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Run::Run",

		CanonicalName: "Run",

		OldPath: P668,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::Snapshot::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P669,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RunTime::Lifecycle::State::State",

		CanonicalName: "State",

		OldPath: P670,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Shim::SwallowMap::RedirectTarget::Enum",

		CanonicalName: "SwallowMapRedirectTarget",

		OldPath: P671,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Shim::SwallowMap::SwallowAction::Enum",

		CanonicalName: "SwallowMapSwallowAction",

		OldPath: P672,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::OwnershipRow",

		CanonicalName: "OwnershipRow",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::ClaimRow",

		CanonicalName: "ClaimRow",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Emanation",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::Surfaces::Row",

		CanonicalName: "Row",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::Surfaces::Handler",

		CanonicalName: "Handler",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::Contract::Surface",

		CanonicalName: "Surface",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Surface::Projection::Contract::Registry",

		CanonicalName: "Registry",

		OldPath: P673,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Registry",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::Layer::Enum",

		CanonicalName: "TileSetLayerEnum",

		OldPath: P674,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::Manual::Struct",

		CanonicalName: "TileSetManual",

		OldPath: P675,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::Override::Struct",

		CanonicalName: "TileSetOverride",

		OldPath: P676,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::RPC::Struct",

		CanonicalName: "TileSetRPC",

		OldPath: P677,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::TileSet::Trait::Trait",

		CanonicalName: "MountainTileSet",

		OldPath: P678,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::Commands::CommandInvocation::Struct",

		CanonicalName: "CommandsCommandInvocation",

		OldPath: P679,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::Configuration::Request::ConfigurationRequest::Struct",

		CanonicalName: "RequestConfigurationRequest",

		OldPath: P680,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::FileWatcher::Provider::ProviderWatch::Struct",

		CanonicalName: "ProviderProviderWatch",

		OldPath: P681,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadEditors::SnippetContext::Struct",

		CanonicalName: "MainThreadEditorsSnippetContext",

		OldPath: P682,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::SettingsSearch::Cancellation::SettingsSearchState::Struct",

		CanonicalName: "CancellationSettingsSearchState",

		OldPath: P683,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Hunk",

		CanonicalName: "Hunk",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Candidate",

		CanonicalName: "Candidate",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Hunks",

		CanonicalName: "Hunks",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves::Build",

		CanonicalName: "Build",

		OldPath: P684,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::PowerNotify::SubscribeParameters::Struct",

		CanonicalName: "PowerNotifySubscribeParameters",

		OldPath: P685,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::PowerSnapshot::Struct",

		CanonicalName: "PowerPowerSnapshot",

		OldPath: P686,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::Probes::IsOnBatteryPower::SystemPowerStatus",

		CanonicalName: "SystemPowerStatus",

		OldPath: P687,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::Support::Power::Probes::SystemIdleSeconds::LastInputInfo",

		CanonicalName: "LastInputInfo",

		OldPath: P688,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Effect::MappedEffectType::MappedEffect::Type",

		CanonicalName: "MappedEffectTypeMappedEffect",

		OldPath: P689,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Evaluation::Enum",

		CanonicalName: "TrackEvaluation",

		OldPath: P690,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Track::Predicate::Enum",

		CanonicalName: "TrackPredicateEnum",

		OldPath: P691,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Contract::gRPCEmitter::Type",

		CanonicalName: "ContractgRPCEmitter",

		OldPath: P692,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Contract::RendererTransport::Trait",

		CanonicalName: "ContractRendererTransport",

		OldPath: P693,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Operations::EmitOn::IntoPayload",

		CanonicalName: "IntoPayload",

		OldPath: P694,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Transport::gRPCRendererTransport::Struct",

		CanonicalName: "TransportgRPCRendererTransport",

		OldPath: P695,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Transport::RendererAdapter::Transport::TauriRendererTransport::Struct",

		CanonicalName: "TransportTauriRendererTransport",

		OldPath: P696,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Response",

		CanonicalName: "Response",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Error",

		CanonicalName: "Error",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::ImplService::Future",

		CanonicalName: "Future",

		OldPath: P697,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWeb::Struct",

		CanonicalName: "ServicegRPCWeb",

		OldPath: P698,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWebBody::Struct",

		CanonicalName: "ServicegRPCWebBody",

		OldPath: P699,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::gRPCWeb::Service::gRPCWebLayer::Struct",

		CanonicalName: "ServicegRPCWebLayer",

		OldPath: P700,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::Struct",

		CanonicalName: "MountainVinegRPCServiceCocoonSession",

		OldPath: P701,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::RequestGuard",

		CanonicalName: "RequestGuard",

		OldPath: P701,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::CocoonSession::NotificationGuard",

		CanonicalName: "NotificationGuard",

		OldPath: P701,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Struct",

		CanonicalName: "MountainVinegRPCServiceMountainVinegRPCService",

		OldPath: P702,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump::Boundary::Counters",

		CanonicalName: "Counters",

		OldPath: P703,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump::Boundary::BoundarySnapshot",

		CanonicalName: "BoundarySnapshot",

		OldPath: P703,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::MountainVinegRPCService::VineIPCProvider::Struct",

		CanonicalName: "MountainVinegRPCServiceVineIPCProvider",

		OldPath: P704,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Contract::ConnectionStream::Struct",

		CanonicalName: "ContractConnectionStream",

		OldPath: P705,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Contract::RendererConnection::Struct",

		CanonicalName: "ContractRendererConnection",

		OldPath: P706,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Service::RendererService::Struct",

		CanonicalName: "ServiceRendererService",

		OldPath: P707,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Admission::Outcome",

		CanonicalName: "Outcome",

		OldPath: P708,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Admission::Struct",

		CanonicalName: "SessionAdmissionRow",

		OldPath: P708,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::Struct",

		CanonicalName: "SessionController",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::RequestGuard",

		CanonicalName: "RequestGuard",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::RendererService::Session::Controller::NotificationGuard",

		CanonicalName: "NotificationGuard",

		OldPath: P709,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Vine::Server::VineHostImpl::TauriRendererEmitter::Struct",

		CanonicalName: "VineHostImplTauriRendererEmitter",

		OldPath: P710,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperand::Enum",

		CanonicalName: "ContractCompareOperand",

		OldPath: P711,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::CompareOperator::Enum",

		CanonicalName: "ContractCompareOperator",

		OldPath: P712,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::Token::Enum",

		CanonicalName: "ContractTokenEnum",

		OldPath: P713,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::WhenExpression::Enum",

		CanonicalName: "ContractWhenExpression",

		OldPath: P714,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Parser::Struct",

		CanonicalName: "ParseParser",

		OldPath: P715,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCode::workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Resolve::Selection",

		CanonicalName: "Selection",

		OldPath: P716,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::authentication::getAccounts::Struct",

		CanonicalName: "authenticationgetAccounts",

		OldPath: P717,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::authentication::getSession::Struct",

		CanonicalName: "authenticationgetSession",

		OldPath: P718,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::commands::executeCommand::Struct",

		CanonicalName: "commandsexecuteCommandRow",

		OldPath: P719,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::commands::getCommands::Struct",

		CanonicalName: "commandsgetCommands",

		OldPath: P720,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::debug::breakpoints::Struct",

		CanonicalName: "debugbreakpoints",

		OldPath: P721,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appHost::Struct",

		CanonicalName: "envappHost",

		OldPath: P722,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appName::Struct",

		CanonicalName: "envappName",

		OldPath: P723,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::appRoot::Struct",

		CanonicalName: "envappRoot",

		OldPath: P724,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::asExternalUri::Struct",

		CanonicalName: "asExternalURI",

		OldPath: P725,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::isAppPortable::Struct",

		CanonicalName: "envisAppPortable",

		OldPath: P726,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::isNewAppInstall::Struct",

		CanonicalName: "envisNewAppInstall",

		OldPath: P727,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::language::Struct",

		CanonicalName: "envlanguage",

		OldPath: P728,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::logLevel::Struct",

		CanonicalName: "envlogLevel",

		OldPath: P729,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::machineId::Struct",

		CanonicalName: "machineID",

		OldPath: P730,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::remoteName::Struct",

		CanonicalName: "envremoteName",

		OldPath: P731,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::sessionId::Struct",

		CanonicalName: "sessionID",

		OldPath: P732,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::shell::Struct",

		CanonicalName: "envshell",

		OldPath: P733,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::uiKind::Struct",

		CanonicalName: "envuiKind",

		OldPath: P734,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::env::uriScheme::Struct",

		CanonicalName: "envuriScheme",

		OldPath: P735,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::extensions::all::Struct",

		CanonicalName: "extensionsall",

		OldPath: P736,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::languages::setLanguageConfiguration::Struct",

		CanonicalName: "languagessetLanguageConfiguration",

		OldPath: P737,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::languages::setTextDocumentLanguage::Struct",

		CanonicalName: "languagessetTextDocumentLanguage",

		OldPath: P738,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::scm::createSourceControl::Struct",

		CanonicalName: "scmcreateSourceControl",

		OldPath: P739,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::tasks::taskExecutions::Struct",

		CanonicalName: "taskstaskExecutions",

		OldPath: P740,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createOutputChannel::Struct",

		CanonicalName: "windowcreateOutputChannel",

		OldPath: P741,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createTreeView::Struct",

		CanonicalName: "windowcreateTreeView",

		OldPath: P742,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::createWebviewPanel::Struct",

		CanonicalName: "windowcreateWebviewPanel",

		OldPath: P743,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showErrorMessage::Struct",

		CanonicalName: "windowshowErrorMessage",

		OldPath: P744,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showInformationMessage::Struct",

		CanonicalName: "windowshowInformationMessage",

		OldPath: P745,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showInputBox::Struct",

		CanonicalName: "windowshowInputBox",

		OldPath: P746,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showNotebookDocument::Struct",

		CanonicalName: "windowshowNotebookDocument",

		OldPath: P747,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showOpenDialog::Struct",

		CanonicalName: "windowshowOpenDialog",

		OldPath: P748,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showQuickPick::Struct",

		CanonicalName: "windowshowQuickPick",

		OldPath: P749,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showSaveDialog::Struct",

		CanonicalName: "windowshowSaveDialog",

		OldPath: P750,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showTextDocument::Struct",

		CanonicalName: "windowshowTextDocument",

		OldPath: P751,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showWarningMessage::Struct",

		CanonicalName: "windowshowWarningMessage",

		OldPath: P752,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::showWorkspaceFolderPick::Struct",

		CanonicalName: "windowshowWorkspaceFolderPick",

		OldPath: P753,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::window::withProgress::Struct",

		CanonicalName: "windowwithProgress",

		OldPath: P754,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::applyEdit::Struct",

		CanonicalName: "workspaceapplyEdit",

		OldPath: P755,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::findFiles::Struct",

		CanonicalName: "workspacefindFiles",

		OldPath: P756,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::getConfiguration::Struct",

		CanonicalName: "workspacegetConfiguration",

		OldPath: P757,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::isTrusted::Struct",

		CanonicalName: "workspaceisTrusted",

		OldPath: P758,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::name::Struct",

		CanonicalName: "workspacename",

		OldPath: P759,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::openTextDocument::Struct",

		CanonicalName: "workspaceopenTextDocument",

		OldPath: P760,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::rootPath::Struct",

		CanonicalName: "workspacerootPath",

		OldPath: P761,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::save::Struct",

		CanonicalName: "workspacesave",

		OldPath: P762,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::saveAll::Struct",

		CanonicalName: "workspacesaveAll",

		OldPath: P763,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::updateWorkspaceFolders::Struct",

		CanonicalName: "workspaceupdateWorkspaceFolders",

		OldPath: P764,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::workspaceFile::Struct",

		CanonicalName: "workspaceworkspaceFile",

		OldPath: P765,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::VSCodeAPI::workspace::workspaceFolders::Struct",

		CanonicalName: "workspaceworkspaceFolders",

		OldPath: P766,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P767,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P768,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Lowering::Contract::Context::Struct",

		CanonicalName: "ContractContextRow",

		OldPath: P769,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::Arithmetic::Enum",

		CanonicalName: "ExpressionArithmetic",

		OldPath: P770,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::Comparison::Enum",

		CanonicalName: "ExpressionComparison",

		OldPath: P771,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::Expression::Enum",

		CanonicalName: "ExpressionExpression",

		OldPath: P772,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::Intrinsic::Enum",

		CanonicalName: "ExpressionIntrinsic",

		OldPath: P773,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::Logic::Enum",

		CanonicalName: "ExpressionLogic",

		OldPath: P774,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Expression::RecordField::Struct",

		CanonicalName: "ExpressionRecordField",

		OldPath: P775,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Operation::Instruction::Enum",

		CanonicalName: "OperationInstruction",

		OldPath: P776,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Operation::Kind::Enum",

		CanonicalName: "OperationKindEnum",

		OldPath: P777,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Operation::Operation::Struct",

		CanonicalName: "OperationOperationRow",

		OldPath: P778,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Field::Struct",

		CanonicalName: "ShapeField",

		OldPath: P779,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Module::Struct",

		CanonicalName: "ShapeModule",

		OldPath: P780,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Parameter::Struct",

		CanonicalName: "ShapeParameter",

		OldPath: P781,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Projection::Struct",

		CanonicalName: "ShapeProjection",

		OldPath: P782,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Service::Struct",

		CanonicalName: "ShapeService",

		OldPath: P783,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Type::Struct",

		CanonicalName: "ModelShapeRow",

		OldPath: P784,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Model::Shape::Variant::Struct",

		CanonicalName: "ShapeVariant",

		OldPath: P785,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Delegation::Delegate::Struct",

		CanonicalName: "DelegationDelegate",

		OldPath: P786,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Delegation::Realization::Struct",

		CanonicalName: "DelegationRealization",

		OldPath: P787,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Delegation::Stat::Found::Struct::Struct",

		CanonicalName: "StatFound",

		OldPath: P788,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Contract::Struct::Struct",

		CanonicalName: "FeatureContract",

		OldPath: P789,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Read::Collector::Struct::Struct",

		CanonicalName: "ReadCollector",

		OldPath: P790,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Feature::Read::Located::Struct::Struct",

		CanonicalName: "ReadLocated",

		OldPath: P791,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::FileType::Struct::Struct",

		CanonicalName: "SourceFileType",

		OldPath: P792,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Literal::Collector::Struct::Struct",

		CanonicalName: "LiteralCollectorRow",

		OldPath: P793,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Literal::Struct::Struct",

		CanonicalName: "SourceLiteral",

		OldPath: P794,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Policy::Collector::Struct::Struct",

		CanonicalName: "PolicyCollectorRow",

		OldPath: P795,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Policy::Struct::Struct",

		CanonicalName: "SourcePolicy",

		OldPath: P796,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Source::Priority::Struct::Struct",

		CanonicalName: "SourcePriorityRow",

		OldPath: P797,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Wire::Capability::Struct::Struct",

		CanonicalName: "WireCapability",

		OldPath: P798,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Wire::Codec::Found::Struct::Struct",

		CanonicalName: "CodecFoundRow",

		OldPath: P799,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Wire::Dispatch::Collector::Struct::Struct",

		CanonicalName: "DispatchCollectorRow",

		OldPath: P800,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Wire::Encoding::Found::Struct::Struct",

		CanonicalName: "EncodingFoundRow",

		OldPath: P801,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Protocol::Wire::Event::Collector::Struct::Struct",

		CanonicalName: "EventCollectorRow",

		OldPath: P802,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Declaration::Claims::Table::Type",

		CanonicalName: "ClaimsTable",

		OldPath: P803,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Domain::Struct",

		CanonicalName: "ModelDomain",

		OldPath: P804,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Domain_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Finding::Struct",

		CanonicalName: "ModelFinding",

		OldPath: P805,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Provider::Struct",

		CanonicalName: "ModelProvider",

		OldPath: P806,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Reachability::Struct::Struct",

		CanonicalName: "ModelReachability",

		OldPath: P807,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Record::Struct",

		CanonicalName: "ModelRecordRow",

		OldPath: P808,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Model::Step::Struct",

		CanonicalName: "ModelStepRow",

		OldPath: P809,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Pipeline::Emit::Struct::Struct",

		CanonicalName: "PipelineEmit",

		OldPath: P810,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Emanation_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Predicate::Enum::Type",

		CanonicalName: "TrackPredicateType",

		OldPath: P811,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Lower::Track::Predicate::Evaluation::Type",

		CanonicalName: "PredicateEvaluation",

		OldPath: P812,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::App::FunctionalSmoke::Repl",

		CanonicalName: "Repl",

		OldPath: P813,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::App::FunctionalSmoke::Cdp",

		CanonicalName: "Cdp",

		OldPath: P813,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Class,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::ChannelServer::Server::Server_Batch_Order_And_Replies::Fake_Transport",

		CanonicalName: "Fake_Transport",

		OldPath: P814,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::FeatureGates::Support::Reactor_Table::Table",

		CanonicalName: "Table",

		OldPath: P815,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::Repl::Support::Connection::Connection",

		CanonicalName: "Connection",

		OldPath: P816,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::Repl::Support::Endpoint::Endpoint",

		CanonicalName: "Endpoint",

		OldPath: P817,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::Route::Branches::Variant_Campaign_Features_And_Runtime_Paths::Case",

		CanonicalName: "Case",

		OldPath: P818,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::RouteSmoke::Support::ChildGuard::Struct::Struct",

		CanonicalName: "SupportChildGuard",

		OldPath: P819,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Test::RPC_Route_Gate::Support::FixtureLookup::Struct::Struct",

		CanonicalName: "SupportFixtureLookup",

		OldPath: P820,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Fallback::FallbackNoticeKind",

		CanonicalName: "FallbackNoticeKind",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "NoticeFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureStatusKind",

		CanonicalName: "FeatureStatusKind",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "StatusFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatusKind",

		CanonicalName: "CapabilityStatusKind",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "CapabilityStatusFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureCountsKind",

		CanonicalName: "FeatureCountsKind",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "CountsFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::FeatureReportKind",

		CanonicalName: "FeatureReportKind",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "ReportFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::ProfileSelectionKind",

		CanonicalName: "ProfileSelectionKind",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "SelectionFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::StatusFields",

		CanonicalName: "StatusFields",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CapabilityStatusFields",

		CanonicalName: "CapabilityStatusFields",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::CountsFields",

		CanonicalName: "CountsFields",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Report::ReportFields",

		CanonicalName: "ReportFields",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::FeatureAvailability::Select::SelectionFields",

		CanonicalName: "SelectionFields",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeKind",

		CanonicalName: "NodeKind",

		OldPath: P821,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeKind",

		CanonicalName: "EdgeKind",

		OldPath: P821,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::WiringNodeKind",

		CanonicalName: "WiringNodeKind",

		OldPath: P821,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::WiringEdgeKind",

		CanonicalName: "WiringEdgeKind",

		OldPath: P821,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::MementoChangeEventKind",

		CanonicalName: "MementoChangeEventKind",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::RpcDiagnosticsSnapshotKind",

		CanonicalName: "RpcDiagnosticsSnapshotKind",

		OldPath: P645,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::DebugAdapterDescriptorFactoryRegistrationKind",

		CanonicalName: "DebugAdapterDescriptorFactoryRegistrationKind",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::DebugConfigurationProviderRegistrationKind",

		CanonicalName: "DebugConfigurationProviderRegistrationKind",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugAdapterDescriptorFactoryRegistration::FactoryRegistrationFields",

		CanonicalName: "FactoryRegistrationFields",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::ProviderRegistrationFields",

		CanonicalName: "ProviderRegistrationFields",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &["Container"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Event::EventFields",

		CanonicalName: "EventFields",

		OldPath: P822,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::ConfigurationState::MementoChange::Target::Enum",

		CanonicalName: "Enum",

		OldPath: P823,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::StampFields",

		CanonicalName: "StampFields",

		OldPath: P824,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::SessionChannel",

		CanonicalName: "SessionChannel",

		OldPath: P825,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::SessionEntryFields",

		CanonicalName: "SessionEntryFields",

		OldPath: P825,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Binary::Host::DeepLink::Parse::Target::Enum",

		CanonicalName: "Enum",

		OldPath: P826,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::Cancellation::State::Target::Enum",

		CanonicalName: "Enum",

		OldPath: P827,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::Domain::Enum",

		CanonicalName: "Enum",

		OldPath: P828,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::File::Enum",

		CanonicalName: "Enum",

		OldPath: P829,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Command::Trait",

		CanonicalName: "Trait",

		OldPath: P830,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Decode::DecodedValue::Enum",

		CanonicalName: "Enum",

		OldPath: P831,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::ExecutionContext::Struct",

		CanonicalName: "Struct",

		OldPath: P832,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Completion::Struct",

		CanonicalName: "Struct",

		OldPath: P833,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Event::Enum",

		CanonicalName: "Enum",

		OldPath: P834,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Proactor::Struct",

		CanonicalName: "Struct",

		OldPath: P835,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Enum",

		CanonicalName: "Enum",

		OldPath: P836,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Trait",

		CanonicalName: "Trait",

		OldPath: P836,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::File",

		CanonicalName: "File",

		OldPath: P836,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::CommandRuntime::Slice::Domain",

		CanonicalName: "Domain",

		OldPath: P836,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::IPC::ReactorConformance::Runtime::TempDirectoryectory",

		CanonicalName: "TempDirectoryectory",

		OldPath: P837,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshotFields",

		CanonicalName: "DiagnosticsSnapshotFields",

		OldPath: P838,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::RPC::ReactorRPC::Snapshot::DiagnosticsSnapshotQuery",

		CanonicalName: "DiagnosticsSnapshotQuery",

		OldPath: P838,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeFields",

		CanonicalName: "NodeFields",

		OldPath: P839,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::NodeRow",

		CanonicalName: "NodeRow",

		OldPath: P839,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeFields",

		CanonicalName: "EdgeFields",

		OldPath: P839,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::Wiring::Descriptor::EdgeRow",

		CanonicalName: "EdgeRow",

		OldPath: P839,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Feature::Contract::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P840,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Feature::Read::Collector::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P841,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Feature::Read::Located::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P842,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::FileType::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P843,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Literal::Collector::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P844,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Literal::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P845,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Policy::Collector::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P846,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Policy::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P847,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Protocol::Priority::Struct::Struct",

		CanonicalName: "Struct",

		OldPath: P848,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Editor::Keybindings::ResolvedKeybindingStamp::ResolvedKeybindingStampKind",

		CanonicalName: "ResolvedKeybindingStampKind",

		OldPath: P824,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "StampFields"],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::DebugSessionEntryKind",

		CanonicalName: "DebugSessionEntryKind",

		OldPath: P825,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Schema",

		Dependencies: &["Container", "SessionEntryFields"],

		Fields: &[],
	},
];
