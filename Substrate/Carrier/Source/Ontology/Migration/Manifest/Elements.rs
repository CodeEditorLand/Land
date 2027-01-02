//! # Carrier::Ontology::Migration::Manifest::Elements: Elements (Air/Cache/Echo/Exchange/Grove/Mist/SideCar/Vine) + TelemetryStack/ConsoleViewer declaration shard
//!
//! ## Contract
//!
//! - Static authored migration rows for first-party type declarations owned by
//!   Elements (Air/Cache/Echo/Exchange/Grove/Mist/SideCar/Vine) +
//!   TelemetryStack/ConsoleViewer.
//! - Rows are typed `CuratedEntry` values referencing classification groups
//!   in `Classification::GROUPS`.
//!
//! ## Limits
//!
//! - Data only; registry/validation live in Registry/Validation.
use super::super::CuratedEntry;

pub static CURATED: &[CuratedEntry::Struct] = &[
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ApplicationState::Struct",

		CanonicalName: "ApplicationStateApplicationState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ConnectionHealthReport::Struct",

		CanonicalName: "ApplicationStateConnectionHealthReport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ConnectionInfo::Struct",

		CanonicalName: "ApplicationStateConnectionInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ConnectionType::Enum",

		CanonicalName: "ApplicationStateConnectionType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::PerformanceMetrics::Struct",

		CanonicalName: "ApplicationStatePerformanceMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::RequestState::Enum",

		CanonicalName: "ApplicationStateRequestState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::RequestStatus::Struct",

		CanonicalName: "ApplicationStateRequestStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ResourceUsage::Struct",

		CanonicalName: "ApplicationStateResourceUsage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::ApplicationState::ServiceStatus::Enum",

		CanonicalName: "ApplicationStateServiceStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Authentication::AuthSession::Credentials::Struct",

		CanonicalName: "AuthSessionCredentials",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Authentication::AuthSession::Struct",

		CanonicalName: "AuthenticationAuthSession",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Authentication::AuthenticationService::Struct",

		CanonicalName: "AuthenticationAuthenticationService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Authentication::CredentialsStore::Struct",

		CanonicalName: "AuthenticationCredentialsStore",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Authentication::CryptoKeys::Struct",

		CanonicalName: "AuthenticationCryptoKeys",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Binary::Support::Logging::LoggingSettings::Struct",

		CanonicalName: "LoggingLoggingSettings",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::Command::Enum",

		CanonicalName: "CommandTypesCommandEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::ConfigCommand::Enum",

		CanonicalName: "ConfigurationCommand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::DebugCommand::Enum",

		CanonicalName: "CommandTypesDebugCommand",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::DiagnosticLevel::Enum",

		CanonicalName: "CommandTypesDiagnosticLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::PermissionLevel::Enum",

		CanonicalName: "CommandTypesPermissionLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::CommandTypes::ValidationResult::Enum",

		CanonicalName: "CommandTypesValidationResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::OutputFormat::Enum",

		CanonicalName: "CLIOutputFormat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::OutputFormatter::Struct",

		CanonicalName: "CLIOutputFormatter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ConfigResponse::Struct",

		CanonicalName: "ConfigurationResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ConnectionInfo::Struct",

		CanonicalName: "ResponseTypesConnectionInfoRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::DaemonState::Struct",

		CanonicalName: "ResponseTypesDaemonState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::HealthCheckResponse::Struct",

		CanonicalName: "ResponseTypesHealthCheckResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::LogEntry::Struct",

		CanonicalName: "ResponseTypesLogEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::MetricsResponse::Struct",

		CanonicalName: "ResponseTypesMetricsResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceHealth::Enum",

		CanonicalName: "ResponseTypesServiceHealth",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceHealthDetail::Struct",

		CanonicalName: "ResponseTypesServiceHealthDetail",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceMetrics::Struct",

		CanonicalName: "ResponseTypesServiceMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::ServiceStatus::Struct",

		CanonicalName: "ResponseTypesServiceStatusRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::ResponseTypes::StatusResponse::Struct",

		CanonicalName: "ResponseTypesStatusResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::Run::Outcome::Enum",

		CanonicalName: "RunOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::Verb::ConfigOperation::Enum",

		CanonicalName: "ConfigurationOperation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::CLI::Verb::DebugOperation::Enum",

		CanonicalName: "VerbDebugOperation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::Struct",

		CanonicalName: "ClientAirClient",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::AirMetrics::Struct",

		CanonicalName: "DTOAirMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::AirStatus::Struct",

		CanonicalName: "DTOAirStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::DownloadStream::Struct",

		CanonicalName: "DTODownloadStream",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::DownloadStreamChunk::Struct",

		CanonicalName: "DTODownloadStreamChunk",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::ExtendedFileInfo::Struct",

		CanonicalName: "DTOExtendedFileInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::FileInfo::Struct",

		CanonicalName: "DTOFileInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::FileResult::Struct",

		CanonicalName: "DTOFileResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::IndexInfo::Struct",

		CanonicalName: "DTOIndexInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::ResourceUsage::Struct",

		CanonicalName: "DTOResourceUsageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::DTO::UpdateInfo::Struct",

		CanonicalName: "DTOUpdateInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirClient::IntoRequestExt::Trait",

		CanonicalName: "AirClientIntoRequestExt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Client::AirServiceProvider::Struct",

		CanonicalName: "ClientAirServiceProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Struct",

		CanonicalName: "ConfigurationAirConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default::AuthConfig::Struct",

		CanonicalName: "AuthConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default::gRPCConfig::Struct",

		CanonicalName: "gRPCConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default2::UpdateConfig::Struct",

		CanonicalName: "UpdateConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default3::DownloadConfig::Struct",

		CanonicalName: "DownloadConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default4::IndexingConfig::Struct",

		CanonicalName: "IndexingConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default5::LoggingConfig::Struct",

		CanonicalName: "LoggingConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct",

		CanonicalName: "PerformanceConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::ConfigurationManager::Struct",

		CanonicalName: "ConfigurationConfigurationManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChange::Struct",

		CanonicalName: "ConfigurationChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChangeEvent::Struct",

		CanonicalName: "ConfigurationChangeEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigChangeRecord::Struct",

		CanonicalName: "ConfigurationChangeRecord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigHotReload::Struct",

		CanonicalName: "ConfigurationHotReload",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ConfigValidator::Trait",

		CanonicalName: "ConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ReloadRequest::Enum",

		CanonicalName: "ConfigurationReloadRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::Config::ReloadStats::Struct",

		CanonicalName: "ConfigurationReloadStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::AuthConfigValidator::Struct",

		CanonicalName: "AuthConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::DownloadConfigValidator::Struct",

		CanonicalName: "DownloadConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::IndexingConfigValidator::Struct",

		CanonicalName: "IndexingConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::LoggingConfigValidator::Struct",

		CanonicalName: "LoggingConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::PerformanceConfigValidator::Struct",

		CanonicalName: "PerformanceConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::UpdateConfigValidator::Struct",

		CanonicalName: "UpdateConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Configuration::HotReload::gRPC::gRPCConfigValidator::Struct",

		CanonicalName: "gRPCConfigurationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Daemon::DaemonManager::Struct",

		CanonicalName: "DaemonDaemonManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Daemon::DaemonStatus::Struct",

		CanonicalName: "DaemonDaemonStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Daemon::ExitCode::Enum",

		CanonicalName: "DaemonExitCode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Daemon::Platform::Enum",

		CanonicalName: "DaemonPlatformEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Daemon::PlatformInfo::Struct",

		CanonicalName: "DaemonPlatformInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::DownloadManager::Struct",

		CanonicalName: "DownloaderDownloadManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::DownloadManager::ChunkInfo::Struct",

		CanonicalName: "DownloadManagerChunkInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::DownloadManager::ParallelDownloadResult::Struct",

		CanonicalName: "DownloadManagerParallelDownloadResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::RateLimit::Struct",

		CanonicalName: "DownloaderRateLimit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadConfig::Struct",

		CanonicalName: "DownloadConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadPriority::Enum",

		CanonicalName: "TypeDownloadPriority",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadResult::Struct",

		CanonicalName: "TypeDownloadResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadState::Enum",

		CanonicalName: "TypeDownloadState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadStatistics::Struct",

		CanonicalName: "TypeDownloadStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::DownloadStatus::Struct",

		CanonicalName: "TypeDownloadStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::ProgressCallback::Type",

		CanonicalName: "TypeProgressCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Downloader::Type::QueuedDownload::Struct",

		CanonicalName: "TypeQueuedDownload",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::DegradationLevel::Enum",

		CanonicalName: "ContractDegradationLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::HealthCheckLevel::Enum",

		CanonicalName: "ContractHealthCheckLevel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::HealthStatus::Enum",

		CanonicalName: "ContractHealthStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::RecoveryActionType::Enum",

		CanonicalName: "ContractRecoveryActionType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::RecoveryTrigger::Enum",

		CanonicalName: "ContractRecoveryTrigger",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::ResourceWarningType::Enum",

		CanonicalName: "ContractResourceWarningType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Contract::WarningSeverity::Enum",

		CanonicalName: "ContractWarningSeverity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Manager::HealthCheckManager::Struct",

		CanonicalName: "ManagerHealthCheckManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckConfig::Struct",

		CanonicalName: "HealthCheckConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckRecord::Struct",

		CanonicalName: "RecordHealthCheckRecord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthCheckResponse::Struct",

		CanonicalName: "RecordHealthCheckResponseRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::HealthStatistics::Struct",

		CanonicalName: "RecordHealthStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::PerformanceIndicators::Struct",

		CanonicalName: "RecordPerformanceIndicators",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::RecoveryAction::Struct",

		CanonicalName: "RecordRecoveryAction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::ResourceWarning::Struct",

		CanonicalName: "RecordResourceWarning",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Warning_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::HealthCheck::Record::ServiceHealth::Struct",

		CanonicalName: "RecordServiceHealthRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::Background::WatcherStatus::Struct",

		CanonicalName: "BackgroundWatcherStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::Max::BackgroundIndexerContext::Struct",

		CanonicalName: "MaxBackgroundIndexerContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Actor_Slot",

		CanonicalName: "Actor_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Command",

		CanonicalName: "Command",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Counters",

		CanonicalName: "Counters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Event",

		CanonicalName: "Event",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Flight",

		CanonicalName: "Flight",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Forward",

		CanonicalName: "Forward",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Handle",

		CanonicalName: "Handle",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Property",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Handle_Inner",

		CanonicalName: "Handle_Inner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Index_Settings",

		CanonicalName: "Index_Settings",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Job",

		CanonicalName: "Job",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Job_Kind",

		CanonicalName: "Job_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Observation",

		CanonicalName: "Observation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Options",

		CanonicalName: "Options",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Record",

		CanonicalName: "Record",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Record_Kind",

		CanonicalName: "Record_Kind",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Report",

		CanonicalName: "Report",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Snapshot",

		CanonicalName: "Snapshot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Stop_Reply",

		CanonicalName: "Stop_Reply",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Timers",

		CanonicalName: "Timers",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Background::ReactorIndexer::Watcher_Slot",

		CanonicalName: "Watcher_Slot",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Slot",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::FileIndexer::FileIndexer::Struct",

		CanonicalName: "FileIndexerFileIndexer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::IndexResult::Statistics::Struct",

		CanonicalName: "IndexResultStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::IndexResult::Struct",

		CanonicalName: "IndexingIndexResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::Struct",

		CanonicalName: "SymbolSymbolStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Matches::DirectoryStatistics::Struct",

		CanonicalName: "MatchesDirectoryStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Scan::ScanDirectoryResult::Struct",

		CanonicalName: "ScanScanDirectoryResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Scan::ScanDirectory::Scan::Verdict::Enum",

		CanonicalName: "ScanVerdictEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::FileIndex::Struct",

		CanonicalName: "ContractFileIndex",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::FileMetadata::Struct",

		CanonicalName: "ContractFileMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolInfo::Struct",

		CanonicalName: "ContractSymbolInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolKind::Enum",

		CanonicalName: "ContractSymbolKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::State::CreateState::Contract::SymbolLocation::Struct",

		CanonicalName: "ContractSymbolLocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct",

		CanonicalName: "MaxPaginatedSearchResults",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchMatch::Struct",

		CanonicalName: "MaxSearchMatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchMode::Enum",

		CanonicalName: "MaxSearchMode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchQuery::Struct",

		CanonicalName: "MaxSearchQuery",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::QueryIndex::Max::SearchResult::Struct",

		CanonicalName: "MaxSearchResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Update::UpdateBatchResult::Struct",

		CanonicalName: "UpdateUpdateBatchResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Watcher::RepairResult::Struct",

		CanonicalName: "WatcherRepairResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Store::UpdateIndex::Watcher::WatcherEventResult::Struct",

		CanonicalName: "WatcherWatcherEventResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::DebouncedEventHandler::Struct",

		CanonicalName: "HandleDebouncedEventHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::FileChangeInfo::Struct",

		CanonicalName: "HandleFileChangeInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::FileChangeType::Enum",

		CanonicalName: "HandleFileChangeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Watch::Handle::ProcessedChangeResult::Enum",

		CanonicalName: "HandleProcessedChangeResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Indexing::Watch::Processed::ProcessedChange::Struct",

		CanonicalName: "ProcessedProcessedChange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::AirError",

		CanonicalName: "AirError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Result",

		CanonicalName: "Result",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::ContextLogger::Context::ContextLogger::Struct",

		CanonicalName: "ContextContextLogger",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::ContextLogger::Context::RotatingFileWriter::Struct",

		CanonicalName: "ContextRotatingFileWriter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::LogContext::LogContext::Struct",

		CanonicalName: "LogContextLogContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::LogManager::Struct",

		CanonicalName: "LoggingLogManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::LogRotationConfig::LogRotation::Enum",

		CanonicalName: "LogRotationConfigurationLogRotation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::LogRotationConfig::LogRotationConfig::Struct",

		CanonicalName: "LogRotationConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::SensitiveDataConfig::Struct",

		CanonicalName: "SensitiveDataConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::SensitiveDataFilter::Struct",

		CanonicalName: "LoggingSensitiveDataFilter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Logging::StructuredLogEntry::Struct",

		CanonicalName: "LoggingStructuredLogEntry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Metrics::AggregationValidator::Struct",

		CanonicalName: "MetricsAggregationValidator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Metrics::MetricGuard::Struct",

		CanonicalName: "MetricsMetricGuard",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Metrics::MetricsCollector::Struct",

		CanonicalName: "MetricsMetricsCollector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Metrics::MetricsData::Struct",

		CanonicalName: "MetricsMetricsData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::Plugin::Trait",

		CanonicalName: "ContractPlugin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginCapability::Struct",

		CanonicalName: "ContractPluginCapability",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginDependency::Struct",

		CanonicalName: "ContractPluginDependency",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginHooks::Trait",

		CanonicalName: "ContractPluginHooks",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginManifest::Struct",

		CanonicalName: "ContractPluginManifest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginMetadata::Struct",

		CanonicalName: "ContractPluginMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Contract::PluginPermission::Enum",

		CanonicalName: "ContractPluginPermission",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginDiscoveryResult::Struct",

		CanonicalName: "ModelPluginDiscoveryResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginInfo::Struct",

		CanonicalName: "ModelPluginInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginMessage::Struct",

		CanonicalName: "ModelPluginMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginRegistry::Struct",

		CanonicalName: "ModelPluginRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginState::Enum",

		CanonicalName: "ModelPluginState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Model::PluginValidationResult::Enum",

		CanonicalName: "ModelPluginValidationResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::APIVersion::APIVersion::Struct",

		CanonicalName: "APIVersionAPIVersion",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::APIVersion::APIVersionManager::Struct",

		CanonicalName: "APIVersionAPIVersionManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEvent::Enum",

		CanonicalName: "EventBusPluginEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEventBus::Struct",

		CanonicalName: "EventBusPluginEventBus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::EventBus::PluginEventHandler::Trait",

		CanonicalName: "EventBusPluginEventHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::LoadedPlugin::Struct",

		CanonicalName: "PluginLoaderLoadedPlugin",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::MainKind::Enum",

		CanonicalName: "PluginLoaderMainKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginLoader::PluginLoader::Struct",

		CanonicalName: "PluginLoaderPluginLoader",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginManager::Struct",

		CanonicalName: "RuntimePluginManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard#2",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Guard#3",

		CanonicalName: "Guard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Constraint",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Policy::WindowsLimits::Struct",

		CanonicalName: "PolicyWindowsLimits",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Unix::Struct",

		CanonicalName: "PluginSandboxUnix",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Unsupported::Struct",

		CanonicalName: "PluginSandboxUnsupported",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::BasicLimitInformation",

		CanonicalName: "BasicLimitInformation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::CPURateControlInformation",

		CanonicalName: "CPURateControlInformation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::ExtendedLimitInformation",

		CanonicalName: "ExtendedLimitInformation",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Information",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::IOCounters",

		CanonicalName: "IOCounters",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandbox::Windows::Struct",

		CanonicalName: "PluginSandboxWindows",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandboxConfig::Struct",

		CanonicalName: "PluginSandboxConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Runtime::PluginSandboxManager::Struct",

		CanonicalName: "RuntimePluginSandboxManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Test::Test::PeerPlugin",

		CanonicalName: "PeerPlugin",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Plugins::Test::Test::TestPlugin",

		CanonicalName: "TestPlugin",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::BulkheadConfig::Struct",

		CanonicalName: "BulkheadConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::BulkheadExecutor::Struct",

		CanonicalName: "ResilienceBulkheadExecutor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::BulkheadStatistics::Struct",

		CanonicalName: "ResilienceBulkheadStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitBreaker::Struct",

		CanonicalName: "ResilienceCircuitBreaker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitBreakerConfig::Struct",

		CanonicalName: "CircuitBreakerConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitEvent::Struct",

		CanonicalName: "ResilienceCircuitEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitState::Enum",

		CanonicalName: "ResilienceCircuitState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitStatistics::Struct",

		CanonicalName: "ResilienceCircuitStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::CircuitStatistics::ImplDeserialize::CircuitStatisticsVisitor",

		CanonicalName: "CircuitStatisticsVisitor",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::ResilienceOrchestrator::Struct",

		CanonicalName: "ResilienceResilienceOrchestrator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Retry::ErrorClass::Enum",

		CanonicalName: "RetryErrorClass",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Retry::RetryBudget::Struct",

		CanonicalName: "RetryRetryBudget",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Retry::RetryEvent::Struct",

		CanonicalName: "RetryRetryEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Retry::RetryManager::Struct",

		CanonicalName: "RetryRetryManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Retry::RetryPolicy::Struct",

		CanonicalName: "RetryRetryPolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Resilience::Timeout::Struct",

		CanonicalName: "ResilienceTimeout",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::ChecksumVerifier::Struct",

		CanonicalName: "SecurityChecksumVerifier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::RateLimitConfig::Struct",

		CanonicalName: "RateLimitConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::RateLimitStatus::Struct",

		CanonicalName: "SecurityRateLimitStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::RateLimiter::RateLimiterStruct::Struct",

		CanonicalName: "RateLimiterRateLimiterStruct",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecureBytes::Struct",

		CanonicalName: "SecuritySecureBytes",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecureStorage::EncryptedCredential::Struct",

		CanonicalName: "SecureStorageEncryptedCredential",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecureStorage::KeyRotationResult::Struct",

		CanonicalName: "SecureStorageKeyRotationResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecureStorage::SecureStorageStruct::Struct",

		CanonicalName: "SecureStorageSecureStorageStruct",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecurityAuditor::Struct",

		CanonicalName: "SecuritySecurityAuditor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecurityEvent::Struct",

		CanonicalName: "SecuritySecurityEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecurityEventType::Enum",

		CanonicalName: "SecuritySecurityEventType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::SecuritySeverity::Enum",

		CanonicalName: "SecuritySecuritySeverity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Security::TokenBucket::Struct",

		CanonicalName: "SecurityTokenBucket",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::PropagationContext::PropagationContext::Struct",

		CanonicalName: "PropagationContextPropagationContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::SamplingConfig::Struct",

		CanonicalName: "SamplingConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::SpanEvent::Struct",

		CanonicalName: "TracingSpanEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::SpanStatus::Enum",

		CanonicalName: "TracingSpanStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::TraceGenerator::Struct",

		CanonicalName: "TracingTraceGenerator",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::TraceMetadata::Struct",

		CanonicalName: "TracingTraceMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::TraceSpan::Struct",

		CanonicalName: "TracingTraceSpan",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::TraceStatistics::Struct",

		CanonicalName: "TracingTraceStatistics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Tracing::TraceStatus::Enum",

		CanonicalName: "TracingTraceStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Checksum::ChecksumUtil::VerifyOutcome::Enum",

		CanonicalName: "ChecksumUtilVerifyOutcome",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::PackageFormat::PackageFormat",

		CanonicalName: "PackageFormat",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Modality",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::PlatformConfig::PlatformConfiguration",

		CanonicalName: "PlatformConfiguration",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::PlatformMetadata::Struct",

		CanonicalName: "ContractPlatformMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::UpdateChannel::Enum",

		CanonicalName: "ContractUpdateChannel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::UpdateInfo::Struct",

		CanonicalName: "ContractUpdateInfoRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::UpdateStatus::Struct",

		CanonicalName: "ContractUpdateStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Contract::UpdateTelemetry::Struct",

		CanonicalName: "ContractUpdateTelemetry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Lifecycle::DownloadSession::DownloadSession",

		CanonicalName: "DownloadSession",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Lifecycle::InstallationStatus::Enum",

		CanonicalName: "LifecycleInstallationStatus",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Lifecycle::RollbackHistory::Struct",

		CanonicalName: "LifecycleRollbackHistory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Lifecycle::RollbackState::Struct",

		CanonicalName: "LifecycleRollbackState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_State_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Updates::Manager::UpdateManager::Struct",

		CanonicalName: "ManagerUpdateManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Vine::Error::AirCompat::Struct",

		CanonicalName: "ErrorAirCompat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Vine::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Vine::Server::AirVinegRPCService::Struct",

		CanonicalName: "ServerAirVinegRPCService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Air::Vine::Server::ConnectionMetadata::Struct",

		CanonicalName: "ServerConnectionMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::AssetMemoryMap::CacheStat::AssetCacheStat",

		CanonicalName: "AssetCacheStat",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::AssetMemoryMap::CacheStat::Struct",

		CanonicalName: "AssetMemoryMapCacheStat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::AssetMemoryMap::Entry::Struct",

		CanonicalName: "AssetMemoryMapEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::PathCanon::Cache::Failure::Struct",

		CanonicalName: "CacheFailure",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::PathCanon::CacheStat::PathCacheStat",

		CanonicalName: "PathCacheStat",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::PathCanon::CacheStat::Struct",

		CanonicalName: "PathCanonCacheStatRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::Test::Support::BudgetEnv::Struct",

		CanonicalName: "BudgetEnvironment",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Cache::Test::Support::Temp::Struct",

		CanonicalName: "SupportTemp",

		NewPath: None,

		Classification: "Test_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Queue::Prioritized::Trait",

		CanonicalName: "QueuePrioritized",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Queue::Priority::Enum",

		CanonicalName: "QueuePriorityEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Struct",

		CanonicalName: "QueueStealingQueue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Context::Struct",

		CanonicalName: "StealingQueueContextRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Queue::StealingQueue::Share::Struct",

		CanonicalName: "StealingQueueShare",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Scheduler::Struct",

		CanonicalName: "EchoScheduler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Scheduler::Builder::Struct",

		CanonicalName: "SchedulerBuilder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Scheduler::Concurrency::Enum",

		CanonicalName: "SchedulerConcurrency",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Scheduler::Worker::Struct",

		CanonicalName: "SchedulerWorker",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Scheduler::Worker::Guarded::Struct",

		CanonicalName: "WorkerGuarded",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Task::Struct",

		CanonicalName: "EchoTaskRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Task::Operation::Type",

		CanonicalName: "TaskOperationType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Echo::Task::Priority::Enum",

		CanonicalName: "TaskPriorityEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Capability_Row::CapabilityRow",

		CanonicalName: "CapabilityRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Capability_Row::Struct",

		CanonicalName: "ModelCapability_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Counts::Struct",

		CanonicalName: "ModelCountsRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Custom_Row::CustomRow",

		CanonicalName: "CustomRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Custom_Row::Struct",

		CanonicalName: "ModelCustom_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Element_Row::ElementRow",

		CanonicalName: "ElementRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Element_Row::Struct",

		CanonicalName: "ModelElement_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Summary::CatalogSummary",

		CanonicalName: "CatalogSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Catalog::Model::Summary::Struct",

		CanonicalName: "ModelSummaryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Atlas::Atlas_Check::AtlasCheckRow",

		CanonicalName: "AtlasCheckRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Atlas::Atlas_Check::Struct",

		CanonicalName: "AtlasAtlas_Check",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Compatibility::Compatibility_Check::CompatibilityCheckRow",

		CanonicalName: "CompatibilityCheckRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Compatibility::Compatibility_Check::Struct",

		CanonicalName: "CompatibilityCompatibility_Check",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Conformance::Conformance_Check::ConformanceCheckRow",

		CanonicalName: "ConformanceCheckRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Checks::Conformance::Conformance_Check::Struct",

		CanonicalName: "ConformanceConformance_Check",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Declaration::DeclarationRow",

		CanonicalName: "DeclarationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Declaration",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Declaration::Struct",

		CanonicalName: "ContractDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Material::MaterialRow",

		CanonicalName: "MaterialRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Material::Struct",

		CanonicalName: "ContractMaterial",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Payload::PayloadRow",

		CanonicalName: "PayloadRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Contract::Payload::Struct",

		CanonicalName: "ContractPayload",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Declare::Raw::Struct",

		CanonicalName: "DeclareRaw",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Dialects::CustomDialect::CustomDialectRow",

		CanonicalName: "CustomDialectRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Dialects::CustomDialect::Struct",

		CanonicalName: "DialectsCustomDialect",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Counts::Struct",

		CanonicalName: "ModelCountsRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Generator_Row::GeneratorRow",

		CanonicalName: "GeneratorRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Generator_Row::Struct",

		CanonicalName: "ModelGenerator_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Owner_Row::OwnerRow",

		CanonicalName: "OwnerRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Owner_Row::Struct",

		CanonicalName: "ModelOwner_Row",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Summary::GenerationSummary",

		CanonicalName: "GenerationSummary",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Report",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Model::Summary::Struct",

		CanonicalName: "ModelSummaryRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Rows::Document",

		CanonicalName: "Document",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Rows::Generator",

		CanonicalName: "Generator",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Generation::Rows::Owner",

		CanonicalName: "Owner",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Recurse::Reading::ReadingRow",

		CanonicalName: "ReadingRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Recurse::Reading::Struct",

		CanonicalName: "RecurseReading",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Resolve::Link::LinkRow",

		CanonicalName: "LinkRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Link",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Resolve::Link::Struct",

		CanonicalName: "ResolveLinkRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Link_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Resolve::Resolution::ResolutionRow",

		CanonicalName: "ResolutionRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Exchange::Resolve::Resolution::Struct",

		CanonicalName: "ResolveResolution",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Test::TestJSONUtils::TestValue",

		CanonicalName: "TestValue",

		NewPath: None,

		Classification: "Test_Reviewed_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItem::Struct",

		CanonicalName: "CompletionCompletionItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemDocumentation::Enum",

		CanonicalName: "CompletionCompletionItemDocumentation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemDocumentationValue::Struct",

		CanonicalName: "CompletionCompletionItemDocumentationValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Completion::CompletionItemKind::Enum",

		CanonicalName: "CompletionCompletionItemKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::Diagnostic::Struct",

		CanonicalName: "DiagnosticDiagnostic",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Signal_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticCode::Enum",

		CanonicalName: "DiagnosticDiagnosticCode",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticRelatedInformation::Struct",

		CanonicalName: "DiagnosticDiagnosticRelatedInformation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Information_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticSeverity::Enum",

		CanonicalName: "DiagnosticDiagnosticSeverity",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Diagnostic::DiagnosticTag::Enum",

		CanonicalName: "DiagnosticDiagnosticTag",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Document::PartialResultParams::Struct",

		CanonicalName: "DocumentPartialResultParams",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Document::TextDocumentIdentifier::Struct",

		CanonicalName: "DocumentTextDocumentIdentifier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Document::TextDocumentItem::Struct",

		CanonicalName: "DocumentTextDocumentItem",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Document::VersionedTextDocumentIdentifier::Struct",

		CanonicalName: "DocumentVersionedTextDocumentIdentifier",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Semantic_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Document::WorkDoneProgressParams::Struct",

		CanonicalName: "DocumentWorkDoneProgressParams",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::File::CreateFileOptions::Struct",

		CanonicalName: "FileCreateFileOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::File::CreateFileParams::Struct",

		CanonicalName: "FileCreateFileParams",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::File::FileCreate::Struct",

		CanonicalName: "FileFileCreate",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Geometry::Location::Struct",

		CanonicalName: "GeometryLocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Geometry::Position::Struct",

		CanonicalName: "GeometryPosition",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Geometry::Range::Struct",

		CanonicalName: "GeometryRange",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Geometry::TextEdit::Struct",

		CanonicalName: "GeometryTextEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::Types::Geometry::WorkspaceEdit::Struct",

		CanonicalName: "GeometryWorkspaceEdit",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Struct",

		CanonicalName: "CommandSurfaceCommandNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct",

		CanonicalName: "ContractCommandRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::CommandNamespace::Contract::CommandCallback::Type",

		CanonicalName: "ContractCommandCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::DebugNamespace::Struct",

		CanonicalName: "CommandSurfaceDebugNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::DiagnosticCollection::Struct",

		CanonicalName: "CommandSurfaceDiagnosticCollection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::L10nNamespace::Struct",

		CanonicalName: "CommandSurfaceL10nNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::CommandSurface::TestingNamespace::Struct",

		CanonicalName: "CommandSurfaceTestingNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::Contract::Disposable::Struct",

		CanonicalName: "ContractDisposable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::Contract::DocumentFilter::Struct",

		CanonicalName: "ContractDocumentFilter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::Contract::DocumentSelector::Type",

		CanonicalName: "ContractDocumentSelector",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::Contract::ProviderStore::Struct",

		CanonicalName: "ContractProviderStore",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::AuthenticationNamespace::Struct",

		CanonicalName: "ExtensionSurfaceAuthenticationNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::Environment::Struct",

		CanonicalName: "ExtensionSurfaceEnvironment",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Environment_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::Extension::Struct",

		CanonicalName: "ExtensionSurfaceExtension",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::ExtensionNamespace::Struct",

		CanonicalName: "ExtensionSurfaceExtensionNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::ExtensionSurface::VSCodeAPI::Struct",

		CanonicalName: "ExtensionSurfaceVSCodeAPI",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CommentsNamespace::Struct",

		CanonicalName: "LanguageSurfaceCommentsNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionContext::Struct",

		CanonicalName: "CompletionItemProviderCompletionContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionItemProvider::Trait",

		CanonicalName: "CompletionItemProviderCompletionItemProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::CompletionItemProvider::CompletionTriggerKind::Enum",

		CanonicalName: "CompletionItemProviderCompletionTriggerKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::LanguageNamespace::Struct",

		CanonicalName: "LanguageSurfaceLanguageNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::LmNamespace::Struct",

		CanonicalName: "LanguageSurfaceLmNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::LanguageSurface::SCMNamespace::Struct",

		CanonicalName: "LanguageSurfaceSCMNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::ChatNamespace::Struct",

		CanonicalName: "WindowSurfaceChatNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::OutputChannel::Struct",

		CanonicalName: "WindowSurfaceOutputChannel",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::TerminalNamespace::Struct",

		CanonicalName: "WindowSurfaceTerminalNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::WebviewNamespace::Struct",

		CanonicalName: "WindowSurfaceWebviewNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WindowSurface::Window::Struct",

		CanonicalName: "WindowSurfaceWindow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::NotebooksNamespace::Struct",

		CanonicalName: "WorkspaceSurfaceNotebooksNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::TasksNamespace::Struct",

		CanonicalName: "WorkspaceSurfaceTasksNamespace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::Workspace::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspace",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::Workspace::WorkspaceFolder::Struct",

		CanonicalName: "WorkspaceWorkspaceFolder",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceConfiguration::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspaceConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceFS::Struct",

		CanonicalName: "WorkspaceSurfaceWorkspaceFS",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::API::VSCode::WorkspaceSurface::WorkspaceFS::FileStat::Struct",

		CanonicalName: "WorkspaceFSFileStat",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::BinaryConfig::BinaryConfigurationRow",

		CanonicalName: "BinaryConfigurationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::BinaryConfig::Struct",

		CanonicalName: "BinaryConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::RuntimeBuild::Struct",

		CanonicalName: "BuildRuntimeBuild",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Struct",

		CanonicalName: "BuildServiceRegister",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::HeartbeatHandle::Struct",

		CanonicalName: "ContractHeartbeatHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::HeartbeatHandle::Test::Test::FlagOnDrop",

		CanonicalName: "FlagOnDrop",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceRegistration::Struct",

		CanonicalName: "ContractServiceRegistration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceRegistrationResult::Struct",

		CanonicalName: "ContractServiceRegistrationResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Build::ServiceRegister::Contract::ServiceType::Enum",

		CanonicalName: "ContractServiceType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::CLIArgs::Struct",

		CanonicalName: "CLIArgument",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Struct",

		CanonicalName: "MainEntryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::BuildResult::Struct",

		CanonicalName: "ContractBuildResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::ExtensionInfo::Struct",

		CanonicalName: "ContractExtensionInfoRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::Entry::Contract::ValidationResult::Struct",

		CanonicalName: "ContractValidationResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Binary::Main::MainResult::Type",

		CanonicalName: "MainMainResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::CLI::Verb::Common::Struct",

		CanonicalName: "VerbCommon",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Error::GroveError::Enum",

		CanonicalName: "ErrorGroveErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Error::GroveResult::Type",

		CanonicalName: "ErrorGroveResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Error::ResultExt::Trait",

		CanonicalName: "ErrorResultExt",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Result::Type",

		CanonicalName: "CommonResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Error::GroveError::Enum",

		CanonicalName: "ErrorGroveErrorEnumType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Error::GroveResult::Type",

		CanonicalName: "ErrorGroveResultTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Extension::ExtensionContext::Trait",

		CanonicalName: "ExtensionExtensionContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Extension::ExtensionMetadata::Trait",

		CanonicalName: "ExtensionExtensionMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Identifiable::Trait",

		CanonicalName: "IdentityIdentifiable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Named::Trait",

		CanonicalName: "IdentityNamed",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Identity::Versioned::Trait",

		CanonicalName: "IdentityVersioned",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Configurable::Trait",

		CanonicalName: "LifecycleConfigurable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::ContextClone::Trait",

		CanonicalName: "LifecycleContextClone",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Disposable::Trait",

		CanonicalName: "LifecycleDisposableTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Observable::Trait",

		CanonicalName: "LifecycleObservable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Resettable::Trait",

		CanonicalName: "LifecycleResettable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Stateful::Trait",

		CanonicalName: "LifecycleStateful",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Lifecycle::Validatable::Trait",

		CanonicalName: "LifecycleValidatable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Operation::Retryable::Trait",

		CanonicalName: "OperationRetryable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Operation::RetryableTrait::Struct",

		CanonicalName: "OperationRetryableTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Operation::Serializable::Trait",

		CanonicalName: "OperationSerializable",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Common::Traits::Test::Test::TestStruct",

		CanonicalName: "TestStruct",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Configuration::Config::Struct",

		CanonicalName: "ConfigurationConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Struct",

		CanonicalName: "ExtensionExtensionHost",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Contract::HostState::Enum",

		CanonicalName: "ContractHostState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionHost::Contract::HostStats::Struct",

		CanonicalName: "ContractHostStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Struct",

		CanonicalName: "ExtensionExtensionManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionInfo::Struct",

		CanonicalName: "ContractExtensionInfoRowType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionState::Enum",

		CanonicalName: "ContractExtensionState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionStats::Struct",

		CanonicalName: "ContractExtensionStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Extension::ExtensionManager::Contract::ExtensionType::Enum",

		CanonicalName: "ContractExtensionType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::APIBridgeImpl::Struct",

		CanonicalName: "APIBridgeAPIBridgeImpl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICall::Struct",

		CanonicalName: "ContractAPICall",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Event_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICallRequest::Struct",

		CanonicalName: "ContractAPICallRequest",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APICallResponse::Struct",

		CanonicalName: "ContractAPICallResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIHandler::Type",

		CanonicalName: "ContractAPIHandler",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIMethodInfo::Struct",

		CanonicalName: "ContractAPIMethodInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Contract::APIStats::Struct",

		CanonicalName: "ContractAPIStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::APIContext::Struct",

		CanonicalName: "SessionAPIContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::BridgeHandle::Struct",

		CanonicalName: "SessionBridgeHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::EmptyCompletionProvider::Struct",

		CanonicalName: "SessionEmptyCompletionProvider",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::APIBridge::Session::Selection::Struct",

		CanonicalName: "SessionSelection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Contract::ActivationError::Enum",

		CanonicalName: "ContractActivationError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Contract::Result::ActivationResult",

		CanonicalName: "ActivationResult",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationContext::Struct",

		CanonicalName: "EngineActivationContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Context_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationEngine::Struct",

		CanonicalName: "EngineActivationEngine",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::ActivationHandler::ActivationHandler",

		CanonicalName: "ActivationHandler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Engine::WildMatch::Struct",

		CanonicalName: "EngineWildMatch",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationEvent::Enum",

		CanonicalName: "EventActivationEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationRecord::Struct",

		CanonicalName: "EventActivationRecord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationReport::Struct",

		CanonicalName: "EventActivationReport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Activation::Event::ActivationReport::Failure::Struct",

		CanonicalName: "ActivationReportFailure",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEvent::Enum",

		CanonicalName: "EventLifecycleEvent",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEventHandler::LifecycleEventHandler",

		CanonicalName: "LifecycleEventHandler",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::Event::LifecycleEventRecord::Struct",

		CanonicalName: "EventLifecycleEventRecord",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Struct",

		CanonicalName: "StateLifecycleManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleCallback::Type",

		CanonicalName: "ContractLifecycleCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleHandlerInfo::Struct",

		CanonicalName: "ContractLifecycleHandlerInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Runtime::Lifecycle::State::LifecycleState::Enum",

		CanonicalName: "StateLifecycleState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Server::HostService",

		CanonicalName: "HostService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Server::LoadedModule",

		CanonicalName: "LoadedModule",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Namespace",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Server::Struct",

		CanonicalName: "HostServer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Host::Server::Methods::Events::EventStream",

		CanonicalName: "EventStream",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Metadata::Struct",

		CanonicalName: "GroveMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::MessageType::Enum",

		CanonicalName: "ProtocolMessageType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::ProtocolConfig::Struct",

		CanonicalName: "ProtocolConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::ProtocolError::Enum",

		CanonicalName: "ProtocolProtocolError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::ConnectionMetrics::Struct",

		CanonicalName: "SpineConnectionConnectionMetrics",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::ConnectionState::Enum",

		CanonicalName: "SpineConnectionConnectionState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::HeartbeatConfig::Struct",

		CanonicalName: "HeartbeatConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Protocol::SpineConnection::SpineConnectionImpl::Struct",

		CanonicalName: "SpineConnectionSpineConnectionImpl",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Struct",

		CanonicalName: "ServicesConfigurationService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationScope::Enum",

		CanonicalName: "ContractConfigurationScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationValue::Struct",

		CanonicalName: "ContractConfigurationValue",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::ConfigurationService::Contract::ConfigurationWatcherCallback::Type",

		CanonicalName: "ContractConfigurationWatcherCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::Service::Trait",

		CanonicalName: "ServicesService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Services::ServiceConfig::Struct",

		CanonicalName: "ServiceConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Struct",

		CanonicalName: "ChannelIPCTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type",

		CanonicalName: "ContractIPCConnectionTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type#2",

		CanonicalName: "ContractIPCConnectionTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCConnection::Type#3",

		CanonicalName: "ContractIPCConnectionTypeType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::IPCTransport::Contract::IPCTransportError::Enum",

		CanonicalName: "ContractIPCTransportError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::MistTransport::websocket::MistTransport",

		CanonicalName: "MistTransport",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::MistTransport::websocket::MistTransportError",

		CanonicalName: "MistTransportError",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Signal",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Struct",

		CanonicalName: "ChannelWASMTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::FunctionCallStats::Struct",

		CanonicalName: "ContractFunctionCallStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::ModuleInstance::Struct",

		CanonicalName: "ContractModuleInstance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::WASMModuleInfo::Struct",

		CanonicalName: "ContractWASMModuleInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::WASMTransport::Contract::WASMTransportError::Enum",

		CanonicalName: "ContractWASMTransportError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::gRPCTransport::Struct",

		CanonicalName: "ChannelgRPCTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Channel::gRPCTransport::gRPCTransportError::Enum",

		CanonicalName: "gRPCTransportgRPCTransportError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::Request::RequestCorrelationID::CorrelationProbe",

		CanonicalName: "CorrelationProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::Request::RequestMethod::MethodProbe",

		CanonicalName: "MethodProbe",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Function",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::Transport::Enum",

		CanonicalName: "StrategyTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportMessage::Struct",

		CanonicalName: "StrategyTransportMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportState::Enum",

		CanonicalName: "StrategyTransportState",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportStats::Struct",

		CanonicalName: "StrategyTransportStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportStrategy::Trait",

		CanonicalName: "StrategyTransportStrategy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::Strategy::TransportType::Enum",

		CanonicalName: "StrategyTransportType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::Transport::TransportConfig::Struct",

		CanonicalName: "TransportConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::Struct",

		CanonicalName: "BridgeEventDispatcher",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::EventDispatchResult::Struct",

		CanonicalName: "EventDispatcherEventDispatchResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::EventDispatcher::Methods::Provider::CallProvider::RequestEnvelope",

		CanonicalName: "RequestEnvelope",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Struct",

		CanonicalName: "BridgeFunctionExport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::ExportConfig::Struct",

		CanonicalName: "ExportConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::FunctionStats::Struct",

		CanonicalName: "ContractFunctionStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::HostFunctionRegistry::Struct",

		CanonicalName: "ContractHostFunctionRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::FunctionExport::Contract::RegisteredHostFunction::Struct",

		CanonicalName: "ContractRegisteredHostFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::GuestMemory::Contract::GuestMemoryContext::Trait",

		CanonicalName: "ContractGuestMemoryContext",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::GuestMemory::Store::StoreInstance::Struct",

		CanonicalName: "StoreStoreInstance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Struct",

		CanonicalName: "BridgeHostBridge",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback::Struct",

		CanonicalName: "CallbackAsyncCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::AsyncHostFunctionCallback::Type",

		CanonicalName: "CallbackAsyncHostFunctionCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Callback::HostFunctionCallback::Type",

		CanonicalName: "CallbackHostFunctionCallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Error::BridgeError::Enum",

		CanonicalName: "ErrorBridgeError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Error::BridgeResult::Type",

		CanonicalName: "ErrorBridgeResult",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Function::Struct",

		CanonicalName: "ContractFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::HostMessage::Struct",

		CanonicalName: "MessageHostMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::HostResponse::Struct",

		CanonicalName: "MessageHostResponse",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Message::WASMMessage::Struct",

		CanonicalName: "MessageWASMMessage",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::FunctionSignature::Struct",

		CanonicalName: "SignatureFunctionSignature",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::ParamType::Enum",

		CanonicalName: "SignatureParamType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Bridge::HostBridge::Contract::Signature::ReturnType::Enum",

		CanonicalName: "SignatureReturnType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Struct",

		CanonicalName: "EngineMemoryManager",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryAllocation::Struct",

		CanonicalName: "ContractMemoryAllocation",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryLimits::Struct",

		CanonicalName: "ContractMemoryLimits",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::MemoryManager::Contract::MemoryStats::Struct",

		CanonicalName: "ContractMemoryStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Struct",

		CanonicalName: "EngineModuleLoader",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Declaration::ImportDeclaration::Struct",

		CanonicalName: "DeclarationImportDeclaration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Declaration_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Declaration::ImportKind::Enum",

		CanonicalName: "DeclarationImportKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::Exports::Struct",

		CanonicalName: "InstanceExports",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::ModuleInfo::Struct",

		CanonicalName: "InstanceModuleInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Instance::WASMInstance::Struct",

		CanonicalName: "InstanceWASMInstance",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Instance_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::CompiledModule::Struct",

		CanonicalName: "ModuleCompiledModule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::ModuleSourceType::Enum",

		CanonicalName: "ModuleModuleSourceType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Module::WASMModule::Struct",

		CanonicalName: "ModuleWASMModule",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Namespace_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::ModuleLoader::Contract::Options::ModuleLoadOptions::Struct",

		CanonicalName: "OptionsModuleLoadOptions",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Struct",

		CanonicalName: "EngineRuntime",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::StoreData::Struct",

		CanonicalName: "ContractStoreData",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WASMConfig::Struct",

		CanonicalName: "WASMConfiguration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WasiCapabilities::Struct",

		CanonicalName: "ContractWasiCapabilities",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::Engine::Runtime::Contract::WasiPreopenDir::Struct",

		CanonicalName: "WasiPreopenDirectory",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Grove::WASM::WASMStats::Struct",

		CanonicalName: "WASMWASMStats",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Loopback::Struct",

		CanonicalName: "ResolverLoopback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Struct",

		CanonicalName: "ResolverTokio",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Cache::Entry",

		CanonicalName: "Entry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Cache::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Hosts::Table",

		CanonicalName: "Table",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Collection",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Reply::Answer",

		CanonicalName: "Answer",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::Resolver::Tokio::Reply::Outcome",

		CanonicalName: "Outcome",

		NewPath: None,

		Classification: "Reviewed_Unchanged_State",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Client::Struct",

		CanonicalName: "WebSocketClient",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Error::Enum",

		CanonicalName: "WebSocketErrorEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Fallback::Type",

		CanonicalName: "WebSocketFallback",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Handler::Type",

		CanonicalName: "WebSocketHandlerType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Pending::Type",

		CanonicalName: "WebSocketPending",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Collection_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Registry::Struct",

		CanonicalName: "WebSocketRegistry",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Registry_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Mist::WebSocket::Secret::Struct",

		CanonicalName: "WebSocketSecret",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Boundary::Summary::Type",

		CanonicalName: "BoundarySummaryType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Download::Root::Struct",

		CanonicalName: "DownloadRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Download::Verb::Enum",

		CanonicalName: "DownloadVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Serve::Root::Struct",

		CanonicalName: "ServeRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Serve::Verb::Enum",

		CanonicalName: "ServeVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Download::Support::Layout::PlatformTarget::Struct",

		CanonicalName: "LayoutPlatformTarget",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Download::Support::Network::NodeVersionInfo::Struct",

		CanonicalName: "NetworkNodeVersionInfo",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::ArchiveType::Enum",

		CanonicalName: "TasksArchiveType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::DownloadCache::Struct",

		CanonicalName: "TasksDownloadCache",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Storage_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "SideCar::Download::Support::Tasks::DownloadTask::Struct",

		CanonicalName: "TasksDownloadTask",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Boundary::Summary::Struct",

		CanonicalName: "BoundarySummaryRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Report_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::CLI::Root::Struct",

		CanonicalName: "CLIRootRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::CLI::Verb::Enum",

		CanonicalName: "CLIVerbEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::Connection::CheckSideCarHealth::State::Enum",

		CanonicalName: "CheckSideCarHealthStateEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::Contract::Endpoint::Endpoint::Struct",

		CanonicalName: "EndpointEndpoint",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::Contract::Endpoint::Scheme::Enum",

		CanonicalName: "EndpointSchemeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::Contract::NotificationFrame::Struct",

		CanonicalName: "ContractNotificationFrame",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::Contract::NotificationFrame::Direction::Enum",

		CanonicalName: "NotificationFrameDirectionEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::State::Shared::Contract::CocoonClient::Type",

		CanonicalName: "ContractCocoonClient",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Client::State::Shared::Registry::ConnectionMetadata::Struct",

		CanonicalName: "RegistryConnectionMetadata",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Error::Classification::Class::Enum",

		CanonicalName: "ClassificationClass",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Error::Delivery::Enum",

		CanonicalName: "ErrorDelivery",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Error::Result::Type",

		CanonicalName: "ErrorResultType",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Atom_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Error::VineError::Enum",

		CanonicalName: "ErrorVineError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Host::ApplicationStateAccess::Trait",

		CanonicalName: "HostApplicationStateAccess",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Host::RendererEmitter::Trait",

		CanonicalName: "HostRendererEmitter",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Host::VineHost::Trait",

		CanonicalName: "HostVineHost",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Multiplexer::Multiplexer::Struct",

		CanonicalName: "MultiplexerMultiplexer",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Multiplexer::Outcome::Enum",

		CanonicalName: "MultiplexerOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Multiplexer::Pending::Struct",

		CanonicalName: "MultiplexerPending",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Placeholder_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Multiplexer::Pending::Lease::Struct",

		CanonicalName: "PendingLease",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Multiplexer::RequestHandlerFn::Type",

		CanonicalName: "RequestHandlerFunction",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Enumeration::EnumerationRow",

		CanonicalName: "EnumerationRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Enumeration::Struct",

		CanonicalName: "ContractEnumeration",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Field::FieldRow",

		CanonicalName: "FieldRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Field",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Field::Struct",

		CanonicalName: "ContractField",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::File::FileRow",

		CanonicalName: "FileRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::File::Struct",

		CanonicalName: "ContractFile",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Message::MessageRow",

		CanonicalName: "MessageRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Message",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Message::Struct",

		CanonicalName: "ContractMessageRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Message_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Method::MethodRow",

		CanonicalName: "MethodRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Atom",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Method::Struct",

		CanonicalName: "ContractMethod",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Service::ServiceRow",

		CanonicalName: "ServiceRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Contract::Service::Struct",

		CanonicalName: "ContractService",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Process_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Protocol::Decode::Reader::Struct",

		CanonicalName: "DecodeReader",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::ProtocolService::ProtocolService",

		CanonicalName: "ProtocolService",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Route::Policy::Struct",

		CanonicalName: "RoutePolicy",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Route::Record::Struct",

		CanonicalName: "RouteRecordRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Route::TLS::Enum",

		CanonicalName: "RouteTLS",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Route::Transport::Enum",

		CanonicalName: "RouteTransport",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::ConnectionLimit::Incoming::Struct",

		CanonicalName: "ConnectionLimitIncoming",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::ConnectionLimit::LimitedConnection::Struct",

		CanonicalName: "ConnectionLimitLimitedConnection",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Command::RegisterCommand::Channel::Struct",

		CanonicalName: "RegisterCommandChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Command::RegisterCommand::Channel::Item::Enum",

		CanonicalName: "ChannelItemEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Channel::Struct",

		CanonicalName: "DecorationTypeLifecycleChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Item::Struct",

		CanonicalName: "DecorationTypeLifecycleItemRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Decoration::SetTextEditorDecorations::Channel::Struct",

		CanonicalName: "SetTextEditorDecorationsChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Tests::CountingEmitter",

		CanonicalName: "CountingEmitter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Tests::TestEmitter",

		CanonicalName: "TestEmitter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Channel::Struct",

		CanonicalName: "OutputChannelCoalesceChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Item::Struct",

		CanonicalName: "OutputChannelCoalesceItemRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Output::OutputChannelCoalesce::Outcome::Enum",

		CanonicalName: "OutputChannelCoalesceOutcomeEnum",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Progress::ProgressReport::Channel::Struct",

		CanonicalName: "ProgressReportChannelRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Channel_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Progress::ProgressReport::Item::Struct",

		CanonicalName: "ProgressReportItemRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Collect::Tests::Emitter",

		CanonicalName: "Emitter",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Policy::Struct",

		CanonicalName: "BatchPolicyRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Constraint_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Reason::Enum",

		CanonicalName: "BatchReason",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Notification::Support::Batch::Source::Trait",

		CanonicalName: "BatchSourceTrait",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Function_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::Security::SessionInterceptor::Struct",

		CanonicalName: "SecuritySessionInterceptor",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::SpawnBindTask::ServerHandle::Struct",

		CanonicalName: "SpawnBindTaskServerHandle",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Property_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Server::ValidateSocketAddress::BindScope::Enum",

		CanonicalName: "ValidateSocketAddressBindScope",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Transfer::Envelope::PayloadKind::Enum",

		CanonicalName: "EnvelopePayloadKind",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Transfer::Stat::Field::Struct",

		CanonicalName: "StatFieldRow",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Field_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Transfer::TransferError::Enum",

		CanonicalName: "TransferTransferError",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Integration::CocoonStub::CocoonStub",

		CanonicalName: "CocoonStub",

		NewPath: None,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Integration::EnvelopeStream::EnvelopeStream",

		CanonicalName: "EnvelopeStream",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Integration::MountainStub::MountainStub",

		CanonicalName: "MountainStub",

		NewPath: None,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Integration::RendererStub::RendererStub",

		CanonicalName: "RendererStub",

		NewPath: None,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Integration::Served::Served",

		CanonicalName: "Served",

		NewPath: None,

		Classification: "Test_Reviewed_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Security::EnvelopeStream::EnvelopeStream",

		CanonicalName: "EnvelopeStream",

		NewPath: None,

		Classification: "Test_Reviewed_Channel",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "Vine::Test::Security::Stub::Stub",

		CanonicalName: "Stub",

		NewPath: None,

		Classification: "Test_Reviewed_Placeholder",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::CLI::Bundle::Root::Struct",

		CanonicalName: "BundleRoot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::CLI::Bundle::Verb::Enum",

		CanonicalName: "BundleVerb",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::CLI::Viewer::Root::Struct",

		CanonicalName: "ViewerRoot",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Container_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::CLI::Viewer::Verb::Enum",

		CanonicalName: "ViewerVerb",

		NewPath: None,

		Classification: "Migrated_RenamePropagate_Modality_GenericInner",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::AttrRow",

		CanonicalName: "AttrRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::CardCommand",

		CanonicalName: "CardCommand",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Event",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::CommandDetail",

		CanonicalName: "CommandDetail",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::CommandRow",

		CanonicalName: "CommandRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::Hub",

		CanonicalName: "Hub",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::LogDetail",

		CanonicalName: "LogDetail",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::LogRow",

		CanonicalName: "LogRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::Query",

		CanonicalName: "Query",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::Session",

		CanonicalName: "Session",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Process",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::SessionCard",

		CanonicalName: "SessionCard",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::SessionDetail",

		CanonicalName: "SessionDetail",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::SpanAttr",

		CanonicalName: "SpanAttr",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::SpanBar",

		CanonicalName: "SpanBar",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::SpanRow",

		CanonicalName: "SpanRow",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
	CuratedEntry::Struct {
		ID: "ConsoleViewer::Main::StreamEntry",

		CanonicalName: "StreamEntry",

		NewPath: None,

		Classification: "Reviewed_Unchanged_Container",

		Dependencies: &[],

		Fields: &[],
	},
];
