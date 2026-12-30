//! # Hosted::ErrorTaxonomy: one authored error-code taxonomy with generated Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `ENTRIES` is the ONE authored error-code table: every row carries a stable
//!   dotted `Code`, a Rust `Variant`, the legacy `Error_Common::Enum` variant
//!   it comes from (`From_Enum`) and converts back to (`To_Enum`), an optional
//!   TS legacy `type` tag (`Legacy`), `Category`, `Severity`, a `{Placeholder}`
//!   `Message` template and its gRPC (`gRPC`/`gRPC_Name`), HTTP (`HTTP`), Tauri
//!   (`Tauri`) and RPC (`RPC`) codes.
//! - `Find` is the exact lookup; `Classify` never fails and resolves an unknown
//!   code to `common.internal.unknown` while `Failure::Raw_Code` keeps the
//!   original text. `Render_Message` fills `{Placeholder}` names and leaves
//!   unknown placeholders untouched.
//! - `Entry` exposes the generated message-catalog columns: `NLS_Key`
//!   (`error.<code>`), `Default_Template`, `Field_Names` (template
//!   placeholders), `Telemetry_Event` (`land:{tier}:error` for Warn/Error,
//!   empty otherwise) and `Log_Tag` (`mountain.<tag>.<event>` -> `<tag>`, else
//!   the first dotted segment). `Hosted::Diagnostic::MessageCatalog` joins
//!   these rows with the diagnostic message rows into one generated catalog.
//! - `From_gRPC`, `From_HTTP`, `From_Tauri` and `From_RPC` are the reverse
//!   mappings from wire codes to the canonical row for that status; unknown
//!   statuses resolve to `common.internal.unknown`.
//! - `Map_Result` and `Map_Error` are the Hosted result/error boundary helpers:
//!   they turn a free-text `Result<T, String>` (or any `Display` error) into a
//!   typed `Failure` with a stable code, category, severity and rendered
//!   message, preserving the original text in `Raw`. `Classify_Text` recognizes
//!   a leading `code: ` prefix and the common
//!   filesystem/transport/serialization phrases before falling back to the
//!   caller's code.
//! - `Render_Rust`, `Render_TypeScript` and `Render_TypeScript_Constants`
//!   render the checked-in typed projections
//!   (`Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs`,
//!   `Element/Common/TypeScript/Function/ErrorTaxonomy.ts` and the compact
//!   `Element/Common/TypeScript/Function/ErrorTaxonomy/Constants.ts`). All are
//!   pure functions of `ENTRIES`; Common's build script regenerates them on
//!   every build with `rerun-if-changed` on this file. The main TypeScript
//!   module imports and re-exports the compact constants module so
//!   constant-only consumers never evaluate the descriptor table or serializer.
//!
//! ## Limits
//!
//! - Pure `std`: no I/O, no clock, no serialization crate; the build script
//!   owns writing the rendered files.
//! - Boundary-only codes (transport, RPC, Tauri) convert to
//!   `Error_Common::Enum` through `IPCError` or `SerializationError`; that
//!   legacy round-trip is intentionally lossy and callers that need the exact
//!   code keep the typed `Code` value.
//! - Messages are human-readable templates, never the identity of an error: the
//!   identity is always `Code`.

/// The stable code every unknown or unmapped error resolves to.
pub const UNKNOWN_CODE:&str = "common.internal.unknown";

/// Coarse error family used for routing, presentation and metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
	Filesystem,

	Configuration,

	Argument,

	Feature,

	State,

	IPC,

	Access,

	Command,

	Provider,

	Test,

	View,

	External,

	Secret,

	UserInterface,

	Serialization,

	Transport,

	RPC,

	Tauri,

	Internal,
}

impl Category {
	/// Every category, in declaration order.
	pub const ALL:[Category; 19] = [
		Category::Filesystem,
		Category::Configuration,
		Category::Argument,
		Category::Feature,
		Category::State,
		Category::IPC,
		Category::Access,
		Category::Command,
		Category::Provider,
		Category::Test,
		Category::View,
		Category::External,
		Category::Secret,
		Category::UserInterface,
		Category::Serialization,
		Category::Transport,
		Category::RPC,
		Category::Tauri,
		Category::Internal,
	];

	/// Canonical lowercase kebab-case category word shared with the TS
	/// projection.
	pub fn As_Str(self) -> &'static str {
		match self {
			Category::Filesystem => "filesystem",

			Category::Configuration => "configuration",

			Category::Argument => "argument",

			Category::Feature => "feature",

			Category::State => "state",

			Category::IPC => "ipc",

			Category::Access => "access",

			Category::Command => "command",

			Category::Provider => "provider",

			Category::Test => "test",

			Category::View => "view",

			Category::External => "external",

			Category::Secret => "secret",

			Category::UserInterface => "user-interface",

			Category::Serialization => "serialization",

			Category::Transport => "transport",

			Category::RPC => "rpc",

			Category::Tauri => "tauri",

			Category::Internal => "internal",
		}
	}
}

/// Severity word shared with the diagnostic primitive (`Diagnostic::Severity`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
	Debug,

	Info,

	Warn,

	Error,
}

impl Severity {
	/// Every severity, in increasing order of importance.
	pub const ALL:[Severity; 4] =
		[Severity::Debug, Severity::Info, Severity::Warn, Severity::Error];

	/// Canonical lowercase severity word used in JSON, text and TS.
	pub fn As_Str(self) -> &'static str {
		match self {
			Severity::Debug => "debug",

			Severity::Info => "info",

			Severity::Warn => "warn",

			Severity::Error => "error",
		}
	}
}

/// Payload shape of the matching `Error_Common::Enum` variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
	/// Single unnamed payload, e.g. `FileSystemNotFound(PathBuf)`.
	Tuple,

	/// Named payload fields, e.g. `FileSystemIO { Path, Description }`.
	Struct,
}

/// One authored row of the taxonomy.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
	/// Stable dotted code, e.g. `common.filesystem.not-found`.
	pub Code:&'static str,

	/// Generated Rust enum variant name, e.g. `FileSystemNotFound`.
	pub Variant:&'static str,

	/// `Error_Common::Enum` variant that converts into this code; empty when
	/// the code is boundary-only and has no direct legacy origin.
	pub From_Enum:&'static str,

	/// `Error_Common::Enum` variant this code converts back to.
	pub To_Enum:&'static str,

	/// Payload shape of the `To_Enum` variant.
	pub Shape:Shape,

	/// Named payload fields of the `To_Enum` variant (empty for tuple
	/// variants).
	pub Fields:&'static [&'static str],

	/// Legacy TS tagged `type` literal, empty when there is none.
	pub Legacy:&'static str,

	/// Coarse error family.
	pub Category:Category,

	/// Severity of the error.
	pub Severity:Severity,

	/// Message template with `{Placeholder}` names.
	pub Message:&'static str,

	/// Numeric gRPC status code.
	pub gRPC:u32,

	/// Canonical gRPC status name.
	pub gRPC_Name:&'static str,

	/// HTTP status code.
	pub HTTP:u16,

	/// Tauri invoke error code.
	pub Tauri:&'static str,

	/// RPC error-frame code.
	pub RPC:&'static str,
}

