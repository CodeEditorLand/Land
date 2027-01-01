//! # Carrier::Ontology::Migration::Manifest::Elements: Elements (Air/Cache/Echo/Exchange/Grove/Mist/SideCar/Vine) + TelemetryStack/ConsoleViewer declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Elements (Air/Cache/Echo/Exchange/Grove/Mist/SideCar/Vine) +
//!   TelemetryStack/ConsoleViewer.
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
	"Element/Air/Configuration/Source/ApplicationState/ApplicationState.rs";

const P1: &str = "Element/Air/Configuration/Source/ApplicationState/ConnectionHealthReport.rs";

const P2: &str =
	"Element/Air/Configuration/Source/ApplicationState/ConnectionInfo.rs";

const P3: &str =
	"Element/Air/Configuration/Source/ApplicationState/ConnectionType.rs";

const P4: &str =
	"Element/Air/Configuration/Source/ApplicationState/PerformanceMetrics.rs";

const P5: &str =
	"Element/Air/Configuration/Source/ApplicationState/RequestState.rs";

const P6: &str =
	"Element/Air/Configuration/Source/ApplicationState/RequestStatus.rs";

const P7: &str =
	"Element/Air/Configuration/Source/ApplicationState/ResourceUsage.rs";

const P8: &str =
	"Element/Air/Configuration/Source/ApplicationState/ServiceStatus.rs";

const P9: &str =
	"Element/Air/Configuration/Source/Authentication/AuthSession.rs";

const P10: &str =
	"Element/Air/Configuration/Source/Authentication/AuthenticationService.rs";

const P11: &str =
	"Element/Air/Configuration/Source/Authentication/CredentialsStore.rs";

const P12: &str =
	"Element/Air/Configuration/Source/Authentication/CryptoKeys.rs";

const P13: &str = "Element/Air/Configuration/Source/Binary/Support/Logging/LoggingSettings.rs";

const P14: &str = "Element/Air/Configuration/Source/Boundary/Summary.rs";

const P15: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/Command.rs";

const P16: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/ConfigCommand.rs";

const P17: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/DebugCommand.rs";

const P18: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/DiagnosticLevel.rs";

const P19: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/PermissionLevel.rs";

const P20: &str =
	"Element/Air/Configuration/Source/CLI/CommandTypes/ValidationResult.rs";

const P21: &str = "Element/Air/Configuration/Source/CLI/OutputFormat.rs";

const P22: &str = "Element/Air/Configuration/Source/CLI/OutputFormatter.rs";

const P23: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ConfigResponse.rs";

const P24: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ConnectionInfo.rs";

const P25: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/DaemonState.rs";

const P26: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/HealthCheckResponse.rs";

const P27: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/LogEntry.rs";

const P28: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/MetricsResponse.rs";

const P29: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ServiceHealth.rs";

const P30: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ServiceHealthDetail.rs";

const P31: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ServiceMetrics.rs";

const P32: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/ServiceStatus.rs";

const P33: &str =
	"Element/Air/Configuration/Source/CLI/ResponseTypes/StatusResponse.rs";

const P34: &str = "Element/Air/Configuration/Source/CLI/Root.rs";

const P35: &str = "Element/Air/Configuration/Source/CLI/Run/Outcome.rs";

const P36: &str = "Element/Air/Configuration/Source/CLI/Verb.rs";

const P37: &str =
	"Element/Air/Configuration/Source/CLI/Verb/ConfigOperation.rs";

const P38: &str = "Element/Air/Configuration/Source/CLI/Verb/DebugOperation.rs";

const P39: &str = "Element/Air/Configuration/Source/Client/AirClient.rs";

const P40: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/AirMetrics.rs";

const P41: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/AirStatus.rs";

const P42: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/DownloadStream.rs";

const P43: &str = "Element/Air/Configuration/Source/Client/AirClient/DTO/DownloadStreamChunk.rs";

const P44: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/ExtendedFileInfo.rs";

const P45: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/FileInfo.rs";

const P46: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/FileResult.rs";

const P47: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/IndexInfo.rs";

const P48: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/ResourceUsage.rs";

const P49: &str =
	"Element/Air/Configuration/Source/Client/AirClient/DTO/UpdateInfo.rs";

const P50: &str =
	"Element/Air/Configuration/Source/Client/AirClient/IntoRequestExt.rs";

const P51: &str =
	"Element/Air/Configuration/Source/Client/AirServiceProvider.rs";

const P52: &str =
	"Element/Air/Configuration/Source/Configuration/AirConfiguration.rs";

const P53: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default/AuthConfig.rs";

const P54: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default/gRPCConfig.rs";

const P55: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default2/UpdateConfig.rs";

const P56: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default3/DownloadConfig.rs";

const P57: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default4/IndexingConfig.rs";

const P58: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default5/LoggingConfig.rs";

const P59: &str = "Element/Air/Configuration/Source/Configuration/AirConfiguration/Default6/PerformanceConfig.rs";

const P60: &str =
	"Element/Air/Configuration/Source/Configuration/ConfigurationManager.rs";

const P61: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigChange.rs";

const P62: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigChangeEvent.rs";

const P63: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigChangeRecord.rs";

const P64: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigHotReload.rs";

const P65: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigValidator.rs";

const P66: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ReloadRequest.rs";

const P67: &str = "Element/Air/Configuration/Source/Configuration/HotReload/Config/ReloadStats.rs";

const P68: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/AuthConfigValidator.rs";

const P69: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/DownloadConfigValidator.rs";

const P70: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/IndexingConfigValidator.rs";

const P71: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/LoggingConfigValidator.rs";

const P72: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/PerformanceConfigValidator.rs";

const P73: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/UpdateConfigValidator.rs";

const P74: &str = "Element/Air/Configuration/Source/Configuration/HotReload/gRPC/gRPCConfigValidator.rs";

const P75: &str = "Element/Air/Configuration/Source/Daemon/DaemonManager.rs";

const P76: &str = "Element/Air/Configuration/Source/Daemon/DaemonStatus.rs";

const P77: &str = "Element/Air/Configuration/Source/Daemon/ExitCode.rs";

const P78: &str = "Element/Air/Configuration/Source/Daemon/Platform.rs";

const P79: &str = "Element/Air/Configuration/Source/Daemon/PlatformInfo.rs";

const P80: &str =
	"Element/Air/Configuration/Source/Downloader/DownloadManager.rs";

const P81: &str =
	"Element/Air/Configuration/Source/Downloader/DownloadManager/ChunkInfo.rs";

const P82: &str = "Element/Air/Configuration/Source/Downloader/DownloadManager/ParallelDownloadResult.rs";

const P83: &str = "Element/Air/Configuration/Source/Downloader/RateLimit.rs";

const P84: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadConfig.rs";

const P85: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadPriority.rs";

const P86: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadResult.rs";

const P87: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadState.rs";

const P88: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadStatistics.rs";

const P89: &str =
	"Element/Air/Configuration/Source/Downloader/Type/DownloadStatus.rs";

const P90: &str =
	"Element/Air/Configuration/Source/Downloader/Type/ProgressCallback.rs";

const P91: &str =
	"Element/Air/Configuration/Source/Downloader/Type/QueuedDownload.rs";

const P92: &str =
	"Element/Air/Configuration/Source/HealthCheck/Contract/DegradationLevel.rs";

const P93: &str =
	"Element/Air/Configuration/Source/HealthCheck/Contract/HealthCheckLevel.rs";

const P94: &str =
	"Element/Air/Configuration/Source/HealthCheck/Contract/HealthStatus.rs";

const P95: &str = "Element/Air/Configuration/Source/HealthCheck/Contract/RecoveryActionType.rs";

const P96: &str =
	"Element/Air/Configuration/Source/HealthCheck/Contract/RecoveryTrigger.rs";

const P97: &str = "Element/Air/Configuration/Source/HealthCheck/Contract/ResourceWarningType.rs";

const P98: &str =
	"Element/Air/Configuration/Source/HealthCheck/Contract/WarningSeverity.rs";

const P99: &str = "Element/Air/Configuration/Source/HealthCheck/Manager/HealthCheckManager.rs";

const P100: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/HealthCheckConfig.rs";

const P101: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/HealthCheckRecord.rs";

const P102: &str = "Element/Air/Configuration/Source/HealthCheck/Record/HealthCheckResponse.rs";

const P103: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/HealthStatistics.rs";

const P104: &str = "Element/Air/Configuration/Source/HealthCheck/Record/PerformanceIndicators.rs";

const P105: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/RecoveryAction.rs";

const P106: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/ResourceWarning.rs";

const P107: &str =
	"Element/Air/Configuration/Source/HealthCheck/Record/ServiceHealth.rs";

const P108: &str = "Element/Air/Configuration/Source/Indexing/Background/Background/WatcherStatus.rs";

const P109: &str = "Element/Air/Configuration/Source/Indexing/Background/Max/BackgroundIndexerContext.rs";

const P110: &str =
	"Element/Air/Configuration/Source/Indexing/Background/ReactorIndexer.rs";

const P111: &str =
	"Element/Air/Configuration/Source/Indexing/FileIndexer/FileIndexer.rs";

const P112: &str = "Element/Air/Configuration/Source/Indexing/IndexResult.rs";

const P113: &str = "Element/Air/Configuration/Source/Indexing/Process/ExtractSymbols/Symbol/SymbolStatistics.rs";

const P114: &str = "Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Matches/DirectoryStatistics.rs";

const P115: &str = "Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Scan/ScanDirectoryResult.rs";

const P116: &str = "Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Scan/Verdict.rs";

const P117: &str = "Element/Air/Configuration/Source/Indexing/State/CreateState/Contract/FileIndex.rs";

const P118: &str = "Element/Air/Configuration/Source/Indexing/State/CreateState/Contract/FileMetadata.rs";

const P119: &str = "Element/Air/Configuration/Source/Indexing/State/CreateState/Contract/SymbolInfo.rs";

const P120: &str = "Element/Air/Configuration/Source/Indexing/State/CreateState/Contract/SymbolKind.rs";

const P121: &str = "Element/Air/Configuration/Source/Indexing/State/CreateState/Contract/SymbolLocation.rs";

const P122: &str = "Element/Air/Configuration/Source/Indexing/Store/QueryIndex/Max/PaginatedSearchResults.rs";

const P123: &str = "Element/Air/Configuration/Source/Indexing/Store/QueryIndex/Max/SearchMatch.rs";

const P124: &str = "Element/Air/Configuration/Source/Indexing/Store/QueryIndex/Max/SearchMode.rs";

const P125: &str = "Element/Air/Configuration/Source/Indexing/Store/QueryIndex/Max/SearchQuery.rs";

const P126: &str = "Element/Air/Configuration/Source/Indexing/Store/QueryIndex/Max/SearchResult.rs";

const P127: &str = "Element/Air/Configuration/Source/Indexing/Store/UpdateIndex/Update/UpdateBatchResult.rs";

const P128: &str = "Element/Air/Configuration/Source/Indexing/Store/UpdateIndex/Watcher/RepairResult.rs";

const P129: &str = "Element/Air/Configuration/Source/Indexing/Store/UpdateIndex/Watcher/WatcherEventResult.rs";

const P130: &str = "Element/Air/Configuration/Source/Indexing/Watch/Handle/DebouncedEventHandler.rs";

const P131: &str =
	"Element/Air/Configuration/Source/Indexing/Watch/Handle/FileChangeInfo.rs";

const P132: &str =
	"Element/Air/Configuration/Source/Indexing/Watch/Handle/FileChangeType.rs";

const P133: &str = "Element/Air/Configuration/Source/Indexing/Watch/Handle/ProcessedChangeResult.rs";

const P134: &str = "Element/Air/Configuration/Source/Indexing/Watch/Processed/ProcessedChange.rs";

const P135: &str = "Element/Air/Configuration/Source/Library.rs";

const P136: &str = "Element/Air/Configuration/Source/Logging/ContextLogger/Context/ContextLogger.rs";

const P137: &str = "Element/Air/Configuration/Source/Logging/ContextLogger/Context/RotatingFileWriter.rs";

const P138: &str =
	"Element/Air/Configuration/Source/Logging/LogContext/LogContext.rs";

const P139: &str = "Element/Air/Configuration/Source/Logging/LogManager.rs";

const P140: &str =
	"Element/Air/Configuration/Source/Logging/LogRotationConfig/LogRotation.rs";

const P141: &str = "Element/Air/Configuration/Source/Logging/LogRotationConfig/LogRotationConfig.rs";

const P142: &str =
	"Element/Air/Configuration/Source/Logging/SensitiveDataConfig.rs";

const P143: &str =
	"Element/Air/Configuration/Source/Logging/SensitiveDataFilter.rs";

const P144: &str =
	"Element/Air/Configuration/Source/Logging/StructuredLogEntry.rs";

const P145: &str =
	"Element/Air/Configuration/Source/Metrics/AggregationValidator.rs";

const P146: &str = "Element/Air/Configuration/Source/Metrics/MetricGuard.rs";

const P147: &str =
	"Element/Air/Configuration/Source/Metrics/MetricsCollector.rs";

const P148: &str = "Element/Air/Configuration/Source/Metrics/MetricsData.rs";

const P149: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/Plugin.rs";

const P150: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginCapability.rs";

const P151: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginDependency.rs";

const P152: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginHooks.rs";

const P153: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginManifest.rs";

const P154: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginMetadata.rs";

const P155: &str =
	"Element/Air/Configuration/Source/Plugins/Contract/PluginPermission.rs";

const P156: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginDiscoveryResult.rs";

const P157: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginInfo.rs";

const P158: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginMessage.rs";

const P159: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginRegistry.rs";

const P160: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginState.rs";

const P161: &str =
	"Element/Air/Configuration/Source/Plugins/Model/PluginValidationResult.rs";

const P162: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/APIVersion/APIVersion.rs";

const P163: &str = "Element/Air/Configuration/Source/Plugins/Runtime/APIVersion/APIVersionManager.rs";

const P164: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/EventBus/PluginEvent.rs";

const P165: &str = "Element/Air/Configuration/Source/Plugins/Runtime/EventBus/PluginEventBus.rs";

const P166: &str = "Element/Air/Configuration/Source/Plugins/Runtime/EventBus/PluginEventHandler.rs";

const P167: &str = "Element/Air/Configuration/Source/Plugins/Runtime/PluginLoader/LoadedPlugin.rs";

const P168: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginLoader/MainKind.rs";

const P169: &str = "Element/Air/Configuration/Source/Plugins/Runtime/PluginLoader/PluginLoader.rs";

const P170: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginManager.rs";

const P171: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox.rs";

const P172: &str = "Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox/Policy/WindowsLimits.rs";

const P173: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox/Unix.rs";

const P174: &str = "Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox/Unsupported.rs";

const P175: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox/Windows.rs";

const P176: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandboxConfig.rs";

const P177: &str =
	"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandboxManager.rs";

const P178: &str = "Element/Air/Configuration/Source/Plugins/Test.rs";

const P179: &str =
	"Element/Air/Configuration/Source/Resilience/BulkheadConfig.rs";

const P180: &str =
	"Element/Air/Configuration/Source/Resilience/BulkheadExecutor.rs";

