//! # Hosted::ErrorTaxonomy::Entry::Table: the one authored error-code taxonomy table
//!
//! ## Contract
//!
//! - `Const` is the ONE authored error-code table: stable codes, categories,
//!   severities, message templates and gRPC/HTTP/Tauri/RPC mappings for every
//!   shared error, in taxonomy order.
//!
//! ## Limits
//!
//! - Data only; lookup, rendering and wire mappings live in the sibling
//!   category modules.

/// The one authored taxonomy: stable codes, categories, severities, message
/// templates and gRPC/HTTP/Tauri/RPC mappings for every shared error.
pub const Const: &[Struct] = &[
	Struct {
		Code: "common.filesystem.io",

		Variant: "FileSystemIO",

		From_Enum: "FileSystemIO",

		To_Enum: "FileSystemIO",

		Shape: Shape::Struct,

		Fields: &["Path", "Description"],

		Legacy: "",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "FileSystem I/O error for '{Path}': {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "FS_IO",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.filesystem.not-found",

		Variant: "FileSystemNotFound",

		From_Enum: "FileSystemNotFound",

		To_Enum: "FileSystemNotFound",

		Shape: Shape::Tuple,

		Fields: &[],

		Legacy: "NotFound",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "Resource not found: {Path}",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "FS_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.filesystem.permission-denied",

		Variant: "FileSystemPermissionDenied",

		From_Enum: "FileSystemPermissionDenied",

		To_Enum: "FileSystemPermissionDenied",

		Shape: Shape::Struct,

		Fields: &["Path", "Reason"],

		Legacy: "",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "Permission denied for operation on '{Path}': {Reason}",

		gRPC: 7,

		gRPC_Name: "PERMISSION_DENIED",

		HTTP: 403,

		Tauri: "FS_PERMISSION_DENIED",

		RPC: "PERMISSION_DENIED",
	},
	Struct {
		Code: "common.filesystem.already-exists",

		Variant: "FileSystemFileExists",

		From_Enum: "FileSystemFileExists",

		To_Enum: "FileSystemFileExists",

		Shape: Shape::Tuple,

		Fields: &[],

		Legacy: "",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "Resource already exists: {Path}",

		gRPC: 6,

		gRPC_Name: "ALREADY_EXISTS",

		HTTP: 409,

		Tauri: "FS_ALREADY_EXISTS",

		RPC: "ALREADY_EXISTS",
	},
	Struct {
		Code: "common.filesystem.not-directory",

		Variant: "FileSystemNotADirectory",

		From_Enum: "FileSystemNotADirectory",

		To_Enum: "FileSystemNotADirectory",

		Shape: Shape::Tuple,

		Fields: &[],

		Legacy: "",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "Path is not a directory: {Path}",

		gRPC: 3,

		gRPC_Name: "INVALID_ARGUMENT",

		HTTP: 400,

		Tauri: "FS_NOT_DIRECTORY",

		RPC: "INVALID_ARGUMENT",
	},
	Struct {
		Code: "common.filesystem.is-directory",

		Variant: "FileSystemIsADirectory",

		From_Enum: "FileSystemIsADirectory",

		To_Enum: "FileSystemIsADirectory",

		Shape: Shape::Tuple,

		Fields: &[],

		Legacy: "",

		Category: Category::Filesystem,

		Severity: Severity::Error,

		Message: "Path is a directory (expected a file): {Path}",

		gRPC: 3,

		gRPC_Name: "INVALID_ARGUMENT",

		HTTP: 400,

		Tauri: "FS_IS_DIRECTORY",

		RPC: "INVALID_ARGUMENT",
	},
	Struct {
		Code: "common.configuration.update",

		Variant: "ConfigurationUpdate",

		From_Enum: "ConfigurationUpdate",

		To_Enum: "ConfigurationUpdate",

		Shape: Shape::Struct,

		Fields: &["Key", "Description"],

		Legacy: "",

		Category: Category::Configuration,

		Severity: Severity::Error,

		Message: "Configuration update error for key '{Key}': {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "CONFIG_UPDATE_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.configuration.load",

		Variant: "ConfigurationLoad",

		From_Enum: "ConfigurationLoad",

		To_Enum: "ConfigurationLoad",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Configuration,

		Severity: Severity::Error,

		Message: "Configuration load error: {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "CONFIG_LOAD_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.argument.invalid",

		Variant: "InvalidArgument",

		From_Enum: "InvalidArgument",

		To_Enum: "InvalidArgument",

		Shape: Shape::Struct,

		Fields: &["ArgumentName", "Reason"],

		Legacy: "",

		Category: Category::Argument,

		Severity: Severity::Error,

		Message: "Invalid argument '{ArgumentName}': {Reason}",

		gRPC: 3,

		gRPC_Name: "INVALID_ARGUMENT",

		HTTP: 400,

		Tauri: "INVALID_ARGUMENT",

		RPC: "INVALID_ARGUMENT",
	},
	Struct {
		Code: "common.feature.not-implemented",

		Variant: "NotImplemented",

		From_Enum: "NotImplemented",

		To_Enum: "NotImplemented",

		Shape: Shape::Struct,

		Fields: &["FeatureName"],

		Legacy: "",

		Category: Category::Feature,

		Severity: Severity::Error,

		Message: "Feature '{FeatureName}' is not implemented by this build; the lane-owned Element that owns it must provide the behaviour (Common only reports the refusal)",

		gRPC: 12,

		gRPC_Name: "UNIMPLEMENTED",

		HTTP: 501,

		Tauri: "NOT_IMPLEMENTED",

		RPC: "UNIMPLEMENTED",
	},
	Struct {
		Code: "common.state.lock-poisoned",

		Variant: "StateLockPoisoned",

		From_Enum: "StateLockPoisoned",

		To_Enum: "StateLockPoisoned",

		Shape: Shape::Struct,

		Fields: &["Context"],

		Legacy: "StateLockPoisoned",

		Category: Category::State,

		Severity: Severity::Error,

		Message: "Internal state access error (e.g., lock poisoned): {Context}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "STATE_LOCK_POISONED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.ipc.failed",

		Variant: "IPCError",

		From_Enum: "IPCError",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::IPC,

		Severity: Severity::Error,

		Message: "Inter-process communication error: {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "IPC_FAILED",

		RPC: "IPC_ERROR",
	},
	Struct {
		Code: "common.access.denied",

		Variant: "AccessDenied",

		From_Enum: "AccessDenied",

		To_Enum: "AccessDenied",

		Shape: Shape::Struct,

		Fields: &["Reason"],

		Legacy: "",

		Category: Category::Access,

		Severity: Severity::Error,

		Message: "Access denied: {Reason}",

		gRPC: 7,

		gRPC_Name: "PERMISSION_DENIED",

		HTTP: 403,

		Tauri: "ACCESS_DENIED",

		RPC: "PERMISSION_DENIED",
	},
	Struct {
		Code: "common.command.execution",

		Variant: "CommandExecution",

		From_Enum: "CommandExecution",

		To_Enum: "CommandExecution",

		Shape: Shape::Struct,

		Fields: &["CommandIdentifier", "Reason"],

		Legacy: "",

		Category: Category::Command,

		Severity: Severity::Error,

		Message: "Command '{CommandIdentifier}' execution failed: {Reason}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "COMMAND_EXECUTION_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.command.not-found",

		Variant: "CommandNotFound",

		From_Enum: "CommandNotFound",

		To_Enum: "CommandNotFound",

		Shape: Shape::Struct,

		Fields: &["Identifier"],

		Legacy: "",

		Category: Category::Command,

		Severity: Severity::Error,

		Message: "Command '{Identifier}' not found",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "COMMAND_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.feature.unavailable",

		Variant: "FeatureNotAvailable",

		From_Enum: "FeatureNotAvailable",

		To_Enum: "FeatureNotAvailable",

		Shape: Shape::Struct,

		Fields: &["FeatureName"],

		Legacy: "",

		Category: Category::Feature,

		Severity: Severity::Error,

		Message: "Feature '{FeatureName}' is not available",

		gRPC: 9,

		gRPC_Name: "FAILED_PRECONDITION",

		HTTP: 503,

		Tauri: "FEATURE_NOT_AVAILABLE",

		RPC: "FAILED_PRECONDITION",
	},
	Struct {
		Code: "common.provider.registration",

		Variant: "ProviderRegistration",

		From_Enum: "ProviderRegistration",

		To_Enum: "ProviderRegistration",

		Shape: Shape::Struct,

		Fields: &["ProviderType", "Reason"],

		Legacy: "",

		Category: Category::Provider,

		Severity: Severity::Error,

		Message: "Language provider registration failed for '{ProviderType}': {Reason}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "PROVIDER_REGISTRATION_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.provider.invocation",

		Variant: "ProviderInvocation",

		From_Enum: "ProviderInvocation",

		To_Enum: "ProviderInvocation",

		Shape: Shape::Struct,

		Fields: &["ProviderIdentifier", "Reason"],

		Legacy: "",

		Category: Category::Provider,

		Severity: Severity::Error,

		Message: "Language provider '{ProviderIdentifier}' invocation failed: {Reason}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "PROVIDER_INVOCATION_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.test.run-not-found",

		Variant: "TestRunNotFound",

		From_Enum: "TestRunNotFound",

		To_Enum: "TestRunNotFound",

		Shape: Shape::Struct,

		Fields: &["RunIdentifier"],

		Legacy: "",

		Category: Category::Test,

		Severity: Severity::Error,

		Message: "Test run '{RunIdentifier}' not found",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "TEST_RUN_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.test.controller-not-found",

		Variant: "TestControllerNotFound",

		From_Enum: "TestControllerNotFound",

		To_Enum: "TestControllerNotFound",

		Shape: Shape::Struct,

		Fields: &["ControllerIdentifier"],

		Legacy: "",

		Category: Category::Test,

		Severity: Severity::Error,

		Message: "Test controller '{ControllerIdentifier}' not found",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "TEST_CONTROLLER_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.view.provider-not-found",

		Variant: "TreeViewProviderNotFound",

		From_Enum: "TreeViewProviderNotFound",

		To_Enum: "TreeViewProviderNotFound",

		Shape: Shape::Struct,

		Fields: &["ViewIdentifier"],

		Legacy: "",

		Category: Category::View,

		Severity: Severity::Error,

		Message: "TreeView provider not found for view ID '{ViewIdentifier}'",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "TREE_VIEW_PROVIDER_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.webview.not-found",

		Variant: "WebviewNotFound",

		From_Enum: "WebviewNotFound",

		To_Enum: "WebviewNotFound",

		Shape: Shape::Struct,

		Fields: &["Handle"],

		Legacy: "",

		Category: Category::View,

		Severity: Severity::Error,

		Message: "Webview '{Handle}' not found",

		gRPC: 5,

		gRPC_Name: "NOT_FOUND",

		HTTP: 404,

		Tauri: "WEBVIEW_NOT_FOUND",

		RPC: "NOT_FOUND",
	},
	Struct {
		Code: "common.external-service.failed",

		Variant: "ExternalServiceError",

		From_Enum: "ExternalServiceError",

		To_Enum: "ExternalServiceError",

		Shape: Shape::Struct,

		Fields: &["ServiceName", "Description"],

		Legacy: "",

		Category: Category::External,

		Severity: Severity::Error,

		Message: "External service '{ServiceName}' failed: {Description}",

		gRPC: 14,

		gRPC_Name: "UNAVAILABLE",

		HTTP: 502,

		Tauri: "EXTERNAL_SERVICE_FAILED",

		RPC: "UPSTREAM_FAILED",
	},
	Struct {
		Code: "common.secret.access",

		Variant: "SecretsAccess",

		From_Enum: "SecretsAccess",

		To_Enum: "SecretsAccess",

		Shape: Shape::Struct,

		Fields: &["Key", "Reason"],

		Legacy: "",

		Category: Category::Secret,

		Severity: Severity::Error,

		Message: "Secret access for key '{Key}' failed: {Reason}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "SECRET_ACCESS_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.user-interface.failed",

		Variant: "UserInterfaceInteraction",

		From_Enum: "UserInterfaceInteraction",

		To_Enum: "UserInterfaceInteraction",

		Shape: Shape::Struct,

		Fields: &["Reason"],

		Legacy: "",

		Category: Category::UserInterface,

		Severity: Severity::Error,

		Message: "UserInterface interaction failed: {Reason}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "USER_INTERFACE_FAILED",

		RPC: "INTERNAL",
	},
	Struct {
		Code: "common.serialization.failed",

		Variant: "SerializationError",

		From_Enum: "SerializationError",

		To_Enum: "SerializationError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Serialization,

		Severity: Severity::Error,

		Message: "Serialization or Deserialization error: {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "SERIALIZATION_FAILED",

		RPC: "SERIALIZATION_ERROR",
	},
	Struct {
		Code: "common.internal.unknown",

		Variant: "Unknown",

		From_Enum: "Unknown",

		To_Enum: "Unknown",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "UnhandledError",

		Category: Category::Internal,

		Severity: Severity::Error,

		Message: "An unknown internal error occurred: {Description}",

		gRPC: 2,

		gRPC_Name: "UNKNOWN",

		HTTP: 500,

		Tauri: "UNKNOWN",

		RPC: "UNKNOWN",
	},
	Struct {
		Code: "common.transport.timeout",

		Variant: "Timeout",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "Timeout",

		Category: Category::Transport,

		Severity: Severity::Warn,

		Message: "Operation timed out: {Description}",

		gRPC: 4,

		gRPC_Name: "DEADLINE_EXCEEDED",

		HTTP: 504,

		Tauri: "TRANSPORT_TIMEOUT",

		RPC: "TIMEOUT",
	},
	Struct {
		Code: "common.transport.cancelled",

		Variant: "Cancelled",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Transport,

		Severity: Severity::Warn,

		Message: "Operation cancelled: {Description}",

		gRPC: 1,

		gRPC_Name: "CANCELLED",

		HTTP: 499,

		Tauri: "TRANSPORT_CANCELLED",

		RPC: "CANCELLED",
	},
	Struct {
		Code: "common.transport.unavailable",

		Variant: "Unavailable",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Transport,

		Severity: Severity::Error,

		Message: "Transport is unavailable: {Description}",

		gRPC: 14,

		gRPC_Name: "UNAVAILABLE",

		HTTP: 503,

		Tauri: "TRANSPORT_UNAVAILABLE",

		RPC: "UNAVAILABLE",
	},
	Struct {
		Code: "common.transport.invalid-frame",

		Variant: "InvalidFrame",

		From_Enum: "",

		To_Enum: "SerializationError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Transport,

		Severity: Severity::Error,

		Message: "Invalid RPC frame: {Description}",

		gRPC: 3,

		gRPC_Name: "INVALID_ARGUMENT",

		HTTP: 400,

		Tauri: "RPC_INVALID_FRAME",

		RPC: "INVALID_FRAME",
	},
	Struct {
		Code: "common.rpc.method-not-found",

		Variant: "MethodNotFound",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::RPC,

		Severity: Severity::Error,

		Message: "RPC method '{Method}' not found",

		gRPC: 12,

		gRPC_Name: "UNIMPLEMENTED",

		HTTP: 404,

		Tauri: "RPC_METHOD_NOT_FOUND",

		RPC: "METHOD_NOT_FOUND",
	},
	Struct {
		Code: "common.rpc.handler-failed",

		Variant: "HandlerFailed",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::RPC,

		Severity: Severity::Error,

		Message: "RPC handler for '{Method}' failed: {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "RPC_HANDLER_FAILED",

		RPC: "HANDLER_FAILED",
	},
	Struct {
		Code: "common.tauri.invoke-failed",

		Variant: "InvokeFailed",

		From_Enum: "",

		To_Enum: "IPCError",

		Shape: Shape::Struct,

		Fields: &["Description"],

		Legacy: "",

		Category: Category::Tauri,

		Severity: Severity::Error,

		Message: "Tauri invoke '{Command}' failed: {Description}",

		gRPC: 13,

		gRPC_Name: "INTERNAL",

		HTTP: 500,

		Tauri: "TAURI_INVOKE_FAILED",

		RPC: "INVOKE_FAILED",
	},
];

use super::Struct;

use super::super::Vocabulary::Category::Enum as Category;
use super::super::Vocabulary::Severity::Enum as Severity;
use super::super::Vocabulary::Shape::Enum as Shape;