/// The one authored taxonomy: stable codes, categories, severities, message
/// templates and gRPC/HTTP/Tauri/RPC mappings for every shared error.
pub const ENTRIES:&[Entry] = &[
	Entry {
		Code:"common.filesystem.io",

		Variant:"FileSystemIO",

		From_Enum:"FileSystemIO",

		To_Enum:"FileSystemIO",

		Shape:Shape::Struct,

		Fields:&["Path", "Description"],

		Legacy:"",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"FileSystem I/O error for '{Path}': {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"FS_IO",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.filesystem.not-found",

		Variant:"FileSystemNotFound",

		From_Enum:"FileSystemNotFound",

		To_Enum:"FileSystemNotFound",

		Shape:Shape::Tuple,

		Fields:&[],

		Legacy:"NotFound",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"Resource not found: {Path}",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"FS_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.filesystem.permission-denied",

		Variant:"FileSystemPermissionDenied",

		From_Enum:"FileSystemPermissionDenied",

		To_Enum:"FileSystemPermissionDenied",

		Shape:Shape::Struct,

		Fields:&["Path", "Reason"],

		Legacy:"",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"Permission denied for operation on '{Path}': {Reason}",

		gRPC:7,

		gRPC_Name:"PERMISSION_DENIED",

		HTTP:403,

		Tauri:"FS_PERMISSION_DENIED",

		RPC:"PERMISSION_DENIED",
	},
	Entry {
		Code:"common.filesystem.already-exists",

		Variant:"FileSystemFileExists",

		From_Enum:"FileSystemFileExists",

		To_Enum:"FileSystemFileExists",

		Shape:Shape::Tuple,

		Fields:&[],

		Legacy:"",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"Resource already exists: {Path}",

		gRPC:6,

		gRPC_Name:"ALREADY_EXISTS",

		HTTP:409,

		Tauri:"FS_ALREADY_EXISTS",

		RPC:"ALREADY_EXISTS",
	},
	Entry {
		Code:"common.filesystem.not-directory",

		Variant:"FileSystemNotADirectory",

		From_Enum:"FileSystemNotADirectory",

		To_Enum:"FileSystemNotADirectory",

		Shape:Shape::Tuple,

		Fields:&[],

		Legacy:"",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"Path is not a directory: {Path}",

		gRPC:3,

		gRPC_Name:"INVALID_ARGUMENT",

		HTTP:400,

		Tauri:"FS_NOT_DIRECTORY",

		RPC:"INVALID_ARGUMENT",
	},
	Entry {
		Code:"common.filesystem.is-directory",

		Variant:"FileSystemIsADirectory",

		From_Enum:"FileSystemIsADirectory",

		To_Enum:"FileSystemIsADirectory",

		Shape:Shape::Tuple,

		Fields:&[],

		Legacy:"",

		Category:Category::Filesystem,

		Severity:Severity::Error,

		Message:"Path is a directory (expected a file): {Path}",

		gRPC:3,

		gRPC_Name:"INVALID_ARGUMENT",

		HTTP:400,

		Tauri:"FS_IS_DIRECTORY",

		RPC:"INVALID_ARGUMENT",
	},
	Entry {
		Code:"common.configuration.update",

		Variant:"ConfigurationUpdate",

		From_Enum:"ConfigurationUpdate",

		To_Enum:"ConfigurationUpdate",

		Shape:Shape::Struct,

		Fields:&["Key", "Description"],

		Legacy:"",

		Category:Category::Configuration,

		Severity:Severity::Error,

		Message:"Configuration update error for key '{Key}': {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"CONFIG_UPDATE_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.configuration.load",

		Variant:"ConfigurationLoad",

		From_Enum:"ConfigurationLoad",

		To_Enum:"ConfigurationLoad",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Configuration,

		Severity:Severity::Error,

		Message:"Configuration load error: {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"CONFIG_LOAD_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.argument.invalid",

		Variant:"InvalidArgument",

		From_Enum:"InvalidArgument",

		To_Enum:"InvalidArgument",

		Shape:Shape::Struct,

		Fields:&["ArgumentName", "Reason"],

		Legacy:"",

		Category:Category::Argument,

		Severity:Severity::Error,

		Message:"Invalid argument '{ArgumentName}': {Reason}",

		gRPC:3,

		gRPC_Name:"INVALID_ARGUMENT",

		HTTP:400,

		Tauri:"INVALID_ARGUMENT",

		RPC:"INVALID_ARGUMENT",
	},
	Entry {
		Code:"common.feature.not-implemented",

		Variant:"NotImplemented",

		From_Enum:"NotImplemented",

		To_Enum:"NotImplemented",

		Shape:Shape::Struct,

		Fields:&["FeatureName"],

		Legacy:"",

		Category:Category::Feature,

		Severity:Severity::Error,

		Message:"Feature '{FeatureName}' is not implemented by this build; the lane-owned Element that owns it must provide the behaviour (Common only reports the refusal)",

		gRPC:12,

		gRPC_Name:"UNIMPLEMENTED",

		HTTP:501,

		Tauri:"NOT_IMPLEMENTED",

		RPC:"UNIMPLEMENTED",
	},
	Entry {
		Code:"common.state.lock-poisoned",

		Variant:"StateLockPoisoned",

		From_Enum:"StateLockPoisoned",

		To_Enum:"StateLockPoisoned",

		Shape:Shape::Struct,

		Fields:&["Context"],

		Legacy:"StateLockPoisoned",

		Category:Category::State,

		Severity:Severity::Error,

		Message:"Internal state access error (e.g., lock poisoned): {Context}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"STATE_LOCK_POISONED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.ipc.failed",

		Variant:"IPCError",

		From_Enum:"IPCError",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::IPC,

		Severity:Severity::Error,

		Message:"Inter-process communication error: {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"IPC_FAILED",

		RPC:"IPC_ERROR",
	},
	Entry {
		Code:"common.access.denied",

		Variant:"AccessDenied",

		From_Enum:"AccessDenied",

		To_Enum:"AccessDenied",

		Shape:Shape::Struct,

		Fields:&["Reason"],

		Legacy:"",

		Category:Category::Access,

		Severity:Severity::Error,

		Message:"Access denied: {Reason}",

		gRPC:7,

		gRPC_Name:"PERMISSION_DENIED",

		HTTP:403,

		Tauri:"ACCESS_DENIED",

		RPC:"PERMISSION_DENIED",
	},
	Entry {
		Code:"common.command.execution",

		Variant:"CommandExecution",

		From_Enum:"CommandExecution",

		To_Enum:"CommandExecution",

		Shape:Shape::Struct,

		Fields:&["CommandIdentifier", "Reason"],

		Legacy:"",

		Category:Category::Command,

		Severity:Severity::Error,

		Message:"Command '{CommandIdentifier}' execution failed: {Reason}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"COMMAND_EXECUTION_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.command.not-found",

		Variant:"CommandNotFound",

		From_Enum:"CommandNotFound",

		To_Enum:"CommandNotFound",

		Shape:Shape::Struct,

		Fields:&["Identifier"],

		Legacy:"",

		Category:Category::Command,

		Severity:Severity::Error,

		Message:"Command '{Identifier}' not found",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"COMMAND_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.feature.unavailable",

		Variant:"FeatureNotAvailable",

		From_Enum:"FeatureNotAvailable",

		To_Enum:"FeatureNotAvailable",

		Shape:Shape::Struct,

		Fields:&["FeatureName"],

		Legacy:"",

		Category:Category::Feature,

		Severity:Severity::Error,

		Message:"Feature '{FeatureName}' is not available",

		gRPC:9,

		gRPC_Name:"FAILED_PRECONDITION",

		HTTP:503,

		Tauri:"FEATURE_NOT_AVAILABLE",

		RPC:"FAILED_PRECONDITION",
	},
	Entry {
		Code:"common.provider.registration",

		Variant:"ProviderRegistration",

		From_Enum:"ProviderRegistration",

		To_Enum:"ProviderRegistration",

		Shape:Shape::Struct,

		Fields:&["ProviderType", "Reason"],

		Legacy:"",

		Category:Category::Provider,

		Severity:Severity::Error,

		Message:"Language provider registration failed for '{ProviderType}': {Reason}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"PROVIDER_REGISTRATION_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.provider.invocation",

		Variant:"ProviderInvocation",

		From_Enum:"ProviderInvocation",

		To_Enum:"ProviderInvocation",

		Shape:Shape::Struct,

		Fields:&["ProviderIdentifier", "Reason"],

		Legacy:"",

		Category:Category::Provider,

		Severity:Severity::Error,

		Message:"Language provider '{ProviderIdentifier}' invocation failed: {Reason}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"PROVIDER_INVOCATION_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.test.run-not-found",

		Variant:"TestRunNotFound",

		From_Enum:"TestRunNotFound",

		To_Enum:"TestRunNotFound",

		Shape:Shape::Struct,

		Fields:&["RunIdentifier"],

		Legacy:"",

		Category:Category::Test,

		Severity:Severity::Error,

		Message:"Test run '{RunIdentifier}' not found",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"TEST_RUN_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.test.controller-not-found",

		Variant:"TestControllerNotFound",

		From_Enum:"TestControllerNotFound",

		To_Enum:"TestControllerNotFound",

		Shape:Shape::Struct,

		Fields:&["ControllerIdentifier"],

		Legacy:"",

		Category:Category::Test,

		Severity:Severity::Error,

		Message:"Test controller '{ControllerIdentifier}' not found",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"TEST_CONTROLLER_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.view.provider-not-found",

		Variant:"TreeViewProviderNotFound",

		From_Enum:"TreeViewProviderNotFound",

		To_Enum:"TreeViewProviderNotFound",

		Shape:Shape::Struct,

		Fields:&["ViewIdentifier"],

		Legacy:"",

		Category:Category::View,

		Severity:Severity::Error,

		Message:"TreeView provider not found for view ID '{ViewIdentifier}'",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"TREE_VIEW_PROVIDER_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.webview.not-found",

		Variant:"WebviewNotFound",

		From_Enum:"WebviewNotFound",

		To_Enum:"WebviewNotFound",

		Shape:Shape::Struct,

		Fields:&["Handle"],

		Legacy:"",

		Category:Category::View,

		Severity:Severity::Error,

		Message:"Webview '{Handle}' not found",

		gRPC:5,

		gRPC_Name:"NOT_FOUND",

		HTTP:404,

		Tauri:"WEBVIEW_NOT_FOUND",

		RPC:"NOT_FOUND",
	},
	Entry {
		Code:"common.external-service.failed",

		Variant:"ExternalServiceError",

		From_Enum:"ExternalServiceError",

		To_Enum:"ExternalServiceError",

		Shape:Shape::Struct,

		Fields:&["ServiceName", "Description"],

		Legacy:"",

		Category:Category::External,

		Severity:Severity::Error,

		Message:"External service '{ServiceName}' failed: {Description}",

		gRPC:14,

		gRPC_Name:"UNAVAILABLE",

		HTTP:502,

		Tauri:"EXTERNAL_SERVICE_FAILED",

		RPC:"UPSTREAM_FAILED",
	},
	Entry {
		Code:"common.secret.access",

		Variant:"SecretsAccess",

		From_Enum:"SecretsAccess",

		To_Enum:"SecretsAccess",

		Shape:Shape::Struct,

		Fields:&["Key", "Reason"],

		Legacy:"",

		Category:Category::Secret,

		Severity:Severity::Error,

		Message:"Secret access for key '{Key}' failed: {Reason}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"SECRET_ACCESS_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.user-interface.failed",

		Variant:"UserInterfaceInteraction",

		From_Enum:"UserInterfaceInteraction",

		To_Enum:"UserInterfaceInteraction",

		Shape:Shape::Struct,

		Fields:&["Reason"],

		Legacy:"",

		Category:Category::UserInterface,

		Severity:Severity::Error,

		Message:"UserInterface interaction failed: {Reason}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"USER_INTERFACE_FAILED",

		RPC:"INTERNAL",
	},
	Entry {
		Code:"common.serialization.failed",

		Variant:"SerializationError",

		From_Enum:"SerializationError",

		To_Enum:"SerializationError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Serialization,

		Severity:Severity::Error,

		Message:"Serialization or Deserialization error: {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"SERIALIZATION_FAILED",

		RPC:"SERIALIZATION_ERROR",
	},
	Entry {
		Code:"common.internal.unknown",

		Variant:"Unknown",

		From_Enum:"Unknown",

		To_Enum:"Unknown",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"UnhandledError",

		Category:Category::Internal,

		Severity:Severity::Error,

		Message:"An unknown internal error occurred: {Description}",

		gRPC:2,

		gRPC_Name:"UNKNOWN",

		HTTP:500,

		Tauri:"UNKNOWN",

		RPC:"UNKNOWN",
	},
	Entry {
		Code:"common.transport.timeout",

		Variant:"Timeout",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"Timeout",

		Category:Category::Transport,

		Severity:Severity::Warn,

		Message:"Operation timed out: {Description}",

		gRPC:4,

		gRPC_Name:"DEADLINE_EXCEEDED",

		HTTP:504,

		Tauri:"TRANSPORT_TIMEOUT",

		RPC:"TIMEOUT",
	},
	Entry {
		Code:"common.transport.cancelled",

		Variant:"Cancelled",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Transport,

		Severity:Severity::Warn,

		Message:"Operation cancelled: {Description}",

		gRPC:1,

		gRPC_Name:"CANCELLED",

		HTTP:499,

		Tauri:"TRANSPORT_CANCELLED",

		RPC:"CANCELLED",
	},
	Entry {
		Code:"common.transport.unavailable",

		Variant:"Unavailable",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Transport,

		Severity:Severity::Error,

		Message:"Transport is unavailable: {Description}",

		gRPC:14,

		gRPC_Name:"UNAVAILABLE",

		HTTP:503,

		Tauri:"TRANSPORT_UNAVAILABLE",

		RPC:"UNAVAILABLE",
	},
	Entry {
		Code:"common.transport.invalid-frame",

		Variant:"InvalidFrame",

		From_Enum:"",

		To_Enum:"SerializationError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Transport,

		Severity:Severity::Error,

		Message:"Invalid RPC frame: {Description}",

		gRPC:3,

		gRPC_Name:"INVALID_ARGUMENT",

		HTTP:400,

		Tauri:"RPC_INVALID_FRAME",

		RPC:"INVALID_FRAME",
	},
	Entry {
		Code:"common.rpc.method-not-found",

		Variant:"MethodNotFound",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::RPC,

		Severity:Severity::Error,

		Message:"RPC method '{Method}' not found",

		gRPC:12,

		gRPC_Name:"UNIMPLEMENTED",

		HTTP:404,

		Tauri:"RPC_METHOD_NOT_FOUND",

		RPC:"METHOD_NOT_FOUND",
	},
	Entry {
		Code:"common.rpc.handler-failed",

		Variant:"HandlerFailed",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::RPC,

		Severity:Severity::Error,

		Message:"RPC handler for '{Method}' failed: {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"RPC_HANDLER_FAILED",

		RPC:"HANDLER_FAILED",
	},
	Entry {
		Code:"common.tauri.invoke-failed",

		Variant:"InvokeFailed",

		From_Enum:"",

		To_Enum:"IPCError",

		Shape:Shape::Struct,

		Fields:&["Description"],

		Legacy:"",

		Category:Category::Tauri,

		Severity:Severity::Error,

		Message:"Tauri invoke '{Command}' failed: {Description}",

		gRPC:13,

		gRPC_Name:"INTERNAL",

		HTTP:500,

		Tauri:"TAURI_INVOKE_FAILED",

		RPC:"INVOKE_FAILED",
	},
];