const P181: &str =
	"Element/Air/Configuration/Source/Resilience/BulkheadStatistics.rs";

const P182: &str =
	"Element/Air/Configuration/Source/Resilience/CircuitBreaker.rs";

const P183: &str =
	"Element/Air/Configuration/Source/Resilience/CircuitBreakerConfig.rs";

const P184: &str =
	"Element/Air/Configuration/Source/Resilience/CircuitEvent.rs";

const P185: &str =
	"Element/Air/Configuration/Source/Resilience/CircuitState.rs";

const P186: &str =
	"Element/Air/Configuration/Source/Resilience/CircuitStatistics.rs";

const P187: &str = "Element/Air/Configuration/Source/Resilience/CircuitStatistics/ImplDeserialize.rs";

const P188: &str =
	"Element/Air/Configuration/Source/Resilience/ResilienceOrchestrator.rs";

const P189: &str =
	"Element/Air/Configuration/Source/Resilience/Retry/ErrorClass.rs";

const P190: &str =
	"Element/Air/Configuration/Source/Resilience/Retry/RetryBudget.rs";

const P191: &str =
	"Element/Air/Configuration/Source/Resilience/Retry/RetryEvent.rs";

const P192: &str =
	"Element/Air/Configuration/Source/Resilience/Retry/RetryManager.rs";

const P193: &str =
	"Element/Air/Configuration/Source/Resilience/Retry/RetryPolicy.rs";

const P194: &str = "Element/Air/Configuration/Source/Resilience/Timeout.rs";

const P195: &str =
	"Element/Air/Configuration/Source/Security/ChecksumVerifier.rs";

const P196: &str =
	"Element/Air/Configuration/Source/Security/RateLimitConfig.rs";

const P197: &str =
	"Element/Air/Configuration/Source/Security/RateLimitStatus.rs";

const P198: &str = "Element/Air/Configuration/Source/Security/RateLimiter/RateLimiterStruct.rs";

const P199: &str = "Element/Air/Configuration/Source/Security/SecureBytes.rs";

const P200: &str = "Element/Air/Configuration/Source/Security/SecureStorage/EncryptedCredential.rs";

const P201: &str = "Element/Air/Configuration/Source/Security/SecureStorage/KeyRotationResult.rs";

const P202: &str = "Element/Air/Configuration/Source/Security/SecureStorage/SecureStorageStruct.rs";

const P203: &str =
	"Element/Air/Configuration/Source/Security/SecurityAuditor.rs";

const P204: &str = "Element/Air/Configuration/Source/Security/SecurityEvent.rs";

const P205: &str =
	"Element/Air/Configuration/Source/Security/SecurityEventType.rs";

const P206: &str =
	"Element/Air/Configuration/Source/Security/SecuritySeverity.rs";

const P207: &str = "Element/Air/Configuration/Source/Security/TokenBucket.rs";

const P208: &str = "Element/Air/Configuration/Source/Tracing/PropagationContext/PropagationContext.rs";

const P209: &str = "Element/Air/Configuration/Source/Tracing/SamplingConfig.rs";

const P210: &str = "Element/Air/Configuration/Source/Tracing/SpanEvent.rs";

const P211: &str = "Element/Air/Configuration/Source/Tracing/SpanStatus.rs";

const P212: &str = "Element/Air/Configuration/Source/Tracing/TraceGenerator.rs";

const P213: &str = "Element/Air/Configuration/Source/Tracing/TraceMetadata.rs";

const P214: &str = "Element/Air/Configuration/Source/Tracing/TraceSpan.rs";

const P215: &str =
	"Element/Air/Configuration/Source/Tracing/TraceStatistics.rs";

const P216: &str = "Element/Air/Configuration/Source/Tracing/TraceStatus.rs";

const P217: &str = "Element/Air/Configuration/Source/Updates/Checksum/ChecksumUtil/VerifyOutcome.rs";

const P218: &str =
	"Element/Air/Configuration/Source/Updates/Contract/PackageFormat.rs";

const P219: &str =
	"Element/Air/Configuration/Source/Updates/Contract/PlatformConfig.rs";

const P220: &str =
	"Element/Air/Configuration/Source/Updates/Contract/PlatformMetadata.rs";

const P221: &str =
	"Element/Air/Configuration/Source/Updates/Contract/UpdateChannel.rs";

const P222: &str =
	"Element/Air/Configuration/Source/Updates/Contract/UpdateInfo.rs";

const P223: &str =
	"Element/Air/Configuration/Source/Updates/Contract/UpdateStatus.rs";

const P224: &str =
	"Element/Air/Configuration/Source/Updates/Contract/UpdateTelemetry.rs";

const P225: &str =
	"Element/Air/Configuration/Source/Updates/Lifecycle/DownloadSession.rs";

const P226: &str =
	"Element/Air/Configuration/Source/Updates/Lifecycle/InstallationStatus.rs";

const P227: &str =
	"Element/Air/Configuration/Source/Updates/Lifecycle/RollbackHistory.rs";

const P228: &str =
	"Element/Air/Configuration/Source/Updates/Lifecycle/RollbackState.rs";

const P229: &str =
	"Element/Air/Configuration/Source/Updates/Manager/UpdateManager.rs";

const P230: &str = "Element/Air/Configuration/Source/Vine/Error/AirCompat.rs";

const P231: &str = "Element/Air/Configuration/Source/Vine/Error/Result.rs";

const P232: &str =
	"Element/Air/Configuration/Source/Vine/Server/AirVinegRPCService.rs";

const P233: &str =
	"Element/Air/Configuration/Source/Vine/Server/ConnectionMetadata.rs";

const P234: &str =
	"Element/Cache/Configuration/Source/AssetMemoryMap/CacheStat.rs";

const P235: &str = "Element/Cache/Configuration/Source/AssetMemoryMap/Entry.rs";

const P236: &str = "Element/Cache/Configuration/Source/Boundary/Summary.rs";

const P237: &str =
	"Element/Cache/Configuration/Source/PathCanon/Cache/Failure.rs";

const P238: &str = "Element/Cache/Configuration/Source/PathCanon/CacheStat.rs";

const P239: &str =
	"Element/Cache/Configuration/Source/Test/Support/BudgetEnv.rs";

const P240: &str = "Element/Cache/Configuration/Source/Test/Support/Temp.rs";

const P241: &str = "Element/Echo/Configuration/Source/Boundary/Summary.rs";

const P242: &str = "Element/Echo/Configuration/Source/Queue/Prioritized.rs";

const P243: &str = "Element/Echo/Configuration/Source/Queue/Priority.rs";

const P244: &str = "Element/Echo/Configuration/Source/Queue/StealingQueue.rs";

const P245: &str =
	"Element/Echo/Configuration/Source/Queue/StealingQueue/Context.rs";

const P246: &str =
	"Element/Echo/Configuration/Source/Queue/StealingQueue/Share.rs";

const P247: &str = "Element/Echo/Configuration/Source/Scheduler.rs";

const P248: &str = "Element/Echo/Configuration/Source/Scheduler/Builder.rs";

const P249: &str = "Element/Echo/Configuration/Source/Scheduler/Concurrency.rs";

const P250: &str = "Element/Echo/Configuration/Source/Scheduler/Worker.rs";

const P251: &str =
	"Element/Echo/Configuration/Source/Scheduler/Worker/Guarded.rs";

const P252: &str = "Element/Echo/Configuration/Source/Task.rs";

const P253: &str = "Element/Echo/Configuration/Source/Task/Operation.rs";

const P254: &str = "Element/Echo/Configuration/Source/Task/Priority.rs";

const P255: &str = "Element/Exchange/Configuration/Source/CLI/Root.rs";

const P256: &str = "Element/Exchange/Configuration/Source/CLI/Verb.rs";

const P257: &str =
	"Element/Exchange/Configuration/Source/Catalog/Model/Capability_Row.rs";

const P258: &str =
	"Element/Exchange/Configuration/Source/Catalog/Model/Counts.rs";

const P259: &str =
	"Element/Exchange/Configuration/Source/Catalog/Model/Custom_Row.rs";

const P260: &str =
	"Element/Exchange/Configuration/Source/Catalog/Model/Element_Row.rs";

const P261: &str =
	"Element/Exchange/Configuration/Source/Catalog/Model/Summary.rs";

const P262: &str =
	"Element/Exchange/Configuration/Source/Checks/Atlas/Atlas_Check.rs";

const P263: &str = "Element/Exchange/Configuration/Source/Checks/Compatibility/Compatibility_Check.rs";

const P264: &str = "Element/Exchange/Configuration/Source/Checks/Conformance/Conformance_Check.rs";

const P265: &str =
	"Element/Exchange/Configuration/Source/Declare/Contract/Declaration.rs";

const P266: &str =
	"Element/Exchange/Configuration/Source/Declare/Contract/Material.rs";

const P267: &str =
	"Element/Exchange/Configuration/Source/Declare/Contract/Payload.rs";

const P268: &str = "Element/Exchange/Configuration/Source/Declare/Raw.rs";

const P269: &str =
	"Element/Exchange/Configuration/Source/Dialects/CustomDialect.rs";

const P270: &str =
	"Element/Exchange/Configuration/Source/Generation/Model/Counts.rs";

const P271: &str =
	"Element/Exchange/Configuration/Source/Generation/Model/Generator_Row.rs";

const P272: &str =
	"Element/Exchange/Configuration/Source/Generation/Model/Owner_Row.rs";

const P273: &str =
	"Element/Exchange/Configuration/Source/Generation/Model/Summary.rs";

const P274: &str = "Element/Exchange/Configuration/Source/Generation/Rows.rs";

const P275: &str = "Element/Exchange/Configuration/Source/Recurse/Reading.rs";

const P276: &str = "Element/Exchange/Configuration/Source/Resolve/Link.rs";

const P277: &str =
	"Element/Exchange/Configuration/Source/Resolve/Resolution.rs";

const P278: &str =
	"Element/Grove/Configuration/Source/API/Test/TestJSONUtils.rs";

const P279: &str =
	"Element/Grove/Configuration/Source/API/Types/Completion/CompletionItem.rs";

const P280: &str = "Element/Grove/Configuration/Source/API/Types/Completion/CompletionItemDocumentation.rs";

const P281: &str = "Element/Grove/Configuration/Source/API/Types/Completion/CompletionItemDocumentationValue.rs";

const P282: &str = "Element/Grove/Configuration/Source/API/Types/Completion/CompletionItemKind.rs";

const P283: &str =
	"Element/Grove/Configuration/Source/API/Types/Diagnostic/Diagnostic.rs";

const P284: &str =
	"Element/Grove/Configuration/Source/API/Types/Diagnostic/DiagnosticCode.rs";

const P285: &str = "Element/Grove/Configuration/Source/API/Types/Diagnostic/DiagnosticRelatedInformation.rs";

const P286: &str = "Element/Grove/Configuration/Source/API/Types/Diagnostic/DiagnosticSeverity.rs";

const P287: &str =
	"Element/Grove/Configuration/Source/API/Types/Diagnostic/DiagnosticTag.rs";

const P288: &str = "Element/Grove/Configuration/Source/API/Types/Document/PartialResultParams.rs";

const P289: &str = "Element/Grove/Configuration/Source/API/Types/Document/TextDocumentIdentifier.rs";

const P290: &str =
	"Element/Grove/Configuration/Source/API/Types/Document/TextDocumentItem.rs";

const P291: &str = "Element/Grove/Configuration/Source/API/Types/Document/VersionedTextDocumentIdentifier.rs";

const P292: &str = "Element/Grove/Configuration/Source/API/Types/Document/WorkDoneProgressParams.rs";

const P293: &str =
	"Element/Grove/Configuration/Source/API/Types/File/CreateFileOptions.rs";

const P294: &str =
	"Element/Grove/Configuration/Source/API/Types/File/CreateFileParams.rs";

const P295: &str =
	"Element/Grove/Configuration/Source/API/Types/File/FileCreate.rs";

const P296: &str =
	"Element/Grove/Configuration/Source/API/Types/Geometry/Location.rs";

const P297: &str =
	"Element/Grove/Configuration/Source/API/Types/Geometry/Position.rs";

const P298: &str =
	"Element/Grove/Configuration/Source/API/Types/Geometry/Range.rs";

const P299: &str =
	"Element/Grove/Configuration/Source/API/Types/Geometry/TextEdit.rs";

const P300: &str =
	"Element/Grove/Configuration/Source/API/Types/Geometry/WorkspaceEdit.rs";

const P301: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/CommandNamespace.rs";

const P302: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/CommandNamespace/Contract/Command.rs";

const P303: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/CommandNamespace/Contract/CommandCallback.rs";

const P304: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/DebugNamespace.rs";

const P305: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/DiagnosticCollection.rs";

const P306: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/L10nNamespace.rs";

const P307: &str = "Element/Grove/Configuration/Source/API/VSCode/CommandSurface/TestingNamespace.rs";

const P308: &str =
	"Element/Grove/Configuration/Source/API/VSCode/Contract/Disposable.rs";

const P309: &str =
	"Element/Grove/Configuration/Source/API/VSCode/Contract/DocumentFilter.rs";

const P310: &str = "Element/Grove/Configuration/Source/API/VSCode/Contract/DocumentSelector.rs";

const P311: &str =
	"Element/Grove/Configuration/Source/API/VSCode/Contract/ProviderStore.rs";

const P312: &str = "Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/AuthenticationNamespace.rs";

const P313: &str = "Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/Environment.rs";

const P314: &str = "Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/Extension.rs";

const P315: &str = "Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/ExtensionNamespace.rs";

const P316: &str = "Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/VSCodeAPI.rs";

const P317: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/CommentsNamespace.rs";

const P318: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/CompletionItemProvider/CompletionContext.rs";

const P319: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/CompletionItemProvider/CompletionItemProvider.rs";

const P320: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/CompletionItemProvider/CompletionTriggerKind.rs";

const P321: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/LanguageNamespace.rs";

const P322: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/LmNamespace.rs";

const P323: &str = "Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/SCMNamespace.rs";

const P324: &str = "Element/Grove/Configuration/Source/API/VSCode/WindowSurface/ChatNamespace.rs";

const P325: &str = "Element/Grove/Configuration/Source/API/VSCode/WindowSurface/OutputChannel.rs";

const P326: &str = "Element/Grove/Configuration/Source/API/VSCode/WindowSurface/TerminalNamespace.rs";

const P327: &str = "Element/Grove/Configuration/Source/API/VSCode/WindowSurface/WebviewNamespace.rs";

const P328: &str =
	"Element/Grove/Configuration/Source/API/VSCode/WindowSurface/Window.rs";

const P329: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/NotebooksNamespace.rs";

const P330: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/TasksNamespace.rs";

const P331: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/Workspace.rs";

const P332: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/Workspace/WorkspaceFolder.rs";

const P333: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/WorkspaceConfiguration.rs";

const P334: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/WorkspaceFS.rs";

const P335: &str = "Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/WorkspaceFS/FileStat.rs";

const P336: &str = "Element/Grove/Configuration/Source/Binary/BinaryConfig.rs";

const P337: &str =
	"Element/Grove/Configuration/Source/Binary/Build/RuntimeBuild.rs";

const P338: &str =
	"Element/Grove/Configuration/Source/Binary/Build/ServiceRegister.rs";