/// Exact lookup by stable code.
pub fn Find(Code:&str) -> Option<&'static Entry> {
	ENTRIES.iter().find(|Each| Each.Code == Code)
}

/// The catch-all row (`common.internal.unknown`).
pub fn Unknown() -> &'static Entry {
	Find(UNKNOWN_CODE)
		.expect("the taxonomy must define common.internal.unknown")
}

/// Resolve a code without failing: an unknown code yields the catch-all row.
pub fn Classify(Code:&str) -> &'static Entry {
	Find(Code).unwrap_or_else(Unknown)
}

/// Fill `{Placeholder}` names in one message template from `Values`; missing
/// names stay verbatim.
pub fn Render_Template(Template:&str, Values:&[(&str, &str)]) -> String {
	let mut Output = String::with_capacity(Template.len());

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		Output.push_str(&Rest[..Open]);

		let After = &Rest[Open + 1..];

		if let Some(Close) = After.find('}') {
			let Name = &After[..Close];

			if !Name.is_empty()
				&& Name
					.chars()
					.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
			{
				if let Some((_, Value)) =
					Values.iter().find(|(Key, _)| *Key == Name)
				{
					Output.push_str(Value);
				} else {
					Output.push('{');

					Output.push_str(Name);

					Output.push('}');
				}

				Rest = &After[Close + 1..];

				continue;
			}
		}

		Output.push('{');

		Rest = After;
	}

	Output.push_str(Rest);

	Output
}

/// Generated Rust formatter accessors appended to the checked-in `Code`
/// projection.
const RUST_MESSAGE_FORMATTERS:&str = r#"
impl Code {
	/// Stable NLS key for the default message template.
	pub fn NLS_Key(self) -> String {
		Hosted::ErrorTaxonomy::NLS_Key(self.As_Str())
	}

	/// Default message template for this code.
	pub fn Default_Template(self) -> &'static str {
		self.Entry().Message
	}

	/// Declared field names of the default template, in first-seen order.
	pub fn Fields(self) -> Vec<&'static str> {
		Hosted::ErrorTaxonomy::Field_Names(self.Entry())
	}

	/// Render the default message template with `{Placeholder}` values; unknown placeholders stay verbatim.
	pub fn Render_Default(self, Values: &[(&str, &str)]) -> String {
		Hosted::ErrorTaxonomy::Render_Message(self.Entry(), Values)
	}

	/// Telemetry event template for this code; empty when it is not telemetry-emitted.
	pub fn Telemetry_Event(self) -> &'static str {
		Hosted::ErrorTaxonomy::Telemetry_Event(self.Severity())
	}

	/// Structured log projection tag for this code.
	pub fn Log_Tag(self) -> &'static str {
		Hosted::ErrorTaxonomy::Log_Tag(self.As_Str())
	}
}

#[cfg(test)]
mod Message_Catalog_Test {

	use super::*;

	#[test]
	fn Formatter_Accessors_Read_The_One_Taxonomy() {
		assert_eq!(
			Code::FileSystemNotFound.NLS_Key(),
			"error.common.filesystem.not-found"
		);

		assert_eq!(
			Code::FileSystemNotFound.Default_Template(),
			"Resource not found: {Path}"
		);

		assert_eq!(
			Code::FileSystemNotFound.Render_Default(&[("Path", "/tmp/a")]),
			"Resource not found: /tmp/a"
		);

		assert_eq!(
			Code::FileSystemNotFound.Telemetry_Event(),
			"land:{tier}:error"
		);

		assert_eq!(Code::FileSystemNotFound.Log_Tag(), "common");

		assert_eq!(Code::FileSystemIO.Fields(), vec!["Path", "Description"]);
	}
}
"#;

/// Generated TypeScript message-catalog helpers appended to the checked-in
/// `ErrorTaxonomy.ts` projection.
const TYPESCRIPT_MESSAGE_CATALOG:&str = r#"
export type ErrorFieldKind = "string" | "integer" | "boolean";

export interface ErrorCatalogFieldDescriptor {
	readonly Name: string;
	readonly Kind: ErrorFieldKind;
	readonly Required: boolean;
}

export interface ErrorCatalogRow {
	readonly Code: string;
	readonly Variant: string;
	readonly Family: "error";
	readonly Severity: ErrorSeverity;
	readonly DefaultTemplate: string;
	readonly Fields: readonly ErrorCatalogFieldDescriptor[];
	readonly NLSKey: string;
	readonly Telemetry: {
		readonly Event: string;
		readonly Tag: string;
		readonly TagProperty: "error_tag";
		readonly MessageProperty: "error_message";
	};
	readonly Log: {
		readonly Event: string;
		readonly Level: ErrorSeverity;
		readonly Tag: string;
	};
}

export function MessageLogTag(Code: string): string {
	const Parts = Code.split(".");
	if (Code.startsWith("mountain.")) return Parts[1] ?? "mountain";
	return Parts[0] ?? "error";
}

export function TemplateFieldDescriptors(Template: string): readonly ErrorCatalogFieldDescriptor[] {
	const Names: string[] = [];
	for (const Match of Template.matchAll(/\{([A-Za-z0-9_]+)\}/g)) {
		const Name = Match[1];
		if (Name !== undefined && !Names.includes(Name)) Names.push(Name);
	}
	return Names.map((Name): ErrorCatalogFieldDescriptor => ({ Name, Kind: "string", Required: true }));
}

export function BuildErrorMessageCatalog(): readonly ErrorCatalogRow[] {
	return ErrorCodes.map((Code: ErrorCode): ErrorCatalogRow => {
		const Descriptor = ErrorTaxonomy[Code];
		const Event = Descriptor.severity === "warn" || Descriptor.severity === "error" ? "land:{tier}:error" : "";
		return {
			Code: Descriptor.code,
			Variant: Descriptor.variant,
			Family: "error",
			Severity: Descriptor.severity,
			DefaultTemplate: Descriptor.messageTemplate,
			Fields: TemplateFieldDescriptors(Descriptor.messageTemplate),
			NLSKey: `error.${Descriptor.code}`,
			Telemetry: { Event, Tag: Descriptor.code, TagProperty: "error_tag", MessageProperty: "error_message" },
			Log: { Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) },
		};
	});
}

export function RenderDefaultErrorMessage(CodeOrDescriptor: ErrorCode | ErrorDescriptor, Values: Readonly<Record<string, string | number | boolean>> = {}): string {
	return RenderErrorMessage(CodeOrDescriptor, Values);
}