const P339: &str = "Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Contract/HeartbeatHandle.rs";

const P340: &str = "Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Contract/HeartbeatHandle/Test.rs";

const P341: &str = "Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Contract/ServiceRegistration.rs";

const P342: &str = "Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Contract/ServiceRegistrationResult.rs";

const P343: &str = "Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Contract/ServiceType.rs";

const P344: &str = "Element/Grove/Configuration/Source/Binary/Main/CLIArgs.rs";

const P345: &str = "Element/Grove/Configuration/Source/Binary/Main/Entry.rs";

const P346: &str = "Element/Grove/Configuration/Source/Binary/Main/Entry/Contract/BuildResult.rs";

const P347: &str = "Element/Grove/Configuration/Source/Binary/Main/Entry/Contract/ExtensionInfo.rs";

const P348: &str = "Element/Grove/Configuration/Source/Binary/Main/Entry/Contract/ValidationResult.rs";

const P349: &str =
	"Element/Grove/Configuration/Source/Binary/Main/MainResult.rs";

const P350: &str = "Element/Grove/Configuration/Source/Boundary/Summary.rs";

const P351: &str = "Element/Grove/Configuration/Source/CLI/Root.rs";

const P352: &str = "Element/Grove/Configuration/Source/CLI/Verb.rs";

const P353: &str = "Element/Grove/Configuration/Source/CLI/Verb/Common.rs";

const P354: &str =
	"Element/Grove/Configuration/Source/Common/Error/GroveError.rs";

const P355: &str =
	"Element/Grove/Configuration/Source/Common/Error/GroveResult.rs";

const P356: &str =
	"Element/Grove/Configuration/Source/Common/Error/ResultExt.rs";

const P357: &str = "Element/Grove/Configuration/Source/Common/Result.rs";

const P358: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Error/GroveError.rs";

const P359: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Error/GroveResult.rs";

const P360: &str = "Element/Grove/Configuration/Source/Common/Traits/Extension/ExtensionContext.rs";

const P361: &str = "Element/Grove/Configuration/Source/Common/Traits/Extension/ExtensionMetadata.rs";

const P362: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Identity/Identifiable.rs";

const P363: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Identity/Named.rs";

const P364: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Identity/Versioned.rs";

const P365: &str = "Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Configurable.rs";

const P366: &str = "Element/Grove/Configuration/Source/Common/Traits/Lifecycle/ContextClone.rs";

const P367: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Disposable.rs";

const P368: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Observable.rs";

const P369: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Resettable.rs";

const P370: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Stateful.rs";

const P371: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Lifecycle/Validatable.rs";

const P372: &str =
	"Element/Grove/Configuration/Source/Common/Traits/Operation/Retryable.rs";

const P373: &str = "Element/Grove/Configuration/Source/Common/Traits/Operation/RetryableTrait.rs";

const P374: &str = "Element/Grove/Configuration/Source/Common/Traits/Operation/Serializable.rs";

const P375: &str = "Element/Grove/Configuration/Source/Common/Traits/Test.rs";

const P376: &str =
	"Element/Grove/Configuration/Source/Host/Configuration/Config.rs";

const P377: &str =
	"Element/Grove/Configuration/Source/Host/Extension/ExtensionHost.rs";

const P378: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionHost/Contract/HostState.rs";

const P379: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionHost/Contract/HostStats.rs";

const P380: &str =
	"Element/Grove/Configuration/Source/Host/Extension/ExtensionManager.rs";

const P381: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionManager/Contract/ExtensionInfo.rs";

const P382: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionManager/Contract/ExtensionState.rs";

const P383: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionManager/Contract/ExtensionStats.rs";

const P384: &str = "Element/Grove/Configuration/Source/Host/Extension/ExtensionManager/Contract/ExtensionType.rs";

const P385: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl.rs";

const P386: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APICall.rs";

const P387: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APICallRequest.rs";

const P388: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APICallResponse.rs";

const P389: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APIHandler.rs";

const P390: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APIMethodInfo.rs";

const P391: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Contract/APIStats.rs";

const P392: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Session/APIContext.rs";

const P393: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Session/BridgeHandle.rs";

const P394: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Session/EmptyCompletionProvider.rs";

const P395: &str = "Element/Grove/Configuration/Source/Host/Runtime/APIBridge/Session/Selection.rs";

const P396: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Contract/ActivationError.rs";

const P397: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Contract/Result.rs";

const P398: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Engine/ActivationContext.rs";

const P399: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Engine/ActivationEngine.rs";

const P400: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Engine/ActivationHandler.rs";

const P401: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Engine/WildMatch.rs";

const P402: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Event/ActivationEvent.rs";

const P403: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Event/ActivationRecord.rs";

const P404: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Event/ActivationReport.rs";

const P405: &str = "Element/Grove/Configuration/Source/Host/Runtime/Activation/Event/ActivationReport/Failure.rs";

const P406: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/Event/LifecycleEvent.rs";

const P407: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/Event/LifecycleEventHandler.rs";

const P408: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/Event/LifecycleEventRecord.rs";

const P409: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleManager.rs";

const P410: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleManager/Contract/LifecycleCallback.rs";

const P411: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleManager/Contract/LifecycleHandlerInfo.rs";

const P412: &str = "Element/Grove/Configuration/Source/Host/Runtime/Lifecycle/State/LifecycleState.rs";

const P413: &str = "Element/Grove/Configuration/Source/Host/Server.rs";

const P414: &str =
	"Element/Grove/Configuration/Source/Host/Server/Methods/Events.rs";

const P415: &str = "Element/Grove/Configuration/Source/Metadata.rs";

const P416: &str = "Element/Grove/Configuration/Source/Protocol/MessageType.rs";

const P417: &str =
	"Element/Grove/Configuration/Source/Protocol/ProtocolConfig.rs";

const P418: &str =
	"Element/Grove/Configuration/Source/Protocol/ProtocolError.rs";

const P419: &str = "Element/Grove/Configuration/Source/Protocol/SpineConnection/ConnectionMetrics.rs";

const P420: &str = "Element/Grove/Configuration/Source/Protocol/SpineConnection/ConnectionState.rs";

const P421: &str = "Element/Grove/Configuration/Source/Protocol/SpineConnection/HeartbeatConfig.rs";

const P422: &str = "Element/Grove/Configuration/Source/Protocol/SpineConnection/SpineConnectionImpl.rs";

const P423: &str =
	"Element/Grove/Configuration/Source/Services/ConfigurationService.rs";

const P424: &str = "Element/Grove/Configuration/Source/Services/ConfigurationService/Contract/ConfigurationScope.rs";

const P425: &str = "Element/Grove/Configuration/Source/Services/ConfigurationService/Contract/ConfigurationValue.rs";

const P426: &str = "Element/Grove/Configuration/Source/Services/ConfigurationService/Contract/ConfigurationWatcherCallback.rs";

const P427: &str = "Element/Grove/Configuration/Source/Services/Service.rs";

const P428: &str =
	"Element/Grove/Configuration/Source/Services/ServiceConfig.rs";

const P429: &str =
	"Element/Grove/Configuration/Source/Transport/Channel/IPCTransport.rs";

const P430: &str = "Element/Grove/Configuration/Source/Transport/Channel/IPCTransport/Contract/IPCConnection.rs";

const P431: &str = "Element/Grove/Configuration/Source/Transport/Channel/IPCTransport/Contract/IPCTransportError.rs";

const P432: &str =
	"Element/Grove/Configuration/Source/Transport/Channel/MistTransport.rs";

const P433: &str =
	"Element/Grove/Configuration/Source/Transport/Channel/WASMTransport.rs";

const P434: &str = "Element/Grove/Configuration/Source/Transport/Channel/WASMTransport/Contract/FunctionCallStats.rs";

const P435: &str = "Element/Grove/Configuration/Source/Transport/Channel/WASMTransport/Contract/ModuleInstance.rs";

const P436: &str = "Element/Grove/Configuration/Source/Transport/Channel/WASMTransport/Contract/WASMModuleInfo.rs";

const P437: &str = "Element/Grove/Configuration/Source/Transport/Channel/WASMTransport/Contract/WASMTransportError.rs";

const P438: &str =
	"Element/Grove/Configuration/Source/Transport/Channel/gRPCTransport.rs";

const P439: &str = "Element/Grove/Configuration/Source/Transport/Channel/gRPCTransport/gRPCTransportError.rs";

const P440: &str = "Element/Grove/Configuration/Source/Transport/Strategy/Request/RequestCorrelationID.rs";

const P441: &str = "Element/Grove/Configuration/Source/Transport/Strategy/Request/RequestMethod.rs";

const P442: &str =
	"Element/Grove/Configuration/Source/Transport/Strategy/Transport.rs";

const P443: &str =
	"Element/Grove/Configuration/Source/Transport/Strategy/TransportMessage.rs";

const P444: &str =
	"Element/Grove/Configuration/Source/Transport/Strategy/TransportState.rs";

const P445: &str =
	"Element/Grove/Configuration/Source/Transport/Strategy/TransportStats.rs";

const P446: &str = "Element/Grove/Configuration/Source/Transport/Strategy/TransportStrategy.rs";

const P447: &str =
	"Element/Grove/Configuration/Source/Transport/Strategy/TransportType.rs";

const P448: &str =
	"Element/Grove/Configuration/Source/Transport/TransportConfig.rs";

const P449: &str =
	"Element/Grove/Configuration/Source/WASM/Bridge/EventDispatcher.rs";

const P450: &str = "Element/Grove/Configuration/Source/WASM/Bridge/EventDispatcher/EventDispatchResult.rs";

const P451: &str = "Element/Grove/Configuration/Source/WASM/Bridge/EventDispatcher/Methods/Provider/CallProvider.rs";

const P452: &str =
	"Element/Grove/Configuration/Source/WASM/Bridge/FunctionExport.rs";

const P453: &str = "Element/Grove/Configuration/Source/WASM/Bridge/FunctionExport/Contract/ExportConfig.rs";

const P454: &str = "Element/Grove/Configuration/Source/WASM/Bridge/FunctionExport/Contract/FunctionStats.rs";

const P455: &str = "Element/Grove/Configuration/Source/WASM/Bridge/FunctionExport/Contract/HostFunctionRegistry.rs";

const P456: &str = "Element/Grove/Configuration/Source/WASM/Bridge/FunctionExport/Contract/RegisteredHostFunction.rs";

const P457: &str = "Element/Grove/Configuration/Source/WASM/Bridge/GuestMemory/Contract/GuestMemoryContext.rs";

const P458: &str = "Element/Grove/Configuration/Source/WASM/Bridge/GuestMemory/Store/StoreInstance.rs";

const P459: &str =
	"Element/Grove/Configuration/Source/WASM/Bridge/HostBridge.rs";

const P460: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Callback/AsyncCallback.rs";

const P461: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Callback/AsyncHostFunctionCallback.rs";

const P462: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Callback/HostFunctionCallback.rs";

const P463: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Error/BridgeError.rs";

const P464: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Error/BridgeResult.rs";

const P465: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Function.rs";

const P466: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Message/HostMessage.rs";

const P467: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Message/HostResponse.rs";

const P468: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Message/WASMMessage.rs";

const P469: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Signature/FunctionSignature.rs";

const P470: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Signature/ParamType.rs";

const P471: &str = "Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/Contract/Signature/ReturnType.rs";

const P472: &str =
	"Element/Grove/Configuration/Source/WASM/Engine/MemoryManager.rs";

const P473: &str = "Element/Grove/Configuration/Source/WASM/Engine/MemoryManager/Contract/MemoryAllocation.rs";

const P474: &str = "Element/Grove/Configuration/Source/WASM/Engine/MemoryManager/Contract/MemoryLimits.rs";

const P475: &str = "Element/Grove/Configuration/Source/WASM/Engine/MemoryManager/Contract/MemoryStats.rs";

const P476: &str =
	"Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader.rs";

const P477: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Declaration/ImportDeclaration.rs";

const P478: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Declaration/ImportKind.rs";

const P479: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Instance/Exports.rs";

const P480: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Instance/ModuleInfo.rs";

const P481: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Instance/WASMInstance.rs";

const P482: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Module/CompiledModule.rs";

const P483: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Module/ModuleSourceType.rs";

const P484: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Module/WASMModule.rs";

const P485: &str = "Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Contract/Options/ModuleLoadOptions.rs";

const P486: &str = "Element/Grove/Configuration/Source/WASM/Engine/Runtime.rs";

const P487: &str = "Element/Grove/Configuration/Source/WASM/Engine/Runtime/Contract/StoreData.rs";

const P488: &str = "Element/Grove/Configuration/Source/WASM/Engine/Runtime/Contract/WASMConfig.rs";

const P489: &str = "Element/Grove/Configuration/Source/WASM/Engine/Runtime/Contract/WasiCapabilities.rs";

const P490: &str = "Element/Grove/Configuration/Source/WASM/Engine/Runtime/Contract/WasiPreopenDir.rs";

const P491: &str = "Element/Grove/Configuration/Source/WASM/WASMStats.rs";

const P492: &str = "Element/Mist/Configuration/Source/Boundary/Summary.rs";

const P493: &str = "Element/Mist/Configuration/Source/Resolver/Loopback.rs";

const P494: &str = "Element/Mist/Configuration/Source/Resolver/Tokio.rs";

const P495: &str = "Element/Mist/Configuration/Source/Resolver/Tokio/Cache.rs";

const P496: &str = "Element/Mist/Configuration/Source/Resolver/Tokio/Hosts.rs";

const P497: &str = "Element/Mist/Configuration/Source/Resolver/Tokio/Reply.rs";

const P498: &str = "Element/Mist/Configuration/Source/WebSocket/Client.rs";

const P499: &str = "Element/Mist/Configuration/Source/WebSocket/Error.rs";

const P500: &str = "Element/Mist/Configuration/Source/WebSocket/Fallback.rs";

const P501: &str = "Element/Mist/Configuration/Source/WebSocket/Handler.rs";

const P502: &str = "Element/Mist/Configuration/Source/WebSocket/Pending.rs";

const P503: &str = "Element/Mist/Configuration/Source/WebSocket/Registry.rs";

const P504: &str = "Element/Mist/Configuration/Source/WebSocket/Secret.rs";

const P505: &str = "Element/SideCar/Configuration/Source/Boundary/Summary.rs";

const P506: &str = "Element/SideCar/Configuration/Source/CLI/Download/Root.rs";

const P507: &str = "Element/SideCar/Configuration/Source/CLI/Download/Verb.rs";

const P508: &str = "Element/SideCar/Configuration/Source/CLI/Root.rs";

const P509: &str = "Element/SideCar/Configuration/Source/CLI/Serve/Root.rs";

const P510: &str = "Element/SideCar/Configuration/Source/CLI/Serve/Verb.rs";

const P511: &str = "Element/SideCar/Configuration/Source/CLI/Verb.rs";

const P512: &str = "Element/SideCar/Configuration/Source/Download/Support/Layout/PlatformTarget.rs";

const P513: &str = "Element/SideCar/Configuration/Source/Download/Support/Network/NodeVersionInfo.rs";

const P514: &str = "Element/SideCar/Configuration/Source/Download/Support/Tasks/ArchiveType.rs";

const P515: &str = "Element/SideCar/Configuration/Source/Download/Support/Tasks/DownloadCache.rs";

const P516: &str = "Element/SideCar/Configuration/Source/Download/Support/Tasks/DownloadTask.rs";

const P517: &str = "Element/Vine/Configuration/Source/Boundary/Summary.rs";

const P518: &str = "Element/Vine/Configuration/Source/CLI/Root.rs";

const P519: &str = "Element/Vine/Configuration/Source/CLI/Verb.rs";

const P520: &str = "Element/Vine/Configuration/Source/Client/Connection/CheckSideCarHealth/State.rs";

const P521: &str =
	"Element/Vine/Configuration/Source/Client/Contract/Endpoint/Endpoint.rs";

const P522: &str =
	"Element/Vine/Configuration/Source/Client/Contract/Endpoint/Scheme.rs";

const P523: &str =
	"Element/Vine/Configuration/Source/Client/Contract/NotificationFrame.rs";

const P524: &str = "Element/Vine/Configuration/Source/Client/Contract/NotificationFrame/Direction.rs";

const P525: &str = "Element/Vine/Configuration/Source/Client/State/Shared/Contract/CocoonClient.rs";

const P526: &str = "Element/Vine/Configuration/Source/Client/State/Shared/Registry/ConnectionMetadata.rs";

const P527: &str =
	"Element/Vine/Configuration/Source/Error/Classification/Class.rs";

const P528: &str = "Element/Vine/Configuration/Source/Error/Delivery.rs";

const P529: &str = "Element/Vine/Configuration/Source/Error/Result.rs";

const P530: &str = "Element/Vine/Configuration/Source/Error/VineError.rs";

const P532: &str =
	"Element/Vine/Configuration/Source/Host/ApplicationStateAccess.rs";

const P534: &str = "Element/Vine/Configuration/Source/Host/RendererEmitter.rs";

const P535: &str = "Element/Vine/Configuration/Source/Host/VineHost.rs";

const P536: &str =
	"Element/Vine/Configuration/Source/Multiplexer/Multiplexer.rs";

const P537: &str = "Element/Vine/Configuration/Source/Multiplexer/Outcome.rs";

const P538: &str = "Element/Vine/Configuration/Source/Multiplexer/Pending.rs";

const P539: &str =
	"Element/Vine/Configuration/Source/Multiplexer/Pending/Lease.rs";

const P540: &str =
	"Element/Vine/Configuration/Source/Multiplexer/RequestHandlerFn.rs";

const P541: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/Enumeration.rs";

const P542: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/Field.rs";

const P543: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/File.rs";

const P544: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/Message.rs";

const P545: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/Method.rs";

const P546: &str =
	"Element/Vine/Configuration/Source/Protocol/Contract/Service.rs";

const P547: &str =
	"Element/Vine/Configuration/Source/Protocol/Decode/Reader.rs";

const P548: &str = "Element/Vine/Configuration/Source/ProtocolService.rs";

const P549: &str = "Element/Vine/Configuration/Source/Route/Policy.rs";

const P550: &str = "Element/Vine/Configuration/Source/Route/Record.rs";

const P551: &str = "Element/Vine/Configuration/Source/Route/TLS.rs";

const P552: &str = "Element/Vine/Configuration/Source/Route/Transport.rs";

const P553: &str =
	"Element/Vine/Configuration/Source/Server/ConnectionLimit/Incoming.rs";

const P554: &str = "Element/Vine/Configuration/Source/Server/ConnectionLimit/LimitedConnection.rs";

const P555: &str = "Element/Vine/Configuration/Source/Server/Notification/Command/RegisterCommand/Channel.rs";

const P556: &str = "Element/Vine/Configuration/Source/Server/Notification/Command/RegisterCommand/Channel/Item.rs";

const P557: &str = "Element/Vine/Configuration/Source/Server/Notification/Decoration/DecorationTypeLifecycle/Channel.rs";

const P558: &str = "Element/Vine/Configuration/Source/Server/Notification/Decoration/DecorationTypeLifecycle/Item.rs";

const P559: &str = "Element/Vine/Configuration/Source/Server/Notification/Decoration/SetTextEditorDecorations/Channel.rs";

const P560: &str = "Element/Vine/Configuration/Source/Server/Notification/Output/OutputChannelCoalesce.rs";

const P561: &str = "Element/Vine/Configuration/Source/Server/Notification/Output/OutputChannelCoalesce/Channel.rs";

const P562: &str = "Element/Vine/Configuration/Source/Server/Notification/Output/OutputChannelCoalesce/Item.rs";

const P563: &str = "Element/Vine/Configuration/Source/Server/Notification/Output/OutputChannelCoalesce/Outcome.rs";

const P564: &str = "Element/Vine/Configuration/Source/Server/Notification/Progress/ProgressReport/Channel.rs";

const P565: &str = "Element/Vine/Configuration/Source/Server/Notification/Progress/ProgressReport/Item.rs";

const P566: &str = "Element/Vine/Configuration/Source/Server/Notification/Support/Batch/Collect.rs";

const P567: &str = "Element/Vine/Configuration/Source/Server/Notification/Support/Batch/Policy.rs";

const P568: &str = "Element/Vine/Configuration/Source/Server/Notification/Support/Batch/Reason.rs";

const P569: &str = "Element/Vine/Configuration/Source/Server/Notification/Support/Batch/Source.rs";

const P570: &str =
	"Element/Vine/Configuration/Source/Server/Security/SessionInterceptor.rs";

const P571: &str =
	"Element/Vine/Configuration/Source/Server/SpawnBindTask/ServerHandle.rs";

const P572: &str = "Element/Vine/Configuration/Source/Server/ValidateSocketAddress/BindScope.rs";

const P573: &str =
	"Element/Vine/Configuration/Source/Transfer/Envelope/PayloadKind.rs";

const P574: &str = "Element/Vine/Configuration/Source/Transfer/Stat/Field.rs";

const P575: &str =
	"Element/Vine/Configuration/Source/Transfer/TransferError.rs";

const P576: &str = "Element/Vine/Test/Integration/CocoonStub.rs";

const P577: &str = "Element/Vine/Test/Integration/EnvelopeStream.rs";

const P578: &str = "Element/Vine/Test/Integration/MountainStub.rs";

const P579: &str = "Element/Vine/Test/Integration/RendererStub.rs";

const P580: &str = "Element/Vine/Test/Integration/Served.rs";

const P581: &str = "Element/Vine/Test/Security/EnvelopeStream.rs";

const P582: &str = "Element/Vine/Test/Security/Stub.rs";

const P583: &str = "TelemetryStack/ConsoleViewer/Source/CLI/Bundle/Root.rs";

const P584: &str = "TelemetryStack/ConsoleViewer/Source/CLI/Bundle/Verb.rs";

const P585: &str = "TelemetryStack/ConsoleViewer/Source/CLI/Viewer/Root.rs";

const P586: &str = "TelemetryStack/ConsoleViewer/Source/CLI/Viewer/Verb.rs";

const P587: &str = "TelemetryStack/ConsoleViewer/Source/Main.rs";