export function ErrorNLSKey(Code: ErrorCode): string {
	return `error.${Code}`;
}

export function ProjectErrorTelemetry(Code: ErrorCode, Message: string): { readonly event: string; readonly error_tag: string; readonly error_message: string } | undefined {
	const Descriptor = ErrorTaxonomy[Code];
	if (Descriptor.severity !== "warn" && Descriptor.severity !== "error") return undefined;
	return { event: "land:{tier}:error", error_tag: Descriptor.code, error_message: Message };
}

export function ProjectErrorLog(Code: ErrorCode): { readonly Event: string; readonly Level: ErrorSeverity; readonly Tag: string } {
	const Descriptor = ErrorTaxonomy[Code];
	return { Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) };
}
"#;

/// Fill one entry's default message template; missing names stay verbatim.
pub fn Render_Message(Entry:&Entry, Values:&[(&str, &str)]) -> String {
	Render_Template(Entry.Message, Values)
}

/// Telemetry event template shared by every Warn/Error catalog row.
pub const TELEMETRY_ERROR_EVENT:&str = "land:{tier}:error";

/// Stable NLS key for one error code.
pub fn NLS_Key(Code:&str) -> String { format!("error.{Code}") }

/// Structured log tag for one code: `mountain.<tag>.<event>` yields `<tag>`;
/// every other code yields its first dotted segment.
pub fn Log_Tag(Code:&'static str) -> &'static str {
	if let Some(Rest) = Code.strip_prefix("mountain.") {
		Rest.split('.').next().unwrap_or("mountain")
	} else {
		Code.split('.').next().unwrap_or("error")
	}
}

/// Telemetry event template for one severity: Warn/Error map to the one
/// authored error event; Debug/Info are not telemetry-emitted.
pub fn Telemetry_Event(Severity:Severity) -> &'static str {
	match Severity {
		Severity::Warn | Severity::Error => TELEMETRY_ERROR_EVENT,

		_ => "",
	}
}

/// Distinct `{Placeholder}` names in one template, in first-seen order.
pub fn Template_Placeholders(Template:&'static str) -> Vec<&'static str> {
	let mut Names:Vec<&'static str> = Vec::new();

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		let After = &Rest[Open + 1..];

		if let Some(Close) = After.find('}') {
			let Name = &After[..Close];

			if !Name.is_empty()
				&& Name
					.chars()
					.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
			{
				if !Names.contains(&Name) {
					Names.push(Name);
				}

				Rest = &After[Close + 1..];

				continue;
			}
		}

		Rest = After;
	}

	Names
}

/// Field schema names for one entry: the default template's placeholders in
/// first-seen order.
pub fn Field_Names(Entry:&Entry) -> Vec<&'static str> {
	Template_Placeholders(Entry.Message)
}

/// Whether a template requires one field name.
pub fn Field_Required(Template:&str, Name:&str) -> bool {
	Template.contains(&format!("{{{Name}}}"))
}

impl Entry {
	/// Stable NLS key for this row's default template.
	pub fn NLS_Key(&self) -> String { NLS_Key(self.Code) }

	/// Default message template.
	pub fn Default_Template(&self) -> &'static str { self.Message }

	/// Field schema names for the default template.
	pub fn Field_Names(&self) -> Vec<&'static str> { Field_Names(self) }

	/// Render the default message template with `{Placeholder}` values.
	pub fn Render_Default(&self, Values:&[(&str, &str)]) -> String {
		Render_Message(self, Values)
	}

	/// Telemetry event template for this row.
	pub fn Telemetry_Event(&self) -> &'static str {
		Telemetry_Event(self.Severity)
	}

	/// Structured log tag for this row.
	pub fn Log_Tag(&self) -> &'static str { Log_Tag(self.Code) }
}

/// Classify free text into a taxonomy row: an explicit `code: ` prefix wins,
/// then common filesystem/transport/serialization phrases, then `Fallback`.
pub fn Classify_Text(Text:&str, Fallback:&str) -> &'static Entry {
	if let Some((Prefix, _)) = Text.split_once(": ") {
		if let Some(Entry) = Find(Prefix.trim()) {
			return Entry;
		}
	}

	let Lower = Text.to_ascii_lowercase();

	let Matched = if Lower.contains("invalid frame") {
		Some("common.transport.invalid-frame")
	} else if Lower.contains("not found") || Lower.contains("no such file") {
		Some("common.filesystem.not-found")
	} else if Lower.contains("permission denied")
		|| Lower.contains("access is denied")
	{
		Some("common.filesystem.permission-denied")
	} else if Lower.contains("already exists") {
		Some("common.filesystem.already-exists")
	} else if Lower.contains("timed out")
		|| Lower.contains("timeout")
		|| Lower.contains("deadline")
	{
		Some("common.transport.timeout")
	} else if Lower.contains("cancelled") || Lower.contains("canceled") {
		Some("common.transport.cancelled")
	} else if Lower.contains("not implemented")
		|| Lower.contains("unimplemented")
	{
		Some("common.feature.not-implemented")
	} else if Lower.contains("unavailable") {
		Some("common.transport.unavailable")
	} else if Lower.contains("serializ") || Lower.contains("deserializ") {
		Some("common.serialization.failed")
	} else if Lower.contains("poison") {
		Some("common.state.lock-poisoned")
	} else if Lower.contains("invalid argument") || Lower.contains("invalid") {
		Some("common.argument.invalid")
	} else {
		None
	};

	Matched.map(Classify).unwrap_or_else(|| Classify(Fallback))
}

/// Canonical code for a numeric gRPC status code (unknown -> catch-all).
pub fn gRPC_Fallback(Status:u32) -> &'static str {
	match Status {
		1 | 10 => "common.transport.cancelled",

		2 => "common.internal.unknown",

		3 | 11 => "common.argument.invalid",

		4 => "common.transport.timeout",

		5 => "common.filesystem.not-found",

		6 => "common.filesystem.already-exists",

		7 => "common.filesystem.permission-denied",

		8 | 14 => "common.transport.unavailable",

		9 => "common.feature.unavailable",

		12 => "common.feature.not-implemented",

		13 => "common.internal.unknown",

		15 => "common.serialization.failed",

		16 => "common.access.denied",

		_ => UNKNOWN_CODE,
	}
}

/// Canonical code for an HTTP status code (unknown -> catch-all).
pub fn HTTP_Fallback(Status:u16) -> &'static str {
	match Status {
		400 | 405 | 413 | 415 | 422 => "common.argument.invalid",

		401 | 403 => "common.access.denied",

		404 => "common.filesystem.not-found",

		408 | 504 => "common.transport.timeout",

		409 => "common.filesystem.already-exists",

		429 | 502 | 503 => "common.transport.unavailable",

		499 => "common.transport.cancelled",

		501 => "common.feature.not-implemented",

		500 => "common.internal.unknown",

		_ => UNKNOWN_CODE,
	}
}

/// Resolve a gRPC status code to its canonical row.
pub fn From_gRPC(Status:u32) -> &'static Entry {
	Classify(gRPC_Fallback(Status))
}

/// Resolve an HTTP status code to its canonical row.
pub fn From_HTTP(Status:u16) -> &'static Entry {
	Classify(HTTP_Fallback(Status))
}

/// Resolve a Tauri invoke error code to its row; unknown codes yield catch-all.
pub fn From_Tauri(Code:&str) -> &'static Entry {
	ENTRIES.iter().find(|Each| Each.Tauri == Code).unwrap_or_else(Unknown)
}

/// Resolve an RPC error-frame code to its row; unknown codes yield catch-all.
pub fn From_RPC(Code:&str) -> &'static Entry {
	ENTRIES.iter().find(|Each| Each.RPC == Code).unwrap_or_else(Unknown)
}

/// Typed boundary failure: always carries a stable code, category, severity and
/// a rendered message; `Raw` preserves the original free text when one existed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	/// Stable code from `ENTRIES` (or `common.internal.unknown`).
	pub Code:&'static str,

	/// Coarse error family of `Code`.
	pub Category:Category,

	/// Severity of `Code`.
	pub Severity:Severity,

	/// Message rendered from the entry template or preserved from raw text.
	pub Message:String,

	/// Original text when this failure came from free text or an unknown code.
	pub Raw:Option<String>,

	/// Original unknown code when `Code` is the catch-all and a code was
	/// given.
	pub Raw_Code:Option<String>,
}

impl Failure {
	/// Build a failure from a stable code (unknown codes resolve to the
	/// catch-all and keep the original code in `Raw_Code`).
	pub fn From_Code(Code:&str, Values:&[(&str, &str)]) -> Self {
		match Find(Code) {
			Some(Entry) => {
				Failure {
					Code:Entry.Code,

					Category:Entry.Category,

					Severity:Entry.Severity,

					Message:Entry.Render_Default(Values),

					Raw:None,

					Raw_Code:None,
				}
			},

			None => {
				let Entry = Unknown();

				Failure {
					Code:Entry.Code,

					Category:Entry.Category,

					Severity:Entry.Severity,

					Message:Entry.Render_Default(&[("Description", Code)]),

					Raw:None,

					Raw_Code:Some(Code.to_string()),
				}
			},
		}
	}

	/// Build a failure from free text: `Fallback` supplies the code when the
	/// text carries no recognizable code or phrase; the text is preserved.
	pub fn From_Text(Text:impl Into<String>, Fallback:&str) -> Self {
		let Text = Text.into();

		let Entry = Classify_Text(&Text, Fallback);

		Failure {
			Code:Entry.Code,

			Category:Entry.Category,

			Severity:Entry.Severity,

			Message:Text.clone(),

			Raw:Some(Text),

			Raw_Code:None,
		}
	}
}

/// Map a Hosted-style `Result<T, String>` into `Result<T, Failure>`: the
/// fallback code classifies errors that carry no recognizable code or phrase.
pub fn Map_Result<T>(
	Result:Result<T, String>,

	Fallback:&str,
) -> Result<T, Failure> {
	Result.map_err(|Text| Failure::From_Text(Text, Fallback))
}

/// Map any `Display` error result into `Result<T, Failure>` through the same
/// classification as `Map_Result`.
pub fn Map_Error<T, E:std::fmt::Display>(
	Result:Result<T, E>,

	Fallback:&str,
) -> Result<T, Failure> {
	Result.map_err(|Error| Failure::From_Text(Error.to_string(), Fallback))
}

/// Escape a string as a double-quoted TypeScript string literal.
pub fn TS_String(Value:&str) -> String {
	let mut Output = String::with_capacity(Value.len() + 2);

	Output.push('"');

	for Character in Value.chars() {
		match Character {
			'\\' => Output.push_str("\\\\"),

			'"' => Output.push_str("\\\""),

			'\n' => Output.push_str("\\n"),

			'\r' => Output.push_str("\\r"),

			'\t' => Output.push_str("\\t"),

			Other => Output.push(Other),
		}
	}

	Output.push('"');

	Output
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

/// Render the compact generated TypeScript constants projection: the closed
/// `ErrorCode` value map and union, `UnknownErrorCode` and
/// `RenderMessageTemplate`, without the descriptor table, wire serializer or
/// message catalog. `Render_TypeScript()` imports and re-exports this module
/// so constant-only consumers never evaluate the full taxonomy.
pub fn Render_TypeScript_Constants() -> String {
	let mut Output = String::new();

	Output.push_str("// @generated by Hosted::ErrorTaxonomy from Substrate/Hosted/Source/ErrorTaxonomy.rs; do not edit.\n");

	Output.push_str("/**\n * # Common/TypeScript/Function/ErrorTaxonomy/Constants: generated compact error-code constants\n *\n * @module Common/TypeScript/Function/ErrorTaxonomy/Constants\n *\n * ## Contract\n *\n * - Generated from `Substrate/Hosted/Source/ErrorTaxonomy.rs`; regenerate by building Common, never hand-edit.\n * - `ErrorCode` is the closed union of stable codes and its value projection names every code by its taxonomy variant (`ErrorCode.<Variant>`); `UnknownErrorCode` is the catch-all code.\n * - `RenderMessageTemplate` fills `{Placeholder}` names and leaves unknown placeholders verbatim.\n * - The descriptor table, lookups, status mappings and `SerializeError`/`ParseWireError` live in `ErrorTaxonomy.ts`, which re-exports this module.\n *\n * ## Limits\n *\n * - Carries no descriptor table or serializer; import `ErrorTaxonomy.ts` for those.\n * - Message templates are rendered by name; missing placeholders stay verbatim.\n */\n\n");

	Output.push_str("export const UnknownErrorCode = ");

	Output.push_str(&TS_String(UNKNOWN_CODE));

	Output.push_str(" as const;\n\n");

	Output.push_str("export const ErrorCode = {\n");

	for Entry in ENTRIES {
		Output.push_str("\t");

		Output.push_str(Entry.Variant);

		Output.push_str(": ");

		Output.push_str(&TS_String(Entry.Code));

		Output.push_str(",\n");
	}

	Output.push_str("} as const;\n\n");

	Output.push_str("export type ErrorCode =\n");

	for Entry in ENTRIES {
		Output.push_str("\t| ");

		Output.push_str(&TS_String(Entry.Code));

		Output.push('\n');
	}

	Output.push_str(";\n\n");

	Output.push_str(r#"export function RenderMessageTemplate(Template: string, Values: Readonly<Record<string, string | number | boolean>> = {}): string {
	return Template.replace(/\{([A-Za-z0-9_]+)\}/g, (Whole: string, Name: string): string => (Object.hasOwn(Values, Name) ? String(Values[Name]) : Whole));
}
"#);

	Output
}

/// Render the generated TypeScript projection: closed `ErrorCode` union,
/// descriptor table, wire types, code lookups and the `SerializeError` /
/// `ParseWireError` round-trip boundary serializer.
pub fn Render_TypeScript() -> String {
	let mut Output = String::new();

	Output.push_str("// @generated by Hosted::ErrorTaxonomy from Substrate/Hosted/Source/ErrorTaxonomy.rs; do not edit.\n");

	Output.push_str("/**\n * # Common/TypeScript/Function/ErrorTaxonomy.ts: generated error-code taxonomy projection.\n *\n * @module Common/TypeScript/Function/ErrorTaxonomy\n *\n * ## Contract\n *\n * - Generated from `Substrate/Hosted/Source/ErrorTaxonomy.rs`; regenerate by building Common, never hand-edit.\n * - Re-exports the compact `ErrorCode`/`UnknownErrorCode`/`RenderMessageTemplate` constants from `ErrorTaxonomy/Constants.ts`; `ErrorTaxonomy` maps each to category, severity, message template and gRPC/HTTP/Tauri/RPC codes.\n * - `SerializeError` turns thrown strings, `Error` instances, legacy tagged errors and wire payloads into one `ErrorWire` with a known code; unknown codes resolve to `common.internal.unknown` with `rawCode` preserved.\n * - `ParseWireError` is the inverse and is idempotent for every `ErrorWire`.\n *\n * ## Limits\n *\n * - Message templates are rendered by name; missing placeholders stay verbatim.\n * - Serializer never throws; unknown shapes stringify safely into the fallback code.\n */\n\n");

	Output.push_str("import { RenderMessageTemplate, UnknownErrorCode, type ErrorCode } from \"./ErrorTaxonomy/Constants.js\";\n\n");

	Output.push_str("export * from \"./ErrorTaxonomy/Constants.js\";\n\n");

	Output.push_str("export type ErrorCategory =\n");

	for Category in Category::ALL {
		Output.push_str("\t| ");

		Output.push_str(&TS_String(Category.As_Str()));

		Output.push('\n');
	}

	Output.push_str(";\n\n");

	Output.push_str("export type ErrorSeverity =\n");

	for Severity in Severity::ALL {
		Output.push_str("\t| ");

		Output.push_str(&TS_String(Severity.As_Str()));

		Output.push('\n');
	}

	Output.push_str(";\n\n");

	Output.push_str("export interface ErrorDescriptor {\n\treadonly code: ErrorCode;\n\treadonly variant: string;\n\treadonly category: ErrorCategory;\n\treadonly severity: ErrorSeverity;\n\treadonly messageTemplate: string;\n\treadonly grpcCode: number;\n\treadonly grpcName: string;\n\treadonly httpStatus: number;\n\treadonly tauriCode: string;\n\treadonly rpcCode: string;\n\treadonly legacyType: string | null;\n}\n\n");

	Output.push_str("export interface ErrorWire {\n\treadonly code: ErrorCode;\n\treadonly category: ErrorCategory;\n\treadonly severity: ErrorSeverity;\n\treadonly message: string;\n\treadonly details?: Readonly<Record<string, string>>;\n\treadonly rawCode?: string;\n}\n\n");

	let mut Pool:Vec<&str> = Vec::new();

	let mut Codes:Vec<u16> = Vec::new();

	let mut Variants:Vec<u16> = Vec::new();

	let mut Categories:Vec<u16> = Vec::new();

	let mut Severities:Vec<u16> = Vec::new();

	let mut Messages:Vec<u16> = Vec::new();

	let mut gRPC_Names:Vec<u16> = Vec::new();

	let mut Tauris:Vec<u16> = Vec::new();

	let mut RPCs:Vec<u16> = Vec::new();

	let mut Legacies:Vec<u16> = Vec::new();

	for Entry in ENTRIES {
		Codes.push(Intern(&mut Pool, Entry.Code));

		Variants.push(Intern(&mut Pool, Entry.Variant));

		Categories.push(Intern(&mut Pool, Entry.Category.As_Str()));

		Severities.push(Intern(&mut Pool, Entry.Severity.As_Str()));

		Messages.push(Intern(&mut Pool, Entry.Message));

		gRPC_Names.push(Intern(&mut Pool, Entry.gRPC_Name));

		Tauris.push(Intern(&mut Pool, Entry.Tauri));

		RPCs.push(Intern(&mut Pool, Entry.RPC));

		Legacies.push(Intern(&mut Pool, Entry.Legacy));
	}

	Output.push_str("const ErrorTaxonomyStrings = [\n");

	for Value in &Pool {
		Output.push_str("\t");

		Output.push_str(&TS_String(Value));

		Output.push_str(",\n");
	}

	Output.push_str("] as const;\n\n");

	Output.push_str("const ErrorTaxonomyColumns: readonly (readonly [number, number, number, number, number, number, number, number, number, number, number])[] = [\n");

	for (Index, Entry) in ENTRIES.iter().enumerate() {
		Output.push_str(&format!(
			"\t[{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}],\n",
			Codes[Index],
			Variants[Index],
			Categories[Index],
			Severities[Index],
			Messages[Index],
			Entry.gRPC,
			gRPC_Names[Index],
			Entry.HTTP,
			Tauris[Index],
			RPCs[Index],
			Legacies[Index]
		));
	}

	Output.push_str("];\n\nexport const ErrorTaxonomy: Readonly<Record<ErrorCode, ErrorDescriptor>> = Object.fromEntries(\n\tErrorTaxonomyColumns.map((Row): [ErrorCode, ErrorDescriptor] => {\n\t\tconst Code = ErrorTaxonomyStrings[Row[0]!]! as ErrorCode;\n\t\treturn [\n\t\t\tCode,\n\t\t\t{\n\t\t\t\tcode: Code,\n\t\t\t\tvariant: ErrorTaxonomyStrings[Row[1]!]!,\n\t\t\t\tcategory: ErrorTaxonomyStrings[Row[2]!]! as ErrorCategory,\n\t\t\t\tseverity: ErrorTaxonomyStrings[Row[3]!]! as ErrorSeverity,\n\t\t\t\tmessageTemplate: ErrorTaxonomyStrings[Row[4]!]!,\n\t\t\t\tgrpcCode: Row[5]!,\n\t\t\t\tgrpcName: ErrorTaxonomyStrings[Row[6]!]!,\n\t\t\t\thttpStatus: Row[7]!,\n\t\t\t\ttauriCode: ErrorTaxonomyStrings[Row[8]!]!,\n\t\t\t\trpcCode: ErrorTaxonomyStrings[Row[9]!]!,\n\t\t\t\tlegacyType: ErrorTaxonomyStrings[Row[10]!]! || null,\n\t\t\t},\n\t\t];\n\t}),\n) as Readonly<Record<ErrorCode, ErrorDescriptor>>;\n\n");

	Output.push_str("export const ErrorCodes: readonly ErrorCode[] = Object.freeze(Object.keys(ErrorTaxonomy) as ErrorCode[]);\n\n");

	Output.push_str("const UnknownDescriptor: ErrorDescriptor = ErrorTaxonomy[UnknownErrorCode];\n\n");

	Output.push_str(r#"export function FindError(Code: string): ErrorDescriptor | undefined {
	return Object.hasOwn(ErrorTaxonomy, Code) ? ErrorTaxonomy[Code as ErrorCode] : undefined;
}

export function ResolveErrorCode(Code: string): ErrorDescriptor {
	return FindError(Code) ?? UnknownDescriptor;
}

export function RenderErrorMessage(CodeOrDescriptor: ErrorCode | ErrorDescriptor, Values: Readonly<Record<string, string | number | boolean>> = {}): string {
	const Template = typeof CodeOrDescriptor === "string" ? ResolveErrorCode(CodeOrDescriptor).messageTemplate : CodeOrDescriptor.messageTemplate;
	return RenderMessageTemplate(Template, Values);
}

"#);
	Output.push_str(
		"const gRPCFallbacks: Readonly<Record<number, ErrorCode>> = {\n",
	);

	for Status in 0..=16u32 {
		let Code = gRPC_Fallback(Status);

		if Find(Code).is_some() && Status != 0 {
			Output.push_str(&format!("\t{}: {},\n", Status, TS_String(Code)));
		}
	}

	Output.push_str("};\n\n");

	Output.push_str(
		"const HTTPFallbacks: Readonly<Record<number, ErrorCode>> = {\n",
	);

	for Status in [
		400u16, 401, 403, 404, 405, 408, 409, 413, 415, 422, 429, 499, 500,
		501, 502, 503, 504,
	] {
		Output.push_str(&format!(
			"\t{}: {},\n",
			Status,
			TS_String(HTTP_Fallback(Status))
		));
	}

	Output.push_str("};\n\n");

	Output.push_str(r#"export function FromgRPCStatus(Status: number): ErrorDescriptor {
	return ResolveErrorCode(gRPCFallbacks[Status] ?? UnknownErrorCode);
}

export function FromHTTPStatus(Status: number): ErrorDescriptor {
	return ResolveErrorCode(HTTPFallbacks[Status] ?? UnknownErrorCode);
}

export function FromTauriCode(Code: string): ErrorDescriptor {
	const Match = ErrorCodes.find((Each: ErrorCode): boolean => ErrorTaxonomy[Each].tauriCode === Code);
	return Match === undefined ? UnknownDescriptor : ErrorTaxonomy[Match];
}

export function FromRPCCode(Code: string): ErrorDescriptor {
	const Match = ErrorCodes.find((Each: ErrorCode): boolean => ErrorTaxonomy[Each].rpcCode === Code);
	return Match === undefined ? UnknownDescriptor : ErrorTaxonomy[Match];
}

export function FromLegacyErrorType(Type: string): ErrorDescriptor {
	const Match = ErrorCodes.find((Each: ErrorCode): boolean => ErrorTaxonomy[Each].legacyType === Type);
	return Match === undefined ? UnknownDescriptor : ErrorTaxonomy[Match];
}

function ReadField(Value: Record<string, unknown>, Key: string): unknown {
	return Value[Key];
}

function StringField(Value: Record<string, unknown>, Key: string): string | undefined {
	const Field = ReadField(Value, Key);
	return typeof Field === "string" && Field.length > 0 ? Field : undefined;
}

function TemplateValues(Value: Record<string, unknown>): Record<string, string> {
	const Values: Record<string, string> = {};
	for (const Key of Object.keys(Value)) {
		const Field = ReadField(Value, Key);
		if (typeof Field === "string" || typeof Field === "number" || typeof Field === "boolean") {
			Values[Key] = String(Field);
		}
	}
	return Values;
}

function CollectDetails(Value: Record<string, unknown>): Record<string, string> | undefined {
	const Nested = ReadField(Value, "details");
	if (Nested === null || typeof Nested !== "object" || Array.isArray(Nested)) {
		return undefined;
	}
	const Details: Record<string, string> = {};
	for (const Key of Object.keys(Nested as Record<string, unknown>)) {
		const Field = (Nested as Record<string, unknown>)[Key];
		if (typeof Field === "string" || typeof Field === "number" || typeof Field === "boolean") {
			Details[Key] = String(Field);
		}
	}
	return Details;
}

function SafeString(Value: unknown): string {
	if (typeof Value === "string") {
		return Value;
	}
	if (Value instanceof Error) {
		return Value.message || Value.name;
	}
	try {
		const Encoded = JSON.stringify(Value);
		if (typeof Encoded === "string") {
			return Encoded;
		}
	} catch {
		// Circular or exotic value: fall through to String().
	}
	try {
		return String(Value);
	} catch {
		return "unknown error";
	}
}

function ClassifyMessage(Message: string, Fallback: ErrorCode): ErrorDescriptor {
	const Lower = Message.toLowerCase();
	if (Lower.includes("invalid frame")) {
		return ResolveErrorCode("common.transport.invalid-frame");
	}
	if (Lower.includes("not found") || Lower.includes("no such file")) {
		return ResolveErrorCode("common.filesystem.not-found");
	}
	if (Lower.includes("permission denied") || Lower.includes("access is denied")) {
		return ResolveErrorCode("common.filesystem.permission-denied");
	}
	if (Lower.includes("already exists")) {
		return ResolveErrorCode("common.filesystem.already-exists");
	}
	if (Lower.includes("timed out") || Lower.includes("timeout") || Lower.includes("deadline")) {
		return ResolveErrorCode("common.transport.timeout");
	}
	if (Lower.includes("cancelled") || Lower.includes("canceled")) {
		return ResolveErrorCode("common.transport.cancelled");
	}
	if (Lower.includes("not implemented") || Lower.includes("unimplemented")) {
		return ResolveErrorCode("common.feature.not-implemented");
	}
	if (Lower.includes("unavailable")) {
		return ResolveErrorCode("common.transport.unavailable");
	}
	if (Lower.includes("serializ") || Lower.includes("deserializ")) {
		return ResolveErrorCode("common.serialization.failed");
	}
	if (Lower.includes("poison")) {
		return ResolveErrorCode("common.state.lock-poisoned");
	}
	if (Lower.includes("invalid")) {
		return ResolveErrorCode("common.argument.invalid");
	}
	return ResolveErrorCode(Fallback);
}

function BuildWire(Descriptor: ErrorDescriptor, Message: string, Details: Record<string, string> | undefined, RawCode: string | undefined): ErrorWire {
	const Wire: { code: ErrorCode; category: ErrorCategory; severity: ErrorSeverity; message: string; details?: Readonly<Record<string, string>>; rawCode?: string } = {
		code: Descriptor.code,
		category: Descriptor.category,
		severity: Descriptor.severity,
		message: Message.length > 0 ? Message : RenderErrorMessage(Descriptor),
	};
	if (Details !== undefined && Object.keys(Details).length > 0) {
		Wire.details = Details;
	}
	if (RawCode !== undefined && RawCode.length > 0) {
		Wire.rawCode = RawCode;
	}
	return Wire;
}

export function SerializeError(Value: unknown, FallbackCode: ErrorCode = UnknownErrorCode): ErrorWire {
	if (Value !== null && typeof Value === "object") {
		const Record = Value as Record<string, unknown>;
		const Raw = StringField(Record, "code");
		const Legacy = StringField(Record, "type");
		const Message = StringField(Record, "message") ?? StringField(Record, "description") ?? StringField(Record, "reason");
		const Details = CollectDetails(Record);
		if (Raw !== undefined) {
			const Descriptor = FindError(Raw);
			if (Descriptor !== undefined) {
				const RawCode = Descriptor.code === UnknownErrorCode ? StringField(Record, "rawCode") : undefined;
				return BuildWire(Descriptor, Message ?? RenderErrorMessage(Descriptor, TemplateValues(Record)), Details, RawCode);
			}
			return BuildWire(UnknownDescriptor, Message ?? Raw, Details, Raw);
		}
		if (Legacy !== undefined) {
			const Descriptor = FromLegacyErrorType(Legacy);
			let Rendered = Message;
			if (Rendered === undefined) {
				const Values = TemplateValues(Record);
				if (Legacy === "NotFound") {
					const ID = StringField(Record, "id");
					Rendered = ID !== undefined ? `Resource not found: ${ID}` : RenderErrorMessage(Descriptor, Values);
				} else if (Legacy === "Timeout") {
					const Milliseconds = ReadField(Record, "ms");
					Rendered = typeof Milliseconds === "number" ? `Operation timed out after ${Milliseconds} ms` : RenderErrorMessage(Descriptor, Values);
				} else if (Legacy === "StateLockPoisoned") {
					const Context = StringField(Record, "context");
					Rendered = RenderErrorMessage(Descriptor, Context !== undefined ? { Context } : Values);
				} else {
					Rendered = RenderErrorMessage(Descriptor, Values);
				}
			}
			return BuildWire(Descriptor, Rendered, Details, undefined);
		}
		if (Message !== undefined) {
			const Descriptor = ClassifyMessage(Message, FallbackCode);
			return BuildWire(Descriptor, Message, Details, undefined);
		}
		return BuildWire(ResolveErrorCode(FallbackCode), SafeString(Value), Details, undefined);
	}
	if (typeof Value === "string") {
		const Text = Value;
		const Separator = Text.indexOf(": ");
		if (Separator > 0) {
			const Descriptor = FindError(Text.slice(0, Separator));
			if (Descriptor !== undefined) {
				const Rest = Text.slice(Separator + 2);
				return BuildWire(Descriptor, Rest.length > 0 ? Rest : RenderErrorMessage(Descriptor), undefined, undefined);
			}
		}
		const Descriptor = ClassifyMessage(Text, FallbackCode);
		return BuildWire(Descriptor, Text, undefined, undefined);
	}
	return BuildWire(ResolveErrorCode(FallbackCode), SafeString(Value), undefined, undefined);
}

export function ParseWireError(Value: unknown): ErrorWire {
	if (typeof Value === "string") {
		try {
			const Parsed: unknown = JSON.parse(Value);
			if (Parsed !== null && typeof Parsed === "object") {
				return SerializeError(Parsed, UnknownErrorCode);
			}
		} catch {
			// Plain thrown string, not JSON.
		}
	}
	return SerializeError(Value, UnknownErrorCode);
}
"#);
	Output.push_str(TYPESCRIPT_MESSAGE_CATALOG);

	Output
}

/// Render the generated Rust projection for the Common crate: the closed `Code`
/// enum, string/entry/status accessors, `Error_Common::Enum` conversions and
/// `Display`/`FromStr`.
pub fn Render_Rust() -> String {
	let mut Output = String::new();

	Output.push_str("// @generated by Hosted::ErrorTaxonomy from Substrate/Hosted/Source/ErrorTaxonomy.rs; do not edit.\n");

	Output.push_str("//! # Common::Generated::ErrorTaxonomy: generated typed error-code projection and Error_Common conversions\n//!\n//! ## Contract\n//!\n//! - `Code` is the closed enum generated from `Hosted::ErrorTaxonomy::ENTRIES`.\n//! - `As_Str`/`From_Str` are exact inverses over `Code::All`; `From_Str` returns `None` for unknown codes and `Classify` in Hosted resolves them to `common.internal.unknown`.\n//! - `From<Error_Common::Enum>` classifies every legacy variant; `From<Code>` maps back, with boundary-only codes degrading to `IPCError` or `SerializationError`.\n//!\n//! ## Limits\n//!\n//! - Generated: edit the taxonomy in `Substrate/Hosted/Source/ErrorTaxonomy.rs` and rebuild Common.\n\n");

	Output.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Code {\n");

	for Entry in ENTRIES {
		Output.push_str("\t");

		Output.push_str(Entry.Variant);

		Output.push_str(",\n\n");
	}

	Output.push_str("}\n\nimpl Code {\n\t/// Every generated code, in taxonomy order.\n\tpub const All: [Code; ");

	Output.push_str(&ENTRIES.len().to_string());

	Output.push_str("] = [\n");

	for Entry in ENTRIES {
		Output.push_str("\t\tCode::");

		Output.push_str(Entry.Variant);

		Output.push_str(",\n");
	}

	Output.push_str("\t];\n\n\t/// Stable dotted code.\n\tpub fn As_Str(self) -> &'static str {\n\t\tmatch self {\n");

	for Entry in ENTRIES {
		Output.push_str(&format!(
			"\t\t\tCode::{} => {},\n",
			Entry.Variant,
			TS_String(Entry.Code)
		));
	}

	Output.push_str("\t\t}\n\t}\n\n\t/// Exact lookup; `None` for an unknown code.\n\tpub fn From_Str(Value: &str) -> Option<Code> {\n\t\tmatch Value {\n");

	for Entry in ENTRIES {
		Output.push_str(&format!(
			"\t\t\t{} => Some(Code::{}),\n",
			TS_String(Entry.Code),
			Entry.Variant
		));
	}

	Output.push_str("\t\t\t_ => None,\n\t\t}\n\t}\n\n\t/// The authored taxonomy row for this code.\n\tpub fn Entry(self) -> &'static Entry {\n\t\tHosted::ErrorTaxonomy::Classify(self.As_Str())\n\t}\n\n\t/// Coarse error family.\n\tpub fn Category(self) -> Category {\n\t\tself.Entry().Category\n\t}\n\n\t/// Severity of this code.\n\tpub fn Severity(self) -> Severity {\n\t\tself.Entry().Severity\n\t}\n\n\t/// Numeric gRPC status code.\n\tpub fn gRPC(self) -> u32 {\n\t\tself.Entry().gRPC\n\t}\n\n\t/// HTTP status code.\n\tpub fn HTTP(self) -> u16 {\n\t\tself.Entry().HTTP\n\t}\n\n\t/// Tauri invoke error code.\n\tpub fn Tauri(self) -> &'static str {\n\t\tself.Entry().Tauri\n\t}\n\n\t/// RPC error-frame code.\n\tpub fn RPC(self) -> &'static str {\n\t\tself.Entry().RPC\n\t}\n\n\t/// Convert to the legacy `Error_Common::Enum`; boundary-only codes degrade to `IPCError` or `SerializationError` carrying this code.\n\tpub fn To_Error(self) -> Enum {\n\t\tmatch self {\n");

	for Entry in ENTRIES {
		if Entry.From_Enum.is_empty() {
			Output.push_str(&format!(
				"\t\t\tCode::{} => Enum::{} {{ Description: self.As_Str().to_string() }},\n",

				Entry.Variant, Entry.To_Enum
			));
		} else if Entry.Shape == Shape::Tuple {
			Output.push_str(&format!(
				"\t\t\tCode::{} => Enum::{}(Default::default()),\n",
				Entry.Variant, Entry.To_Enum
			));
		} else {
			let Fields = Entry
				.Fields
				.iter()
				.map(|Field| format!("{}: Default::default()", Field))
				.collect::<Vec<_>>()
				.join(", ");

			Output.push_str(&format!(
				"\t\t\tCode::{} => Enum::{} {{ {} }},\n",
				Entry.Variant, Entry.To_Enum, Fields
			));
		}
	}

	Output.push_str("\t\t}\n\t}\n}\n\nimpl std::fmt::Display for Code {\n\tfn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n\t\tFormatter.write_str(self.As_Str())\n\t}\n}\n\nimpl std::str::FromStr for Code {\n\ttype Err = String;\n\n\tfn from_str(Value: &str) -> Result<Self, Self::Err> {\n\t\tCode::From_Str(Value).ok_or_else(|| format!(\"unknown error code: {Value}\"))\n\t}\n}\n\nimpl From<Enum> for Code {\n\tfn from(Error: Enum) -> Self {\n\t\tmatch Error {\n");

	for Entry in ENTRIES {
		if Entry.From_Enum.is_empty() {
			continue;
		}

		match Entry.Shape {
			Shape::Tuple => {
				Output.push_str(&format!(
					"\t\t\tEnum::{}(..) => Code::{},\n",
					Entry.From_Enum, Entry.Variant
				))
			},

			Shape::Struct => {
				Output.push_str(&format!(
					"\t\t\tEnum::{} {{ .. }} => Code::{},\n",
					Entry.From_Enum, Entry.Variant
				))
			},
		}
	}

	Output.push_str("\t\t}\n\t}\n}\n\nimpl From<Code> for Enum {\n\tfn from(Code: Code) -> Self {\n\t\tCode.To_Error()\n\t}\n}\n\n");

	Output.push_str("#[cfg(test)]\nmod Test {\n\tuse super::*;\n\n\t#[test]\n\tfn Round_Trips_Every_Code() {\n\t\tfor Each in Code::All {\n\t\t\tlet Text = Each.As_Str();\n\t\t\tassert_eq!(Code::From_Str(Text), Some(Each), \"{Text}\");\n\t\t\tassert_eq!(Text.parse::<Code>(), Ok(Each), \"{Text}\");\n\t\t\tassert_eq!(Each.to_string(), Text);\n\t\t\tassert_eq!(Each.Entry().Code, Text);\n\t\t}\n\t}\n\n\t#[test]\n\tfn Unknown_Code_Is_None_And_Classifies_To_Catch_All() {\n\t\tassert_eq!(Code::From_Str(\"common.no-such-code\"), None);\n\t\tassert!(\"common.no-such-code\".parse::<Code>().is_err());\n\t\tassert_eq!(Hosted::ErrorTaxonomy::Classify(\"common.no-such-code\").Code, Hosted::ErrorTaxonomy::UNKNOWN_CODE);\n\t\tlet Failure = Hosted::ErrorTaxonomy::Failure::From_Code(\"common.no-such-code\", &[]);\n\t\tassert_eq!(Failure.Code, Hosted::ErrorTaxonomy::UNKNOWN_CODE);\n\t\tassert_eq!(Failure.Raw_Code.as_deref(), Some(\"common.no-such-code\"));\n\t}\n\n\t#[test]\n\tfn Maps_Every_Legacy_Variant_And_Round_Trips_Primary_Codes() {\n\t\tfor Each in Code::All {\n\t\t\tlet Legacy: Enum = Each.To_Error();\n\t\t\tlet Back = Code::from(Legacy);\n\t\t\tif Each.Entry().From_Enum.is_empty() {\n\t\t\t\tassert_ne!(Back, Each, \"boundary code {} degrades through the legacy enum\", Each.As_Str());\n\t\t\t} else {\n\t\t\t\tassert_eq!(Back, Each, \"{Each:?}\");\n\t\t\t}\n\t\t}\n\t}\n\n\t#[test]\n\tfn Wraps_Every_Error_Common_Variant() {\n\t\tlet Every = [\n");

	for Entry in ENTRIES {
		if Entry.From_Enum.is_empty() {
			continue;
		}

		let Value = match Entry.Shape {
			Shape::Tuple => {
				format!("Enum::{}(Default::default())", Entry.From_Enum)
			},

			Shape::Struct => {
				let Fields = Entry
					.Fields
					.iter()
					.map(|Field| format!("{}: Default::default()", Field))
					.collect::<Vec<_>>()
					.join(", ");

				format!("Enum::{} {{ {} }}", Entry.From_Enum, Fields)
			},
		};

		Output.push_str(&format!("\t\t\t{},\n", Value));
	}

	Output.push_str("\t\t];\n\t\tlet mut Catch_All = 0;\n\t\tfor Each in Every {\n\t\t\tlet Classified = Code::from(Each);\n\t\t\tif Classified == Code::Unknown {\n\t\t\t\tCatch_All += 1;\n\t\t\t}\n\t\t\tassert_eq!(Code::From_Str(Classified.As_Str()), Some(Classified));\n\t\t}\n\t\tassert_eq!(Catch_All, 1, \"only the legacy Unknown variant maps to the catch-all\");\n\t}\n}\n\nuse std::path::PathBuf;\n\nuse Hosted::ErrorTaxonomy::{Category, Entry, Severity};\n\nuse crate::Error::Common::Enum;\n");

	Output.push_str(RUST_MESSAGE_FORMATTERS);

	Output
}

#[cfg(test)]
mod Test {
	use bbtree::unsync::BBTreeSet;

	use super::*;

	#[test]
	fn Codes_Are_Unique_And_Well_Formed() {
		for (Index, Each) in ENTRIES.iter().enumerate() {
			assert!(Each.Code.starts_with("common."), "{}", Each.Code);

			assert!(
				Each.Code.chars().all(|Character| {
					Character.is_ascii_lowercase()
						|| Character.is_ascii_digit()
						|| Character == '.'
						|| Character == '-'
				}),
				"{}",
				Each.Code
			);

			assert!(!Each.Variant.is_empty(), "{}", Each.Code);

			assert!(
				Each.Message.contains('{') || !Each.Message.is_empty(),
				"{}",
				Each.Code
			);

			for Other in &ENTRIES[Index + 1..] {
				assert_ne!(Each.Code, Other.Code, "duplicate code");

				assert_ne!(Each.Variant, Other.Variant, "duplicate variant");
			}
		}

		assert_eq!(
			Find(UNKNOWN_CODE).map(|Each| Each.Variant),
			Some("Unknown")
		);
	}

	#[test]
	fn Every_Legacy_Variant_Maps_Once_And_Round_Trips() {
		for Each in ENTRIES {
			if Each.From_Enum.is_empty() {
				continue;
			}

			assert_eq!(Each.From_Enum, Each.To_Enum, "{}", Each.Code);

			let Origins = ENTRIES
				.iter()
				.filter(|Other| Other.From_Enum == Each.From_Enum)
				.count();

			assert_eq!(Origins, 1, "{} has {Origins} origins", Each.From_Enum);
		}
	}

	#[test]
	fn Unknown_Code_Classifies_To_Catch_All_And_Preserves_Raw() {
		assert!(Find("common.no-such-code").is_none());

		let Entry = Classify("common.no-such-code");

		assert_eq!(Entry.Code, UNKNOWN_CODE);

		let Failure = Failure::From_Code("common.no-such-code", &[]);

		assert_eq!(Failure.Code, UNKNOWN_CODE);

		assert_eq!(Failure.Raw_Code.as_deref(), Some("common.no-such-code"));

		assert_eq!(Failure.Category, Category::Internal);
	}

	#[test]
	fn Message_Templates_Fill_Names_And_Keep_Unknown_Placeholders() {
		let Entry = Find("common.filesystem.not-found").unwrap();

		assert_eq!(
			Render_Message(Entry, &[("Path", "/tmp/a")]),
			"Resource not found: /tmp/a"
		);

		assert_eq!(Render_Message(Entry, &[]), "Resource not found: {Path}");

		let Entry = Find("common.argument.invalid").unwrap();

		assert_eq!(
			Render_Message(
				Entry,
				&[("ArgumentName", "Count"), ("Reason", "must be positive")]
			),
			"Invalid argument 'Count': must be positive"
		);
	}

	#[test]
	fn Wire_Mappings_Resolve_Each_Entry_And_Unknown_Statuses_To_Catch_All() {
		let mut Tauri_Codes = BBTreeSet::new();

		for Each in ENTRIES {
			assert!(Find(gRPC_Fallback(Each.gRPC)).is_some(), "{}", Each.Code);

			assert_eq!(
				From_gRPC(Each.gRPC).Code,
				Classify(gRPC_Fallback(Each.gRPC)).Code,
				"{}",
				Each.Code
			);

			assert!(
				Tauri_Codes.insert(Each.Tauri),
				"duplicate Tauri code {}",
				Each.Tauri
			);

			assert_eq!(
				From_Tauri(Each.Tauri).Tauri,
				Each.Tauri,
				"{}",
				Each.Code
			);

			assert_eq!(From_RPC(Each.RPC).RPC, Each.RPC, "{}", Each.Code);

			assert!((100..=599).contains(&Each.HTTP), "{}", Each.Code);

			assert!(Each.gRPC <= 16, "{}", Each.Code);
		}

		assert_eq!(From_gRPC(99).Code, UNKNOWN_CODE);

		assert_eq!(From_HTTP(599).Code, UNKNOWN_CODE);

		assert_eq!(From_Tauri("NO_SUCH_TAURI_CODE").Code, UNKNOWN_CODE);

		assert_eq!(From_RPC("NO_SUCH_RPC_CODE").Code, UNKNOWN_CODE);

		assert_eq!(From_gRPC(5).Code, "common.filesystem.not-found");

		assert_eq!(From_HTTP(404).Code, "common.filesystem.not-found");

		assert_eq!(From_HTTP(504).Code, "common.transport.timeout");
	}

	#[test]
	fn Boundary_Helpers_Never_Return_Free_Text_Only() {
		let Mapped = Map_Result::<()>(
			Err("No such file or directory (os error 2)".to_string()),
			UNKNOWN_CODE,
		)
		.unwrap_err();

		assert_eq!(Mapped.Code, "common.filesystem.not-found");

		assert_eq!(
			Mapped.Raw.as_deref(),
			Some("No such file or directory (os error 2)")
		);

		assert_eq!(Mapped.Category, Category::Filesystem);

		let Prefixed = Failure::From_Text(
			"common.transport.timeout: deadline reached",
			"common.internal.unknown",
		);

		assert_eq!(Prefixed.Code, "common.transport.timeout");

		assert_eq!(
			Prefixed.Message,
			"common.transport.timeout: deadline reached"
		);

		let Fallback = Map_Error::<(), std::fmt::Error>(
			Err(std::fmt::Error),
			"common.rpc.handler-failed",
		)
		.unwrap_err();

		assert_eq!(Fallback.Code, "common.rpc.handler-failed");

		assert_eq!(
			Fallback.Raw.as_deref(),
			Some("an error occurred when formatting an argument")
		);

		let Unknown = Failure::From_Text(
			"something entirely unexpected",
			"common.internal.unknown",
		);

		assert_eq!(Unknown.Code, UNKNOWN_CODE);

		assert_eq!(
			Unknown.Raw.as_deref(),
			Some("something entirely unexpected")
		);
	}

	#[test]
	fn Renders_Deterministic_Projections_With_Every_Code() {
		let TypeScript = Render_TypeScript();

		let TypeScript_Constants = Render_TypeScript_Constants();

		let Rust = Render_Rust();

		assert_eq!(TypeScript, Render_TypeScript());

		assert_eq!(TypeScript_Constants, Render_TypeScript_Constants());

		assert_eq!(Rust, Render_Rust());

		assert!(TypeScript_Constants.contains("export type ErrorCode ="));

		assert!(
			TypeScript_Constants
				.contains("export function RenderMessageTemplate")
		);

		assert!(!TypeScript_Constants.contains("export const ErrorTaxonomy"));

		assert!(
			TypeScript
				.contains("export * from \"./ErrorTaxonomy/Constants.js\"")
		);

		assert!(TypeScript.contains("import { RenderMessageTemplate, UnknownErrorCode, type ErrorCode } from \"./ErrorTaxonomy/Constants.js\""));

		assert!(!TypeScript.contains("export function RenderMessageTemplate"));

		assert!(!TypeScript.contains("export const ErrorCode = {"));

		assert!(TypeScript.contains("export function SerializeError"));

		assert!(TypeScript.contains("export function ParseWireError"));

		assert!(Rust.contains("pub enum Code {"));

		assert!(Rust.contains("impl From<Enum> for Code"));

		assert!(Rust.contains("impl From<Code> for Enum"));

		for Each in ENTRIES {
			assert!(
				TypeScript.contains(&format!("\t{},", TS_String(Each.Code))),
				"{}",
				Each.Code
			);

			assert!(
				TypeScript.contains(&format!(
					"\"{}\" => Some(Code::{})",
					Each.Code, Each.Variant
				)) || Rust.contains(&format!(
					"\"{}\" => Some(Code::{})",
					Each.Code, Each.Variant
				)),
				"{}",
				Each.Code
			);

			assert!(
				Rust.contains(&format!(
					"Code::{} => \"{}\"",
					Each.Variant, Each.Code
				)),
				"{}",
				Each.Code
			);
		}
	}
}