pub static ENTRIES: &[MigrationEntry::Struct] = &[
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ApplicationState::Struct",

		CanonicalName: "ApplicationStateApplicationState",

		OldPath: P0,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ConnectionHealthReport::Struct",

		CanonicalName: "ApplicationStateConnectionHealthReport",

		OldPath: P1,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ConnectionInfo::Struct",

		CanonicalName: "ApplicationStateConnectionInfo",

		OldPath: P2,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ConnectionType::Enum",

		CanonicalName: "ApplicationStateConnectionType",

		OldPath: P3,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::PerformanceMetrics::Struct",

		CanonicalName: "ApplicationStatePerformanceMetrics",

		OldPath: P4,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::RequestState::Enum",

		CanonicalName: "ApplicationStateRequestState",

		OldPath: P5,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::RequestStatus::Struct",

		CanonicalName: "ApplicationStateRequestStatus",

		OldPath: P6,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ResourceUsage::Struct",

		CanonicalName: "ApplicationStateResourceUsage",

		OldPath: P7,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::ApplicationState::ServiceStatus::Enum",

		CanonicalName: "ApplicationStateServiceStatus",

		OldPath: P8,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Authentication::AuthSession::Credentials::Struct",

		CanonicalName: "AuthSessionCredentials",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Authentication::AuthSession::Struct",

		CanonicalName: "AuthenticationAuthSession",

		OldPath: P9,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Authentication::AuthenticationService::Struct",

		CanonicalName: "AuthenticationAuthenticationService",

		OldPath: P10,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Authentication::CredentialsStore::Struct",

		CanonicalName: "AuthenticationCredentialsStore",

		OldPath: P11,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Authentication::CryptoKeys::Struct",

		CanonicalName: "AuthenticationCryptoKeys",

		OldPath: P12,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Binary::Support::Logging::LoggingSettings::Struct",

		CanonicalName: "LoggingLoggingSettings",

		OldPath: P13,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P14,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::Command::Enum",

		CanonicalName: "CommandTypesCommandEnum",

		OldPath: P15,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::ConfigCommand::Enum",

		CanonicalName: "ConfigurationCommand",

		OldPath: P16,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::DebugCommand::Enum",

		CanonicalName: "CommandTypesDebugCommand",

		OldPath: P17,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::DiagnosticLevel::Enum",

		CanonicalName: "CommandTypesDiagnosticLevel",

		OldPath: P18,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::PermissionLevel::Enum",

		CanonicalName: "CommandTypesPermissionLevel",

		OldPath: P19,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::CommandTypes::ValidationResult::Enum",

		CanonicalName: "CommandTypesValidationResult",

		OldPath: P20,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::OutputFormat::Enum",

		CanonicalName: "CLIOutputFormat",

		OldPath: P21,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::OutputFormatter::Struct",

		CanonicalName: "CLIOutputFormatter",

		OldPath: P22,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ConfigResponse::Struct",

		CanonicalName: "ConfigurationResponse",

		OldPath: P23,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ConnectionInfo::Struct",

		CanonicalName: "ResponseTypesConnectionInfoRow",

		OldPath: P24,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::DaemonState::Struct",

		CanonicalName: "ResponseTypesDaemonState",

		OldPath: P25,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::HealthCheckResponse::Struct",

		CanonicalName: "ResponseTypesHealthCheckResponse",

		OldPath: P26,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::LogEntry::Struct",

		CanonicalName: "ResponseTypesLogEntry",

		OldPath: P27,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::MetricsResponse::Struct",

		CanonicalName: "ResponseTypesMetricsResponse",

		OldPath: P28,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceHealth::Enum",

		CanonicalName: "ResponseTypesServiceHealth",

		OldPath: P29,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceHealthDetail::Struct",

		CanonicalName: "ResponseTypesServiceHealthDetail",

		OldPath: P30,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceMetrics::Struct",

		CanonicalName: "ResponseTypesServiceMetrics",

		OldPath: P31,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceStatus::Struct",

		CanonicalName: "ResponseTypesServiceStatusRow",

		OldPath: P32,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::ResponseTypes::StatusResponse::Struct",

		CanonicalName: "ResponseTypesStatusResponse",

		OldPath: P33,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P34,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::Run::Outcome::Enum",

		CanonicalName: "RunOutcomeEnum",

		OldPath: P35,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P36,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::Verb::ConfigOperation::Enum",

		CanonicalName: "ConfigurationOperation",

		OldPath: P37,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::CLI::Verb::DebugOperation::Enum",

		CanonicalName: "VerbDebugOperation",

		OldPath: P38,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::Struct",

		CanonicalName: "ClientAirClient",

		OldPath: P39,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::AirMetrics::Struct",

		CanonicalName: "DTOAirMetrics",

		OldPath: P40,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::AirStatus::Struct",

		CanonicalName: "DTOAirStatus",

		OldPath: P41,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::DownloadStream::Struct",

		CanonicalName: "DTODownloadStream",

		OldPath: P42,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::DownloadStreamChunk::Struct",

		CanonicalName: "DTODownloadStreamChunk",

		OldPath: P43,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::ExtendedFileInfo::Struct",

		CanonicalName: "DTOExtendedFileInfo",

		OldPath: P44,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::FileInfo::Struct",

		CanonicalName: "DTOFileInfo",

		OldPath: P45,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::FileResult::Struct",

		CanonicalName: "DTOFileResult",

		OldPath: P46,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::IndexInfo::Struct",

		CanonicalName: "DTOIndexInfo",

		OldPath: P47,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::ResourceUsage::Struct",

		CanonicalName: "DTOResourceUsageRow",

		OldPath: P48,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::DTO::UpdateInfo::Struct",

		CanonicalName: "DTOUpdateInfo",

		OldPath: P49,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirClient::IntoRequestExt::Trait",

		CanonicalName: "AirClientIntoRequestExt",

		OldPath: P50,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Client::AirServiceProvider::Struct",

		CanonicalName: "ClientAirServiceProvider",

		OldPath: P51,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Struct",

		CanonicalName: "ConfigurationAirConfiguration",

		OldPath: P52,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default::AuthConfig::Struct",

		CanonicalName: "AuthConfiguration",

		OldPath: P53,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default::gRPCConfig::Struct",

		CanonicalName: "gRPCConfiguration",

		OldPath: P54,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default2::UpdateConfig::Struct",

		CanonicalName: "UpdateConfiguration",

		OldPath: P55,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default3::DownloadConfig::Struct",

		CanonicalName: "DownloadConfiguration",

		OldPath: P56,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default4::IndexingConfig::Struct",

		CanonicalName: "IndexingConfiguration",

		OldPath: P57,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default5::LoggingConfig::Struct",

		CanonicalName: "LoggingConfiguration",

		OldPath: P58,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct",

		CanonicalName: "PerformanceConfiguration",

		OldPath: P59,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::ConfigurationManager::Struct",

		CanonicalName: "ConfigurationConfigurationManager",

		OldPath: P60,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChange::Struct",

		CanonicalName: "ConfigurationChange",

		OldPath: P61,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChangeEvent::Struct",

		CanonicalName: "ConfigurationChangeEvent",

		OldPath: P62,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChangeRecord::Struct",

		CanonicalName: "ConfigurationChangeRecord",

		OldPath: P63,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigHotReload::Struct",

		CanonicalName: "ConfigurationHotReload",

		OldPath: P64,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigValidator::Trait",

		CanonicalName: "ConfigurationValidator",

		OldPath: P65,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ReloadRequest::Enum",

		CanonicalName: "ConfigurationReloadRequest",

		OldPath: P66,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ReloadStats::Struct",

		CanonicalName: "ConfigurationReloadStats",

		OldPath: P67,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::AuthConfigValidator::Struct",

		CanonicalName: "AuthConfigurationValidator",

		OldPath: P68,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::DownloadConfigValidator::Struct",

		CanonicalName: "DownloadConfigurationValidator",

		OldPath: P69,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::IndexingConfigValidator::Struct",

		CanonicalName: "IndexingConfigurationValidator",

		OldPath: P70,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::LoggingConfigValidator::Struct",

		CanonicalName: "LoggingConfigurationValidator",

		OldPath: P71,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::PerformanceConfigValidator::Struct",

		CanonicalName: "PerformanceConfigurationValidator",

		OldPath: P72,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::UpdateConfigValidator::Struct",

		CanonicalName: "UpdateConfigurationValidator",

		OldPath: P73,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::gRPCConfigValidator::Struct",

		CanonicalName: "gRPCConfigurationValidator",

		OldPath: P74,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Daemon::DaemonManager::Struct",

		CanonicalName: "DaemonDaemonManager",

		OldPath: P75,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Daemon::DaemonStatus::Struct",

		CanonicalName: "DaemonDaemonStatus",

		OldPath: P76,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Daemon::ExitCode::Enum",

		CanonicalName: "DaemonExitCode",

		OldPath: P77,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Daemon::Platform::Enum",

		CanonicalName: "DaemonPlatformEnum",

		OldPath: P78,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Daemon::PlatformInfo::Struct",

		CanonicalName: "DaemonPlatformInfo",

		OldPath: P79,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::DownloadManager::Struct",

		CanonicalName: "DownloaderDownloadManager",

		OldPath: P80,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::DownloadManager::ChunkInfo::Struct",

		CanonicalName: "DownloadManagerChunkInfo",

		OldPath: P81,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::DownloadManager::ParallelDownloadResult::Struct",

		CanonicalName: "DownloadManagerParallelDownloadResult",

		OldPath: P82,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::RateLimit::Struct",

		CanonicalName: "DownloaderRateLimit",

		OldPath: P83,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadConfig::Struct",

		CanonicalName: "DownloadConfiguration",

		OldPath: P84,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadPriority::Enum",

		CanonicalName: "TypeDownloadPriority",

		OldPath: P85,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadResult::Struct",

		CanonicalName: "TypeDownloadResult",

		OldPath: P86,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadState::Enum",

		CanonicalName: "TypeDownloadState",

		OldPath: P87,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadStatistics::Struct",

		CanonicalName: "TypeDownloadStatistics",

		OldPath: P88,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::DownloadStatus::Struct",

		CanonicalName: "TypeDownloadStatus",

		OldPath: P89,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::ProgressCallback::Type",

		CanonicalName: "TypeProgressCallback",

		OldPath: P90,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Downloader::Type::QueuedDownload::Struct",

		CanonicalName: "TypeQueuedDownload",

		OldPath: P91,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::DegradationLevel::Enum",

		CanonicalName: "ContractDegradationLevel",

		OldPath: P92,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::HealthCheckLevel::Enum",

		CanonicalName: "ContractHealthCheckLevel",

		OldPath: P93,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::HealthStatus::Enum",

		CanonicalName: "ContractHealthStatus",

		OldPath: P94,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::RecoveryActionType::Enum",

		CanonicalName: "ContractRecoveryActionType",

		OldPath: P95,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::RecoveryTrigger::Enum",

		CanonicalName: "ContractRecoveryTrigger",

		OldPath: P96,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::ResourceWarningType::Enum",

		CanonicalName: "ContractResourceWarningType",

		OldPath: P97,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Contract::WarningSeverity::Enum",

		CanonicalName: "ContractWarningSeverity",

		OldPath: P98,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Manager::HealthCheckManager::Struct",

		CanonicalName: "ManagerHealthCheckManager",

		OldPath: P99,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckConfig::Struct",

		CanonicalName: "HealthCheckConfiguration",

		OldPath: P100,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckRecord::Struct",

		CanonicalName: "RecordHealthCheckRecord",

		OldPath: P101,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckResponse::Struct",

		CanonicalName: "RecordHealthCheckResponseRow",

		OldPath: P102,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthStatistics::Struct",

		CanonicalName: "RecordHealthStatistics",

		OldPath: P103,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::PerformanceIndicators::Struct",

		CanonicalName: "RecordPerformanceIndicators",

		OldPath: P104,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::RecoveryAction::Struct",

		CanonicalName: "RecordRecoveryAction",

		OldPath: P105,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::ResourceWarning::Struct",

		CanonicalName: "RecordResourceWarning",

		OldPath: P106,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Warning_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::HealthCheck::Record::ServiceHealth::Struct",

		CanonicalName: "RecordServiceHealthRow",

		OldPath: P107,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::Background::WatcherStatus::Struct",

		CanonicalName: "BackgroundWatcherStatus",

		OldPath: P108,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::Max::BackgroundIndexerContext::Struct",

		CanonicalName: "MaxBackgroundIndexerContext",

		OldPath: P109,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Actor_Slot",

		CanonicalName: "Actor_Slot",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Command",

		CanonicalName: "Command",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Counters",

		CanonicalName: "Counters",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Event",

		CanonicalName: "Event",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Flight",

		CanonicalName: "Flight",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Forward",

		CanonicalName: "Forward",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Handle",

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
		ID: "Air::Indexing::Background::ReactorIndexer::Handle_Inner",

		CanonicalName: "Handle_Inner",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Index_Settings",

		CanonicalName: "Index_Settings",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Job",

		CanonicalName: "Job",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Job_Kind",

		CanonicalName: "Job_Kind",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Observation",

		CanonicalName: "Observation",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Options",

		CanonicalName: "Options",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Owner",

		CanonicalName: "Owner",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Record",

		CanonicalName: "Record",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Record_Kind",

		CanonicalName: "Record_Kind",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Report",

		CanonicalName: "Report",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Snapshot",

		CanonicalName: "Snapshot",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Stop_Reply",

		CanonicalName: "Stop_Reply",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Timers",

		CanonicalName: "Timers",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Watcher_Slot",

		CanonicalName: "Watcher_Slot",

		OldPath: P110,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::FileIndexer::FileIndexer::Struct",

		CanonicalName: "FileIndexerFileIndexer",

		OldPath: P111,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::IndexResult::Statistics::Struct",

		CanonicalName: "IndexResultStatistics",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::IndexResult::Struct",

		CanonicalName: "IndexingIndexResult",

		OldPath: P112,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::Struct",

		CanonicalName: "SymbolSymbolStatistics",

		OldPath: P113,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Matches::DirectoryStatistics::Struct",

		CanonicalName: "MatchesDirectoryStatistics",

		OldPath: P114,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Scan::ScanDirectoryResult::Struct",

		CanonicalName: "ScanScanDirectoryResult",

		OldPath: P115,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Scan::Verdict::Enum",

		CanonicalName: "ScanVerdictEnum",

		OldPath: P116,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::FileIndex::Struct",

		CanonicalName: "ContractFileIndex",

		OldPath: P117,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::FileMetadata::Struct",

		CanonicalName: "ContractFileMetadata",

		OldPath: P118,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolInfo::Struct",

		CanonicalName: "ContractSymbolInfo",

		OldPath: P119,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolKind::Enum",

		CanonicalName: "ContractSymbolKind",

		OldPath: P120,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolLocation::Struct",

		CanonicalName: "ContractSymbolLocation",

		OldPath: P121,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct",

		CanonicalName: "MaxPaginatedSearchResults",

		OldPath: P122,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchMatch::Struct",

		CanonicalName: "MaxSearchMatch",

		OldPath: P123,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchMode::Enum",

		CanonicalName: "MaxSearchMode",

		OldPath: P124,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchQuery::Struct",

		CanonicalName: "MaxSearchQuery",

		OldPath: P125,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchResult::Struct",

		CanonicalName: "MaxSearchResult",

		OldPath: P126,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Update::UpdateBatchResult::Struct",

		CanonicalName: "UpdateUpdateBatchResult",

		OldPath: P127,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Watcher::RepairResult::Struct",

		CanonicalName: "WatcherRepairResult",

		OldPath: P128,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Watcher::WatcherEventResult::Struct",

		CanonicalName: "WatcherWatcherEventResult",

		OldPath: P129,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::DebouncedEventHandler::Struct",

		CanonicalName: "HandleDebouncedEventHandler",

		OldPath: P130,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::FileChangeInfo::Struct",

		CanonicalName: "HandleFileChangeInfo",

		OldPath: P131,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::FileChangeType::Enum",

		CanonicalName: "HandleFileChangeType",

		OldPath: P132,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::ProcessedChangeResult::Enum",

		CanonicalName: "HandleProcessedChangeResult",

		OldPath: P133,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Indexing::Watch::Processed::ProcessedChange::Struct",

		CanonicalName: "ProcessedProcessedChange",

		OldPath: P134,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::AirError",

		CanonicalName: "AirError",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Result",

		CanonicalName: "Result",

		OldPath: P135,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::ContextLogger::Context::ContextLogger::Struct",

		CanonicalName: "ContextContextLogger",

		OldPath: P136,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::ContextLogger::Context::RotatingFileWriter::Struct",

		CanonicalName: "ContextRotatingFileWriter",

		OldPath: P137,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::LogContext::LogContext::Struct",

		CanonicalName: "LogContextLogContext",

		OldPath: P138,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::LogManager::Struct",

		CanonicalName: "LoggingLogManager",

		OldPath: P139,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::LogRotationConfig::LogRotation::Enum",

		CanonicalName: "LogRotationConfigurationLogRotation",

		OldPath: P140,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::LogRotationConfig::LogRotationConfig::Struct",

		CanonicalName: "LogRotationConfiguration",

		OldPath: P141,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::SensitiveDataConfig::Struct",

		CanonicalName: "SensitiveDataConfiguration",

		OldPath: P142,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::SensitiveDataFilter::Struct",

		CanonicalName: "LoggingSensitiveDataFilter",

		OldPath: P143,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Logging::StructuredLogEntry::Struct",

		CanonicalName: "LoggingStructuredLogEntry",

		OldPath: P144,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Metrics::AggregationValidator::Struct",

		CanonicalName: "MetricsAggregationValidator",

		OldPath: P145,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Metrics::MetricGuard::Struct",

		CanonicalName: "MetricsMetricGuard",

		OldPath: P146,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Metrics::MetricsCollector::Struct",

		CanonicalName: "MetricsMetricsCollector",

		OldPath: P147,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Metrics::MetricsData::Struct",

		CanonicalName: "MetricsMetricsData",

		OldPath: P148,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::Plugin::Trait",

		CanonicalName: "ContractPlugin",

		OldPath: P149,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginCapability::Struct",

		CanonicalName: "ContractPluginCapability",

		OldPath: P150,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginDependency::Struct",

		CanonicalName: "ContractPluginDependency",

		OldPath: P151,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginHooks::Trait",

		CanonicalName: "ContractPluginHooks",

		OldPath: P152,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginManifest::Struct",

		CanonicalName: "ContractPluginManifest",

		OldPath: P153,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginMetadata::Struct",

		CanonicalName: "ContractPluginMetadata",

		OldPath: P154,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Contract::PluginPermission::Enum",

		CanonicalName: "ContractPluginPermission",

		OldPath: P155,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginDiscoveryResult::Struct",

		CanonicalName: "ModelPluginDiscoveryResult",

		OldPath: P156,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginInfo::Struct",

		CanonicalName: "ModelPluginInfo",

		OldPath: P157,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginMessage::Struct",

		CanonicalName: "ModelPluginMessage",

		OldPath: P158,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginRegistry::Struct",

		CanonicalName: "ModelPluginRegistry",

		OldPath: P159,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginState::Enum",

		CanonicalName: "ModelPluginState",

		OldPath: P160,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Model::PluginValidationResult::Enum",

		CanonicalName: "ModelPluginValidationResult",

		OldPath: P161,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::APIVersion::APIVersion::Struct",

		CanonicalName: "APIVersionAPIVersion",

		OldPath: P162,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::APIVersion::APIVersionManager::Struct",

		CanonicalName: "APIVersionAPIVersionManager",

		OldPath: P163,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEvent::Enum",

		CanonicalName: "EventBusPluginEvent",

		OldPath: P164,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEventBus::Struct",

		CanonicalName: "EventBusPluginEventBus",

		OldPath: P165,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEventHandler::Trait",

		CanonicalName: "EventBusPluginEventHandler",

		OldPath: P166,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct",

		CanonicalName: "PluginLoaderLoadedPlugin",

		OldPath: P167,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::MainKind::Enum",

		CanonicalName: "PluginLoaderMainKind",

		OldPath: P168,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::PluginLoader::Struct",

		CanonicalName: "PluginLoaderPluginLoader",

		OldPath: P169,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginManager::Struct",

		CanonicalName: "RuntimePluginManager",

		OldPath: P170,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard",

		CanonicalName: "Guard",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard#2",

		CanonicalName: "Guard",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard#3",

		CanonicalName: "Guard",

		OldPath: P171,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Policy::WindowsLimits::Struct",

		CanonicalName: "PolicyWindowsLimits",

		OldPath: P172,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Unix::Struct",

		CanonicalName: "PluginSandboxUnix",

		OldPath: P173,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Unsupported::Struct",

		CanonicalName: "PluginSandboxUnsupported",

		OldPath: P174,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::BasicLimitInformation",

		CanonicalName: "BasicLimitInformation",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::CPURateControlInformation",

		CanonicalName: "CPURateControlInformation",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::ExtendedLimitInformation",

		CanonicalName: "ExtendedLimitInformation",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::IOCounters",

		CanonicalName: "IOCounters",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::Struct",

		CanonicalName: "PluginSandboxWindows",

		OldPath: P175,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandboxConfig::Struct",

		CanonicalName: "PluginSandboxConfiguration",

		OldPath: P176,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandboxManager::Struct",

		CanonicalName: "RuntimePluginSandboxManager",

		OldPath: P177,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Test::Test::PeerPlugin",

		CanonicalName: "PeerPlugin",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Plugins::Test::Test::TestPlugin",

		CanonicalName: "TestPlugin",

		OldPath: P178,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::BulkheadConfig::Struct",

		CanonicalName: "BulkheadConfiguration",

		OldPath: P179,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::BulkheadExecutor::Struct",

		CanonicalName: "ResilienceBulkheadExecutor",

		OldPath: P180,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::BulkheadStatistics::Struct",

		CanonicalName: "ResilienceBulkheadStatistics",

		OldPath: P181,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitBreaker::Struct",

		CanonicalName: "ResilienceCircuitBreaker",

		OldPath: P182,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitBreakerConfig::Struct",

		CanonicalName: "CircuitBreakerConfiguration",

		OldPath: P183,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitEvent::Struct",

		CanonicalName: "ResilienceCircuitEvent",

		OldPath: P184,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitState::Enum",

		CanonicalName: "ResilienceCircuitState",

		OldPath: P185,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitStatistics::Struct",

		CanonicalName: "ResilienceCircuitStatistics",

		OldPath: P186,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::CircuitStatistics::ImplDeserialize::CircuitStatisticsVisitor",

		CanonicalName: "CircuitStatisticsVisitor",

		OldPath: P187,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::ResilienceOrchestrator::Struct",

		CanonicalName: "ResilienceResilienceOrchestrator",

		OldPath: P188,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Retry::ErrorClass::Enum",

		CanonicalName: "RetryErrorClass",

		OldPath: P189,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Retry::RetryBudget::Struct",

		CanonicalName: "RetryRetryBudget",

		OldPath: P190,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Retry::RetryEvent::Struct",

		CanonicalName: "RetryRetryEvent",

		OldPath: P191,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Retry::RetryManager::Struct",

		CanonicalName: "RetryRetryManager",

		OldPath: P192,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Retry::RetryPolicy::Struct",

		CanonicalName: "RetryRetryPolicy",

		OldPath: P193,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Resilience::Timeout::Struct",

		CanonicalName: "ResilienceTimeout",

		OldPath: P194,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::ChecksumVerifier::Struct",

		CanonicalName: "SecurityChecksumVerifier",

		OldPath: P195,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::RateLimitConfig::Struct",

		CanonicalName: "RateLimitConfiguration",

		OldPath: P196,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::RateLimitStatus::Struct",

		CanonicalName: "SecurityRateLimitStatus",

		OldPath: P197,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::RateLimiter::RateLimiterStruct::Struct",

		CanonicalName: "RateLimiterRateLimiterStruct",

		OldPath: P198,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecureBytes::Struct",

		CanonicalName: "SecuritySecureBytes",

		OldPath: P199,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecureStorage::EncryptedCredential::Struct",

		CanonicalName: "SecureStorageEncryptedCredential",

		OldPath: P200,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecureStorage::KeyRotationResult::Struct",

		CanonicalName: "SecureStorageKeyRotationResult",

		OldPath: P201,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecureStorage::SecureStorageStruct::Struct",

		CanonicalName: "SecureStorageSecureStorageStruct",

		OldPath: P202,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecurityAuditor::Struct",

		CanonicalName: "SecuritySecurityAuditor",

		OldPath: P203,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecurityEvent::Struct",

		CanonicalName: "SecuritySecurityEvent",

		OldPath: P204,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecurityEventType::Enum",

		CanonicalName: "SecuritySecurityEventType",

		OldPath: P205,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::SecuritySeverity::Enum",

		CanonicalName: "SecuritySecuritySeverity",

		OldPath: P206,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Security::TokenBucket::Struct",

		CanonicalName: "SecurityTokenBucket",

		OldPath: P207,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::PropagationContext::PropagationContext::Struct",

		CanonicalName: "PropagationContextPropagationContext",

		OldPath: P208,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::SamplingConfig::Struct",

		CanonicalName: "SamplingConfiguration",

		OldPath: P209,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::SpanEvent::Struct",

		CanonicalName: "TracingSpanEvent",

		OldPath: P210,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::SpanStatus::Enum",

		CanonicalName: "TracingSpanStatus",

		OldPath: P211,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::TraceGenerator::Struct",

		CanonicalName: "TracingTraceGenerator",

		OldPath: P212,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::TraceMetadata::Struct",

		CanonicalName: "TracingTraceMetadata",

		OldPath: P213,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::TraceSpan::Struct",

		CanonicalName: "TracingTraceSpan",

		OldPath: P214,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::TraceStatistics::Struct",

		CanonicalName: "TracingTraceStatistics",

		OldPath: P215,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Tracing::TraceStatus::Enum",

		CanonicalName: "TracingTraceStatus",

		OldPath: P216,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Checksum::ChecksumUtil::VerifyOutcome::Enum",

		CanonicalName: "ChecksumUtilVerifyOutcome",

		OldPath: P217,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::PackageFormat::PackageFormat",

		CanonicalName: "PackageFormat",

		OldPath: P218,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::PlatformConfig::PlatformConfiguration",

		CanonicalName: "PlatformConfiguration",

		OldPath: P219,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::PlatformMetadata::Struct",

		CanonicalName: "ContractPlatformMetadata",

		OldPath: P220,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::UpdateChannel::Enum",

		CanonicalName: "ContractUpdateChannel",

		OldPath: P221,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::UpdateInfo::Struct",

		CanonicalName: "ContractUpdateInfoRow",

		OldPath: P222,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::UpdateStatus::Struct",

		CanonicalName: "ContractUpdateStatus",

		OldPath: P223,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Contract::UpdateTelemetry::Struct",

		CanonicalName: "ContractUpdateTelemetry",

		OldPath: P224,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Lifecycle::DownloadSession::DownloadSession",

		CanonicalName: "DownloadSession",

		OldPath: P225,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Lifecycle::InstallationStatus::Enum",

		CanonicalName: "LifecycleInstallationStatus",

		OldPath: P226,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Lifecycle::RollbackHistory::Struct",

		CanonicalName: "LifecycleRollbackHistory",

		OldPath: P227,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Lifecycle::RollbackState::Struct",

		CanonicalName: "LifecycleRollbackState",

		OldPath: P228,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Updates::Manager::UpdateManager::Struct",

		CanonicalName: "ManagerUpdateManager",

		OldPath: P229,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Vine::Error::AirCompat::Struct",

		CanonicalName: "ErrorAirCompat",

		OldPath: P230,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Vine::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		OldPath: P231,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Vine::Server::AirVinegRPCService::Struct",

		CanonicalName: "ServerAirVinegRPCService",

		OldPath: P232,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Air::Vine::Server::ConnectionMetadata::Struct",

		CanonicalName: "ServerConnectionMetadata",

		OldPath: P233,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::AssetMemoryMap::CacheStat::AssetCacheStat",

		CanonicalName: "AssetCacheStat",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::AssetMemoryMap::CacheStat::Struct",

		CanonicalName: "AssetMemoryMapCacheStat",

		OldPath: P234,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::AssetMemoryMap::Entry::Struct",

		CanonicalName: "AssetMemoryMapEntryRow",

		OldPath: P235,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P236,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::PathCanon::Cache::Failure::Struct",

		CanonicalName: "CacheFailure",

		OldPath: P237,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::PathCanon::CacheStat::PathCacheStat",

		CanonicalName: "PathCacheStat",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::PathCanon::CacheStat::Struct",

		CanonicalName: "PathCanonCacheStatRow",

		OldPath: P238,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::Test::Support::BudgetEnv::Struct",

		CanonicalName: "BudgetEnvironment",

		OldPath: P239,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Cache::Test::Support::Temp::Struct",

		CanonicalName: "SupportTemp",

		OldPath: P240,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P241,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Queue::Prioritized::Trait",

		CanonicalName: "QueuePrioritized",

		OldPath: P242,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Queue::Priority::Enum",

		CanonicalName: "QueuePriorityEnum",

		OldPath: P243,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Struct",

		CanonicalName: "QueueStealingQueue",

		OldPath: P244,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Context::Struct",

		CanonicalName: "StealingQueueContextRow",

		OldPath: P245,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Share::Struct",

		CanonicalName: "StealingQueueShare",

		OldPath: P246,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Scheduler::Struct",

		CanonicalName: "EchoScheduler",

		OldPath: P247,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Scheduler::Builder::Struct",

		CanonicalName: "SchedulerBuilder",

		OldPath: P248,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Scheduler::Concurrency::Enum",

		CanonicalName: "SchedulerConcurrency",

		OldPath: P249,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Scheduler::Worker::Struct",

		CanonicalName: "SchedulerWorker",

		OldPath: P250,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Scheduler::Worker::Guarded::Struct",

		CanonicalName: "WorkerGuarded",

		OldPath: P251,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Task::Struct",

		CanonicalName: "EchoTaskRow",

		OldPath: P252,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Task::Operation::Type",

		CanonicalName: "TaskOperationType",

		OldPath: P253,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Echo::Task::Priority::Enum",

		CanonicalName: "TaskPriorityEnum",

		OldPath: P254,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::CLI::Root::Struct",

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
		ID: "Exchange::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P256,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Capability_Row::CapabilityRow",

		CanonicalName: "CapabilityRow",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Capability_Row::Struct",

		CanonicalName: "ModelCapability_Row",

		OldPath: P257,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Counts::Struct",

		CanonicalName: "ModelCountsRowType",

		OldPath: P258,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Custom_Row::CustomRow",

		CanonicalName: "CustomRow",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Custom_Row::Struct",

		CanonicalName: "ModelCustom_Row",

		OldPath: P259,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Element_Row::ElementRow",

		CanonicalName: "ElementRow",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Element_Row::Struct",

		CanonicalName: "ModelElement_Row",

		OldPath: P260,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Summary::CatalogSummary",

		CanonicalName: "CatalogSummary",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Catalog::Model::Summary::Struct",

		CanonicalName: "ModelSummaryRowType",

		OldPath: P261,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Atlas::Atlas_Check::AtlasCheckRow",

		CanonicalName: "AtlasCheckRow",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Atlas::Atlas_Check::Struct",

		CanonicalName: "AtlasAtlas_Check",

		OldPath: P262,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Compatibility::Compatibility_Check::CompatibilityCheckRow",

		CanonicalName: "CompatibilityCheckRow",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Compatibility::Compatibility_Check::Struct",

		CanonicalName: "CompatibilityCompatibility_Check",

		OldPath: P263,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Conformance::Conformance_Check::ConformanceCheckRow",

		CanonicalName: "ConformanceCheckRow",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Checks::Conformance::Conformance_Check::Struct",

		CanonicalName: "ConformanceConformance_Check",

		OldPath: P264,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Declaration::DeclarationRow",

		CanonicalName: "DeclarationRow",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Declaration::Struct",

		CanonicalName: "ContractDeclaration",

		OldPath: P265,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Material::MaterialRow",

		CanonicalName: "MaterialRow",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Material::Struct",

		CanonicalName: "ContractMaterial",

		OldPath: P266,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Payload::PayloadRow",

		CanonicalName: "PayloadRow",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Contract::Payload::Struct",

		CanonicalName: "ContractPayload",

		OldPath: P267,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Declare::Raw::Struct",

		CanonicalName: "DeclareRaw",

		OldPath: P268,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Dialects::CustomDialect::CustomDialectRow",

		CanonicalName: "CustomDialectRow",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Dialects::CustomDialect::Struct",

		CanonicalName: "DialectsCustomDialect",

		OldPath: P269,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Counts::Struct",

		CanonicalName: "ModelCountsRowType",

		OldPath: P270,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Generator_Row::GeneratorRow",

		CanonicalName: "GeneratorRow",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Generator_Row::Struct",

		CanonicalName: "ModelGenerator_Row",

		OldPath: P271,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Owner_Row::OwnerRow",

		CanonicalName: "OwnerRow",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Owner_Row::Struct",

		CanonicalName: "ModelOwner_Row",

		OldPath: P272,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Summary::GenerationSummary",

		CanonicalName: "GenerationSummary",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Model::Summary::Struct",

		CanonicalName: "ModelSummaryRowType",

		OldPath: P273,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Rows::Document",

		CanonicalName: "Document",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Rows::Generator",

		CanonicalName: "Generator",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Generation::Rows::Owner",

		CanonicalName: "Owner",

		OldPath: P274,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Recurse::Reading::ReadingRow",

		CanonicalName: "ReadingRow",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Recurse::Reading::Struct",

		CanonicalName: "RecurseReading",

		OldPath: P275,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Resolve::Link::LinkRow",

		CanonicalName: "LinkRow",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Resolve::Link::Struct",

		CanonicalName: "ResolveLinkRow",

		OldPath: P276,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Resolve::Resolution::ResolutionRow",

		CanonicalName: "ResolutionRow",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Exchange::Resolve::Resolution::Struct",

		CanonicalName: "ResolveResolution",

		OldPath: P277,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Test::TestJSONUtils::TestValue",

		CanonicalName: "TestValue",

		OldPath: P278,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItem::Struct",

		CanonicalName: "CompletionCompletionItem",

		OldPath: P279,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemDocumentation::Enum",

		CanonicalName: "CompletionCompletionItemDocumentation",

		OldPath: P280,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemDocumentationValue::Struct",

		CanonicalName: "CompletionCompletionItemDocumentationValue",

		OldPath: P281,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemKind::Enum",

		CanonicalName: "CompletionCompletionItemKind",

		OldPath: P282,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::Diagnostic::Struct",

		CanonicalName: "DiagnosticDiagnostic",

		OldPath: P283,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticCode::Enum",

		CanonicalName: "DiagnosticDiagnosticCode",

		OldPath: P284,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticRelatedInformation::Struct",

		CanonicalName: "DiagnosticDiagnosticRelatedInformation",

		OldPath: P285,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticSeverity::Enum",

		CanonicalName: "DiagnosticDiagnosticSeverity",

		OldPath: P286,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticTag::Enum",

		CanonicalName: "DiagnosticDiagnosticTag",

		OldPath: P287,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Document::PartialResultParams::Struct",

		CanonicalName: "DocumentPartialResultParams",

		OldPath: P288,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Document::TextDocumentIdentifier::Struct",

		CanonicalName: "DocumentTextDocumentIdentifier",

		OldPath: P289,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Document::TextDocumentItem::Struct",

		CanonicalName: "DocumentTextDocumentItem",

		OldPath: P290,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Document::VersionedTextDocumentIdentifier::Struct",

		CanonicalName: "DocumentVersionedTextDocumentIdentifier",

		OldPath: P291,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Document::WorkDoneProgressParams::Struct",

		CanonicalName: "DocumentWorkDoneProgressParams",

		OldPath: P292,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::File::CreateFileOptions::Struct",

		CanonicalName: "FileCreateFileOptions",

		OldPath: P293,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::File::CreateFileParams::Struct",

		CanonicalName: "FileCreateFileParams",

		OldPath: P294,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::File::FileCreate::Struct",

		CanonicalName: "FileFileCreate",

		OldPath: P295,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Geometry::Location::Struct",

		CanonicalName: "GeometryLocation",

		OldPath: P296,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Geometry::Position::Struct",

		CanonicalName: "GeometryPosition",

		OldPath: P297,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Geometry::Range::Struct",

		CanonicalName: "GeometryRange",

		OldPath: P298,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Geometry::TextEdit::Struct",

		CanonicalName: "GeometryTextEdit",

		OldPath: P299,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::Types::Geometry::WorkspaceEdit::Struct",

		CanonicalName: "GeometryWorkspaceEdit",

		OldPath: P300,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Struct",

		CanonicalName: "CommandSurfaceCommandNamespace",

		OldPath: P301,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct",

		CanonicalName: "ContractCommandRow",

		OldPath: P302,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Contract::CommandCallback::Type",

		CanonicalName: "ContractCommandCallback",

		OldPath: P303,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::DebugNamespace::Struct",

		CanonicalName: "CommandSurfaceDebugNamespace",

		OldPath: P304,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::DiagnosticCollection::Struct",

		CanonicalName: "CommandSurfaceDiagnosticCollection",

		OldPath: P305,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::L10nNamespace::Struct",

		CanonicalName: "CommandSurfaceL10nNamespace",

		OldPath: P306,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::TestingNamespace::Struct",

		CanonicalName: "CommandSurfaceTestingNamespace",

		OldPath: P307,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::Contract::Disposable::Struct",

		CanonicalName: "ContractDisposable",

		OldPath: P308,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::Contract::DocumentFilter::Struct",

		CanonicalName: "ContractDocumentFilter",

		OldPath: P309,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::Contract::DocumentSelector::Type",

		CanonicalName: "ContractDocumentSelector",

		OldPath: P310,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::Contract::ProviderStore::Struct",

		CanonicalName: "ContractProviderStore",

		OldPath: P311,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::AuthenticationNamespace::Struct",

		CanonicalName: "ExtensionSurfaceAuthenticationNamespace",

		OldPath: P312,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::Environment::Struct",

		CanonicalName: "ExtensionSurfaceEnvironment",

		OldPath: P313,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::Extension::Struct",

		CanonicalName: "ExtensionSurfaceExtension",

		OldPath: P314,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::ExtensionNamespace::Struct",

		CanonicalName: "ExtensionSurfaceExtensionNamespace",

		OldPath: P315,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::VSCodeAPI::Struct",

		CanonicalName: "ExtensionSurfaceVSCodeAPI",

		OldPath: P316,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CommentsNamespace::Struct",

		CanonicalName: "LanguageSurfaceCommentsNamespace",

		OldPath: P317,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionContext::Struct",

		CanonicalName: "CompletionItemProviderCompletionContext",

		OldPath: P318,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionItemProvider::Trait",

		CanonicalName: "CompletionItemProviderCompletionItemProvider",

		OldPath: P319,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionTriggerKind::Enum",

		CanonicalName: "CompletionItemProviderCompletionTriggerKind",

		OldPath: P320,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::LanguageNamespace::Struct",

		CanonicalName: "LanguageSurfaceLanguageNamespace",

		OldPath: P321,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::LmNamespace::Struct",

		CanonicalName: "LanguageSurfaceLmNamespace",

		OldPath: P322,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::SCMNamespace::Struct",

		CanonicalName: "LanguageSurfaceSCMNamespace",

		OldPath: P323,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::ChatNamespace::Struct",

		CanonicalName: "WindowSurfaceChatNamespace",

		OldPath: P324,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::OutputChannel::Struct",

		CanonicalName: "WindowSurfaceOutputChannel",

		OldPath: P325,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::TerminalNamespace::Struct",

		CanonicalName: "WindowSurfaceTerminalNamespace",

		OldPath: P326,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::WebviewNamespace::Struct",

		CanonicalName: "WindowSurfaceWebviewNamespace",

		OldPath: P327,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::Window::Struct",

		CanonicalName: "WindowSurfaceWindow",

		OldPath: P328,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::NotebooksNamespace::Struct",

		CanonicalName: "WorkspaceSurfaceNotebooksNamespace",

		OldPath: P329,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::TasksNamespace::Struct",

		CanonicalName: "WorkspaceSurfaceTasksNamespace",

		OldPath: P330,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::Workspace::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspace",

		OldPath: P331,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolder",

		OldPath: P332,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspaceConfiguration",

		OldPath: P333,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceFS::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspaceFS",

		OldPath: P334,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceFS::FileStat::Struct",

		CanonicalName: "WorkspaceFSFileStat",

		OldPath: P335,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::BinaryConfig::BinaryConfigurationRow",

		CanonicalName: "BinaryConfigurationRow",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::BinaryConfig::Struct",

		CanonicalName: "BinaryConfiguration",

		OldPath: P336,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::RuntimeBuild::Struct",

		CanonicalName: "BuildRuntimeBuild",

		OldPath: P337,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Struct",

		CanonicalName: "BuildServiceRegister",

		OldPath: P338,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::HeartbeatHandle::Struct",

		CanonicalName: "ContractHeartbeatHandle",

		OldPath: P339,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::HeartbeatHandle::Test::Test::FlagOnDrop",

		CanonicalName: "FlagOnDrop",

		OldPath: P340,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceRegistration::Struct",

		CanonicalName: "ContractServiceRegistration",

		OldPath: P341,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceRegistrationResult::Struct",

		CanonicalName: "ContractServiceRegistrationResult",

		OldPath: P342,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceType::Enum",

		CanonicalName: "ContractServiceType",

		OldPath: P343,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::CLIArgs::Struct",

		CanonicalName: "CLIArgument",

		OldPath: P344,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Struct",

		CanonicalName: "MainEntryRow",

		OldPath: P345,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::BuildResult::Struct",

		CanonicalName: "ContractBuildResult",

		OldPath: P346,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::ExtensionInfo::Struct",

		CanonicalName: "ContractExtensionInfoRow",

		OldPath: P347,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::ValidationResult::Struct",

		CanonicalName: "ContractValidationResult",

		OldPath: P348,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Binary::Main::MainResult::Type",

		CanonicalName: "MainMainResult",

		OldPath: P349,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P350,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P351,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P352,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::CLI::Verb::Common::Struct",

		CanonicalName: "VerbCommon",

		OldPath: P353,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Error::GroveError::Enum",

		CanonicalName: "ErrorGroveErrorEnum",

		OldPath: P354,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Error::GroveResult::Type",

		CanonicalName: "ErrorGroveResultType",

		OldPath: P355,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Error::ResultExt::Trait",

		CanonicalName: "ErrorResultExt",

		OldPath: P356,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Result::Type",

		CanonicalName: "CommonResultType",

		OldPath: P357,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Error::GroveError::Enum",

		CanonicalName: "ErrorGroveErrorEnumType",

		OldPath: P358,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Error::GroveResult::Type",

		CanonicalName: "ErrorGroveResultTypeType",

		OldPath: P359,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Extension::ExtensionContext::Trait",

		CanonicalName: "ExtensionExtensionContext",

		OldPath: P360,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Extension::ExtensionMetadata::Trait",

		CanonicalName: "ExtensionExtensionMetadata",

		OldPath: P361,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Identifiable::Trait",

		CanonicalName: "IdentityIdentifiable",

		OldPath: P362,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Named::Trait",

		CanonicalName: "IdentityNamed",

		OldPath: P363,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Versioned::Trait",

		CanonicalName: "IdentityVersioned",

		OldPath: P364,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Configurable::Trait",

		CanonicalName: "LifecycleConfigurable",

		OldPath: P365,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::ContextClone::Trait",

		CanonicalName: "LifecycleContextClone",

		OldPath: P366,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Disposable::Trait",

		CanonicalName: "LifecycleDisposableTrait",

		OldPath: P367,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Observable::Trait",

		CanonicalName: "LifecycleObservable",

		OldPath: P368,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Resettable::Trait",

		CanonicalName: "LifecycleResettable",

		OldPath: P369,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Stateful::Trait",

		CanonicalName: "LifecycleStateful",

		OldPath: P370,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Validatable::Trait",

		CanonicalName: "LifecycleValidatable",

		OldPath: P371,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Operation::Retryable::Trait",

		CanonicalName: "OperationRetryable",

		OldPath: P372,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Operation::RetryableTrait::Struct",

		CanonicalName: "OperationRetryableTrait",

		OldPath: P373,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Operation::Serializable::Trait",

		CanonicalName: "OperationSerializable",

		OldPath: P374,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Common::Traits::Test::Test::TestStruct",

		CanonicalName: "TestStruct",

		OldPath: P375,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Configuration::Config::Struct",

		CanonicalName: "ConfigurationConfiguration",

		OldPath: P376,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Struct",

		CanonicalName: "ExtensionExtensionHost",

		OldPath: P377,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Contract::HostState::Enum",

		CanonicalName: "ContractHostState",

		OldPath: P378,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Contract::HostStats::Struct",

		CanonicalName: "ContractHostStats",

		OldPath: P379,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Struct",

		CanonicalName: "ExtensionExtensionManager",

		OldPath: P380,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionInfo::Struct",

		CanonicalName: "ContractExtensionInfoRowType",

		OldPath: P381,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionState::Enum",

		CanonicalName: "ContractExtensionState",

		OldPath: P382,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionStats::Struct",

		CanonicalName: "ContractExtensionStats",

		OldPath: P383,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionType::Enum",

		CanonicalName: "ContractExtensionType",

		OldPath: P384,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::APIBridgeImpl::Struct",

		CanonicalName: "APIBridgeAPIBridgeImpl",

		OldPath: P385,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICall::Struct",

		CanonicalName: "ContractAPICall",

		OldPath: P386,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICallRequest::Struct",

		CanonicalName: "ContractAPICallRequest",

		OldPath: P387,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICallResponse::Struct",

		CanonicalName: "ContractAPICallResponse",

		OldPath: P388,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIHandler::Type",

		CanonicalName: "ContractAPIHandler",

		OldPath: P389,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIMethodInfo::Struct",

		CanonicalName: "ContractAPIMethodInfo",

		OldPath: P390,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIStats::Struct",

		CanonicalName: "ContractAPIStats",

		OldPath: P391,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::APIContext::Struct",

		CanonicalName: "SessionAPIContext",

		OldPath: P392,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::BridgeHandle::Struct",

		CanonicalName: "SessionBridgeHandle",

		OldPath: P393,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::EmptyCompletionProvider::Struct",

		CanonicalName: "SessionEmptyCompletionProvider",

		OldPath: P394,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::Selection::Struct",

		CanonicalName: "SessionSelection",

		OldPath: P395,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Contract::ActivationError::Enum",

		CanonicalName: "ContractActivationError",

		OldPath: P396,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Contract::Result::ActivationResult",

		CanonicalName: "ActivationResult",

		OldPath: P397,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationContext::Struct",

		CanonicalName: "EngineActivationContext",

		OldPath: P398,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationEngine::Struct",

		CanonicalName: "EngineActivationEngine",

		OldPath: P399,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationHandler::ActivationHandler",

		CanonicalName: "ActivationHandler",

		OldPath: P400,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::WildMatch::Struct",

		CanonicalName: "EngineWildMatch",

		OldPath: P401,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationEvent::Enum",

		CanonicalName: "EventActivationEvent",

		OldPath: P402,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationRecord::Struct",

		CanonicalName: "EventActivationRecord",

		OldPath: P403,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationReport::Struct",

		CanonicalName: "EventActivationReport",

		OldPath: P404,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationReport::Failure::Struct",

		CanonicalName: "ActivationReportFailure",

		OldPath: P405,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEvent::Enum",

		CanonicalName: "EventLifecycleEvent",

		OldPath: P406,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEventHandler::LifecycleEventHandler",

		CanonicalName: "LifecycleEventHandler",

		OldPath: P407,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEventRecord::Struct",

		CanonicalName: "EventLifecycleEventRecord",

		OldPath: P408,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Struct",

		CanonicalName: "StateLifecycleManager",

		OldPath: P409,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleCallback::Type",

		CanonicalName: "ContractLifecycleCallback",

		OldPath: P410,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleHandlerInfo::Struct",

		CanonicalName: "ContractLifecycleHandlerInfo",

		OldPath: P411,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleState::Enum",

		CanonicalName: "StateLifecycleState",

		OldPath: P412,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Server::HostService",

		CanonicalName: "HostService",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Server::LoadedModule",

		CanonicalName: "LoadedModule",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Server::Struct",

		CanonicalName: "HostServer",

		OldPath: P413,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Host::Server::Methods::Events::EventStream",

		CanonicalName: "EventStream",

		OldPath: P414,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Metadata::Struct",

		CanonicalName: "GroveMetadata",

		OldPath: P415,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::MessageType::Enum",

		CanonicalName: "ProtocolMessageType",

		OldPath: P416,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::ProtocolConfig::Struct",

		CanonicalName: "ProtocolConfiguration",

		OldPath: P417,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::ProtocolError::Enum",

		CanonicalName: "ProtocolProtocolError",

		OldPath: P418,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::ConnectionMetrics::Struct",

		CanonicalName: "SpineConnectionConnectionMetrics",

		OldPath: P419,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::ConnectionState::Enum",

		CanonicalName: "SpineConnectionConnectionState",

		OldPath: P420,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::HeartbeatConfig::Struct",

		CanonicalName: "HeartbeatConfiguration",

		OldPath: P421,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::SpineConnectionImpl::Struct",

		CanonicalName: "SpineConnectionSpineConnectionImpl",

		OldPath: P422,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Struct",

		CanonicalName: "ServicesConfigurationService",

		OldPath: P423,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationScope::Enum",

		CanonicalName: "ContractConfigurationScope",

		OldPath: P424,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationValue::Struct",

		CanonicalName: "ContractConfigurationValue",

		OldPath: P425,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationWatcherCallback::Type",

		CanonicalName: "ContractConfigurationWatcherCallback",

		OldPath: P426,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::Service::Trait",

		CanonicalName: "ServicesService",

		OldPath: P427,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Services::ServiceConfig::Struct",

		CanonicalName: "ServiceConfiguration",

		OldPath: P428,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Struct",

		CanonicalName: "ChannelIPCTransport",

		OldPath: P429,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type",

		CanonicalName: "ContractIPCConnectionTypeType",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type#2",

		CanonicalName: "ContractIPCConnectionTypeType",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type#3",

		CanonicalName: "ContractIPCConnectionTypeType",

		OldPath: P430,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCTransportError::Enum",

		CanonicalName: "ContractIPCTransportError",

		OldPath: P431,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::MistTransport::websocket::MistTransport",

		CanonicalName: "MistTransport",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::MistTransport::websocket::MistTransportError",

		CanonicalName: "MistTransportError",

		OldPath: P432,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Struct",

		CanonicalName: "ChannelWASMTransport",

		OldPath: P433,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::FunctionCallStats::Struct",

		CanonicalName: "ContractFunctionCallStats",

		OldPath: P434,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::ModuleInstance::Struct",

		CanonicalName: "ContractModuleInstance",

		OldPath: P435,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::WASMModuleInfo::Struct",

		CanonicalName: "ContractWASMModuleInfo",

		OldPath: P436,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::WASMTransportError::Enum",

		CanonicalName: "ContractWASMTransportError",

		OldPath: P437,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::gRPCTransport::Struct",

		CanonicalName: "ChannelgRPCTransport",

		OldPath: P438,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Channel::gRPCTransport::gRPCTransportError::Enum",

		CanonicalName: "gRPCTransportgRPCTransportError",

		OldPath: P439,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::Request::RequestCorrelationID::CorrelationProbe",

		CanonicalName: "CorrelationProbe",

		OldPath: P440,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::Request::RequestMethod::MethodProbe",

		CanonicalName: "MethodProbe",

		OldPath: P441,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::Transport::Enum",

		CanonicalName: "StrategyTransport",

		OldPath: P442,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportMessage::Struct",

		CanonicalName: "StrategyTransportMessage",

		OldPath: P443,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportState::Enum",

		CanonicalName: "StrategyTransportState",

		OldPath: P444,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportStats::Struct",

		CanonicalName: "StrategyTransportStats",

		OldPath: P445,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportStrategy::Trait",

		CanonicalName: "StrategyTransportStrategy",

		OldPath: P446,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportType::Enum",

		CanonicalName: "StrategyTransportType",

		OldPath: P447,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::Transport::TransportConfig::Struct",

		CanonicalName: "TransportConfiguration",

		OldPath: P448,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::Struct",

		CanonicalName: "BridgeEventDispatcher",

		OldPath: P449,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::EventDispatchResult::Struct",

		CanonicalName: "EventDispatcherEventDispatchResult",

		OldPath: P450,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::Methods::Provider::CallProvider::RequestEnvelope",

		CanonicalName: "RequestEnvelope",

		OldPath: P451,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Struct",

		CanonicalName: "BridgeFunctionExport",

		OldPath: P452,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::ExportConfig::Struct",

		CanonicalName: "ExportConfiguration",

		OldPath: P453,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::FunctionStats::Struct",

		CanonicalName: "ContractFunctionStats",

		OldPath: P454,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::HostFunctionRegistry::Struct",

		CanonicalName: "ContractHostFunctionRegistry",

		OldPath: P455,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::RegisteredHostFunction::Struct",

		CanonicalName: "ContractRegisteredHostFunction",

		OldPath: P456,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::GuestMemory::Contract::GuestMemoryContext::Trait",

		CanonicalName: "ContractGuestMemoryContext",

		OldPath: P457,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::GuestMemory::Store::StoreInstance::Struct",

		CanonicalName: "StoreStoreInstance",

		OldPath: P458,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Struct",

		CanonicalName: "BridgeHostBridge",

		OldPath: P459,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback::Struct",

		CanonicalName: "CallbackAsyncCallback",

		OldPath: P460,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::AsyncHostFunctionCallback::Type",

		CanonicalName: "CallbackAsyncHostFunctionCallback",

		OldPath: P461,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::HostFunctionCallback::Type",

		CanonicalName: "CallbackHostFunctionCallback",

		OldPath: P462,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Error::BridgeError::Enum",

		CanonicalName: "ErrorBridgeError",

		OldPath: P463,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type",

		CanonicalName: "ErrorBridgeResult",

		OldPath: P464,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Function::Struct",

		CanonicalName: "ContractFunction",

		OldPath: P465,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::HostMessage::Struct",

		CanonicalName: "MessageHostMessage",

		OldPath: P466,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::HostResponse::Struct",

		CanonicalName: "MessageHostResponse",

		OldPath: P467,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::WASMMessage::Struct",

		CanonicalName: "MessageWASMMessage",

		OldPath: P468,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::FunctionSignature::Struct",

		CanonicalName: "SignatureFunctionSignature",

		OldPath: P469,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::ParamType::Enum",

		CanonicalName: "SignatureParamType",

		OldPath: P470,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::ReturnType::Enum",

		CanonicalName: "SignatureReturnType",

		OldPath: P471,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Struct",

		CanonicalName: "EngineMemoryManager",

		OldPath: P472,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryAllocation::Struct",

		CanonicalName: "ContractMemoryAllocation",

		OldPath: P473,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryLimits::Struct",

		CanonicalName: "ContractMemoryLimits",

		OldPath: P474,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryStats::Struct",

		CanonicalName: "ContractMemoryStats",

		OldPath: P475,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Struct",

		CanonicalName: "EngineModuleLoader",

		OldPath: P476,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Declaration::ImportDeclaration::Struct",

		CanonicalName: "DeclarationImportDeclaration",

		OldPath: P477,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Declaration::ImportKind::Enum",

		CanonicalName: "DeclarationImportKind",

		OldPath: P478,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::Exports::Struct",

		CanonicalName: "InstanceExports",

		OldPath: P479,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::ModuleInfo::Struct",

		CanonicalName: "InstanceModuleInfo",

		OldPath: P480,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct",

		CanonicalName: "InstanceWASMInstance",

		OldPath: P481,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct",

		CanonicalName: "ModuleCompiledModule",

		OldPath: P482,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum",

		CanonicalName: "ModuleModuleSourceType",

		OldPath: P483,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::WASMModule::Struct",

		CanonicalName: "ModuleWASMModule",

		OldPath: P484,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct",

		CanonicalName: "OptionsModuleLoadOptions",

		OldPath: P485,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Struct",

		CanonicalName: "EngineRuntime",

		OldPath: P486,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::StoreData::Struct",

		CanonicalName: "ContractStoreData",

		OldPath: P487,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WASMConfig::Struct",

		CanonicalName: "WASMConfiguration",

		OldPath: P488,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WasiCapabilities::Struct",

		CanonicalName: "ContractWasiCapabilities",

		OldPath: P489,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WasiPreopenDir::Struct",

		CanonicalName: "WasiPreopenDirectory",

		OldPath: P490,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Grove::WASM::WASMStats::Struct",

		CanonicalName: "WASMWASMStats",

		OldPath: P491,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P492,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Loopback::Struct",

		CanonicalName: "ResolverLoopback",

		OldPath: P493,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Tokio::Struct",

		CanonicalName: "ResolverTokio",

		OldPath: P494,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Tokio::Cache::Entry",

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
		ID: "Mist::Resolver::Tokio::Cache::Table",

		CanonicalName: "Table",

		OldPath: P495,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Tokio::Hosts::Table",

		CanonicalName: "Table",

		OldPath: P496,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Tokio::Reply::Answer",

		CanonicalName: "Answer",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::Resolver::Tokio::Reply::Outcome",

		CanonicalName: "Outcome",

		OldPath: P497,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Client::Struct",

		CanonicalName: "WebSocketClient",

		OldPath: P498,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Error::Enum",

		CanonicalName: "WebSocketErrorEnum",

		OldPath: P499,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Fallback::Type",

		CanonicalName: "WebSocketFallback",

		OldPath: P500,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Handler::Type",

		CanonicalName: "WebSocketHandlerType",

		OldPath: P501,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Pending::Type",

		CanonicalName: "WebSocketPending",

		OldPath: P502,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Registry::Struct",

		CanonicalName: "WebSocketRegistry",

		OldPath: P503,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Mist::WebSocket::Secret::Struct",

		CanonicalName: "WebSocketSecret",

		OldPath: P504,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		OldPath: P505,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Download::Root::Struct",

		CanonicalName: "DownloadRootRow",

		OldPath: P506,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Download::Verb::Enum",

		CanonicalName: "DownloadVerbEnum",

		OldPath: P507,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P508,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Serve::Root::Struct",

		CanonicalName: "ServeRootRow",

		OldPath: P509,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Serve::Verb::Enum",

		CanonicalName: "ServeVerbEnum",

		OldPath: P510,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P511,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Download::Support::Layout::PlatformTarget::Struct",

		CanonicalName: "LayoutPlatformTarget",

		OldPath: P512,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Download::Support::Network::NodeVersionInfo::Struct",

		CanonicalName: "NetworkNodeVersionInfo",

		OldPath: P513,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::ArchiveType::Enum",

		CanonicalName: "TasksArchiveType",

		OldPath: P514,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::DownloadCache::Struct",

		CanonicalName: "TasksDownloadCache",

		OldPath: P515,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::DownloadTask::Struct",

		CanonicalName: "TasksDownloadTask",

		OldPath: P516,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Boundary::Summary::Struct",

		CanonicalName: "BoundarySummaryRow",

		OldPath: P517,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		OldPath: P518,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		OldPath: P519,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::Connection::CheckSideCarHealth::State::Enum",

		CanonicalName: "CheckSideCarHealthStateEnum",

		OldPath: P520,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::Contract::Endpoint::Endpoint::Struct",

		CanonicalName: "EndpointEndpoint",

		OldPath: P521,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::Contract::Endpoint::Scheme::Enum",

		CanonicalName: "EndpointSchemeEnum",

		OldPath: P522,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::Contract::NotificationFrame::Struct",

		CanonicalName: "ContractNotificationFrame",

		OldPath: P523,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::Contract::NotificationFrame::Direction::Enum",

		CanonicalName: "NotificationFrameDirectionEnum",

		OldPath: P524,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::State::Shared::Contract::CocoonClient::Type",

		CanonicalName: "ContractCocoonClient",

		OldPath: P525,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Client::State::Shared::Registry::ConnectionMetadata::Struct",

		CanonicalName: "RegistryConnectionMetadata",

		OldPath: P526,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Error::Classification::Class::Enum",

		CanonicalName: "ClassificationClass",

		OldPath: P527,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Error::Delivery::Enum",

		CanonicalName: "ErrorDelivery",

		OldPath: P528,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		OldPath: P529,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Error::VineError::Enum",

		CanonicalName: "ErrorVineError",

		OldPath: P530,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Host::ApplicationStateAccess::Trait",

		CanonicalName: "HostApplicationStateAccess",

		OldPath: P532,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Host::RendererEmitter::Trait",

		CanonicalName: "HostRendererEmitter",

		OldPath: P534,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Host::VineHost::Trait",

		CanonicalName: "HostVineHost",

		OldPath: P535,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Multiplexer::Multiplexer::Struct",

		CanonicalName: "MultiplexerMultiplexer",

		OldPath: P536,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Multiplexer::Outcome::Enum",

		CanonicalName: "MultiplexerOutcomeEnum",

		OldPath: P537,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Multiplexer::Pending::Struct",

		CanonicalName: "MultiplexerPending",

		OldPath: P538,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Multiplexer::Pending::Lease::Struct",

		CanonicalName: "PendingLease",

		OldPath: P539,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Multiplexer::RequestHandlerFn::Type",

		CanonicalName: "RequestHandlerFunction",

		OldPath: P540,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Enumeration::EnumerationRow",

		CanonicalName: "EnumerationRow",

		OldPath: P541,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Enumeration::Struct",

		CanonicalName: "ContractEnumeration",

		OldPath: P541,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Field::FieldRow",

		CanonicalName: "FieldRow",

		OldPath: P542,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Field::Struct",

		CanonicalName: "ContractField",

		OldPath: P542,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::File::FileRow",

		CanonicalName: "FileRow",

		OldPath: P543,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::File::Struct",

		CanonicalName: "ContractFile",

		OldPath: P543,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Message::MessageRow",

		CanonicalName: "MessageRow",

		OldPath: P544,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Message::Struct",

		CanonicalName: "ContractMessageRow",

		OldPath: P544,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Method::MethodRow",

		CanonicalName: "MethodRow",

		OldPath: P545,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Method::Struct",

		CanonicalName: "ContractMethod",

		OldPath: P545,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Service::ServiceRow",

		CanonicalName: "ServiceRow",

		OldPath: P546,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Contract::Service::Struct",

		CanonicalName: "ContractService",

		OldPath: P546,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Protocol::Decode::Reader::Struct",

		CanonicalName: "DecodeReader",

		OldPath: P547,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::ProtocolService::ProtocolService",

		CanonicalName: "ProtocolService",

		OldPath: P548,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Route::Policy::Struct",

		CanonicalName: "RoutePolicy",

		OldPath: P549,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Route::Record::Struct",

		CanonicalName: "RouteRecordRow",

		OldPath: P550,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Route::TLS::Enum",

		CanonicalName: "RouteTLS",

		OldPath: P551,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Route::Transport::Enum",

		CanonicalName: "RouteTransport",

		OldPath: P552,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::ConnectionLimit::Incoming::Struct",

		CanonicalName: "ConnectionLimitIncoming",

		OldPath: P553,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::ConnectionLimit::LimitedConnection::Struct",

		CanonicalName: "ConnectionLimitLimitedConnection",

		OldPath: P554,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Command::RegisterCommand::Channel::Struct",

		CanonicalName: "RegisterCommandChannelRow",

		OldPath: P555,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Command::RegisterCommand::Channel::Item::Enum",

		CanonicalName: "ChannelItemEnum",

		OldPath: P556,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Channel::Struct",

		CanonicalName: "DecorationTypeLifecycleChannelRow",

		OldPath: P557,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Item::Struct",

		CanonicalName: "DecorationTypeLifecycleItemRow",

		OldPath: P558,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::SetTextEditorDecorations::Channel::Struct",

		CanonicalName: "SetTextEditorDecorationsChannelRow",

		OldPath: P559,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Tests::CountingEmitter",

		CanonicalName: "CountingEmitter",

		OldPath: P560,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Tests::TestEmitter",

		CanonicalName: "TestEmitter",

		OldPath: P560,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Channel::Struct",

		CanonicalName: "OutputChannelCoalesceChannelRow",

		OldPath: P561,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Item::Struct",

		CanonicalName: "OutputChannelCoalesceItemRow",

		OldPath: P562,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Outcome::Enum",

		CanonicalName: "OutputChannelCoalesceOutcomeEnum",

		OldPath: P563,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Progress::ProgressReport::Channel::Struct",

		CanonicalName: "ProgressReportChannelRow",

		OldPath: P564,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Progress::ProgressReport::Item::Struct",

		CanonicalName: "ProgressReportItemRow",

		OldPath: P565,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Collect::Tests::Emitter",

		CanonicalName: "Emitter",

		OldPath: P566,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Policy::Struct",

		CanonicalName: "BatchPolicyRow",

		OldPath: P567,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Reason::Enum",

		CanonicalName: "BatchReason",

		OldPath: P568,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Source::Trait",

		CanonicalName: "BatchSourceTrait",

		OldPath: P569,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Trait,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::Security::SessionInterceptor::Struct",

		CanonicalName: "SecuritySessionInterceptor",

		OldPath: P570,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::SpawnBindTask::ServerHandle::Struct",

		CanonicalName: "SpawnBindTaskServerHandle",

		OldPath: P571,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Server::ValidateSocketAddress::BindScope::Enum",

		CanonicalName: "ValidateSocketAddressBindScope",

		OldPath: P572,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Transfer::Envelope::PayloadKind::Enum",

		CanonicalName: "EnvelopePayloadKind",

		OldPath: P573,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Transfer::Stat::Field::Struct",

		CanonicalName: "StatFieldRow",

		OldPath: P574,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Transfer::TransferError::Enum",

		CanonicalName: "TransferTransferError",

		OldPath: P575,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Integration::CocoonStub::CocoonStub",

		CanonicalName: "CocoonStub",

		OldPath: P576,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Integration::EnvelopeStream::EnvelopeStream",

		CanonicalName: "EnvelopeStream",

		OldPath: P577,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Integration::MountainStub::MountainStub",

		CanonicalName: "MountainStub",

		OldPath: P578,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Integration::RendererStub::RendererStub",

		CanonicalName: "RendererStub",

		OldPath: P579,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Integration::Served::Served",

		CanonicalName: "Served",

		OldPath: P580,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Security::EnvelopeStream::EnvelopeStream",

		CanonicalName: "EnvelopeStream",

		OldPath: P581,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Alias,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "Vine::Test::Security::Stub::Stub",

		CanonicalName: "Stub",

		OldPath: P582,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Test,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::CLI::Bundle::Root::Struct",

		CanonicalName: "BundleRoot",

		OldPath: P583,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::CLI::Bundle::Verb::Enum",

		CanonicalName: "BundleVerb",

		OldPath: P584,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::CLI::Viewer::Root::Struct",

		CanonicalName: "ViewerRoot",

		OldPath: P585,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::CLI::Viewer::Verb::Enum",

		CanonicalName: "ViewerVerb",

		OldPath: P586,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Enum,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::AttrRow",

		CanonicalName: "AttrRow",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::CardCommand",

		CanonicalName: "CardCommand",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::CommandDetail",

		CanonicalName: "CommandDetail",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::CommandRow",

		CanonicalName: "CommandRow",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::Hub",

		CanonicalName: "Hub",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::LogDetail",

		CanonicalName: "LogDetail",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::LogRow",

		CanonicalName: "LogRow",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::Query",

		CanonicalName: "Query",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::Session",

		CanonicalName: "Session",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::SessionCard",

		CanonicalName: "SessionCard",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::SessionDetail",

		CanonicalName: "SessionDetail",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::SpanAttr",

		CanonicalName: "SpanAttr",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::SpanBar",

		CanonicalName: "SpanBar",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::SpanRow",

		CanonicalName: "SpanRow",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	MigrationEntry::Struct {
		ID: "ConsoleViewer::Main::StreamEntry",

		CanonicalName: "StreamEntry",

		OldPath: P587,

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
