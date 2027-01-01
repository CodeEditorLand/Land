//! # Hosted::Environment::Vocabulary: the one typed vocabulary of environment-variable names
//!
//! ## Contract
//!
//! - `Class`: the closed classification of an environment-variable name:
//!   `Registry` (a `Registry::Rows()` row with a generated accessor),
//!   `External` (an upstream/third-party build-tool variable declared by the
//!   land-config inventory), `Derived` (a build-computed overlay key owned by
//!   its consumer) or `Unknown`.
//! - `External_Row` / `External_Rows()`: every inventory variable once, in
//!   land-config layer and entry order, with its layer, type, description,
//!   config path, default, allowed values and sensitivity.
//! - `Derived_Row` / `Derived_Rows()`: every derived overlay key
//!   (`CargoFeatures`, `Skip`, `Mute`, `Wire`) with its owning consumer and
//!   description.
//! - `Classify(Name)` and `Known(Name)`: the one classification every consumer
//!   uses instead of a local key list; `Validate()` checks vocabulary
//!   uniqueness, identifier shape and that no derived key collides with a
//!   registry or external row.
//! - `MUST` be the only authored vocabulary for inventory rows and derived
//!   overlay keys; the `Template::EnvironmentLayerDescriptor` layout renders
//!   the inventory from `External_Rows()` and validates `.env.Land*` keys
//!   through `Known`.
//!
//! ## Limits
//!
//! - Vocabulary classification only; it does not read the process environment
//!   or values. `Registry` owns generated accessors, `Read` owns raw reads and
//!   the layer descriptor owns projected values and layout.
//!
//! Schema index: `Vocabulary` declares the classification, external inventory
//! rows, derived overlay rows and the vocabulary validation predicate.

/// How an environment-variable name is classified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
	/// A `Registry::Rows()` row with a generated accessor.
	Registry,

	/// An upstream/third-party build-tool variable declared by the land-config
	/// inventory.
	External,

	/// A build-computed overlay key owned by its consumer.
	Derived,

	/// A name no vocabulary owner declares.
	Unknown,
}

/// One external/upstream build-tool variable declared by the land-config
/// inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct External_Row {
	/// The exact environment-variable name.
	pub Name: &'static str,

	/// The land-config inventory layer key that groups the row.
	pub Layer: &'static str,

	/// The declared value type (`string`, `boolean`, ...).
	pub Kind: &'static str,

	/// The one-line description.
	pub Description: &'static str,

	/// The configuration path that sets the variable, when declared.
	pub Config_Path: Option<&'static str>,

	/// The default value, when declared.
	pub Default: Option<&'static str>,

	/// The allowed values, empty when unconstrained.
	pub Values: &'static [&'static str],

	/// Whether the variable carries a secret.
	pub Sensitive: bool,
}

/// One build-derived overlay key computed from other inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Derived_Row {
	/// The exact environment-variable name.
	pub Name: &'static str,

	/// The consumer that computes and publishes the key.
	pub Owner: &'static str,

	/// The one-line description.
	pub Description: &'static str,
}

/// Every external/upstream inventory variable in layer and entry order.
pub fn External_Rows() -> &'static [External_Row] {
	static ROWS: &[External_Row] = &[
		External_Row {
			Name: "ANDROID_HOME",

			Layer: "android",

			Kind: "string",

			Description: "Android SDK home directory",

			Config_Path: Some("android.sdk_home"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "ANDROID_NDK",

			Layer: "android",

			Kind: "string",

			Description: "Android NDK path",

			Config_Path: Some("android.ndk_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "ANDROID_NDK_ROOT",

			Layer: "android",

			Kind: "string",

			Description: "Android NDK root directory",

			Config_Path: Some("android.ndk_root"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "ANDROID_STANDALONE_TOOLCHAIN",

			Layer: "android",

			Kind: "string",

			Description: "Standalone toolchain path",

			Config_Path: Some("android.toolchain"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "JAVA_HOME",

			Layer: "android",

			Kind: "string",

			Description: "Java home directory",

			Config_Path: Some("android.java_home"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "NDK_HOME",

			Layer: "android",

			Kind: "string",

			Description: "NDK home directory",

			Config_Path: Some("android.ndk_home"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "API_KEY",

			Layer: "api",

			Kind: "string",

			Description: "API key",

			Config_Path: Some("api.key"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "API_PRIVATE_KEYS_DIR",

			Layer: "api",

			Kind: "string",

			Description: "Private keys directory",

			Config_Path: Some("api.private_keys_dir"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "API_URL",

			Layer: "api",

			Kind: "string",

			Description: "API endpoint URL",

			Config_Path: Some("api.url"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MAX",

			Layer: "api",

			Kind: "string",

			Description: "Max tokens",

			Config_Path: Some("api.max_tokens"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MODEL",

			Layer: "api",

			Kind: "string",

			Description: "AI model name",

			Config_Path: Some("api.model"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "STREAM",

			Layer: "api",

			Kind: "string",

			Description: "Streaming enabled",

			Config_Path: Some("api.stream"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TEMPERATURE",

			Layer: "api",

			Kind: "string",

			Description: "AI temperature setting",

			Config_Path: Some("api.temperature"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TOP_P",

			Layer: "api",

			Kind: "string",

			Description: "AI top P setting",

			Config_Path: Some("api.top_p"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "APPLE_API_ISSUER",

			Layer: "apple",

			Kind: "string",

			Description: "Apple API issuer ID",

			Config_Path: Some("apple.api_issuer"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_API_KEY",

			Layer: "apple",

			Kind: "string",

			Description: "Apple API key",

			Config_Path: Some("apple.api_key"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_API_KEY_PATH",

			Layer: "apple",

			Kind: "string",

			Description: "Path to API key file",

			Config_Path: Some("apple.api_key_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "APPLE_CERTIFICATE",

			Layer: "apple",

			Kind: "string",

			Description: "Base64 encoded certificate",

			Config_Path: Some("apple.certificate"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_CERTIFICATE_PASSWORD",

			Layer: "apple",

			Kind: "string",

			Description: "Certificate password",

			Config_Path: Some("apple.certificate_password"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_DEVELOPMENT_TEAM",

			Layer: "apple",

			Kind: "string",

			Description: "Development team ID",

			Config_Path: Some("apple.development_team"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "APPLE_ID",

			Layer: "apple",

			Kind: "string",

			Description: "Apple ID email",

			Config_Path: Some("apple.id"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_PASSWORD",

			Layer: "apple",

			Kind: "string",

			Description: "Apple ID app-specific password",

			Config_Path: Some("apple.password"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "APPLE_PROVIDER_SHORT_NAME",

			Layer: "apple",

			Kind: "string",

			Description: "Provider short name",

			Config_Path: Some("apple.provider_short_name"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "APPLE_SIGNING_IDENTITY",

			Layer: "apple",

			Kind: "string",

			Description: "Signing identity",

			Config_Path: Some("apple.signing_identity"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "APPLE_TEAM_ID",

			Layer: "apple",

			Kind: "string",

			Description: "Team ID",

			Config_Path: Some("apple.team_id"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "Dependency",

			Layer: "build_config",

			Kind: "string",

			Description: "Dependency source (org/repo format)",

			Config_Path: Some("dependency.source"),

			Default: Some("Microsoft/VSCode"),

			Values: &[
				"Microsoft/VSCode",
				"tauri-apps/tauri",
				"CodeEditorLand/Editor",
			],

			Sensitive: false,
		},
		External_Row {
			Name: "Level",

			Layer: "build_config",

			Kind: "string",

			Description: "Build output log level",

			Config_Path: Some("build.log_level"),

			Default: Some("silent"),

			Values: &["silent", "info", "debug", "trace"],

			Sensitive: false,
		},
		External_Row {
			Name: "Browser",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable Browser workbench build",

			Config_Path: Some("workbench.type.browser"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "BrowserProxy",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable Browser workbench with Mountain proxy",

			Config_Path: Some("workbench.type.browser_proxy"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Bundle",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable bundling of distribution packages",

			Config_Path: Some("build.bundle"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Clean",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Perform clean build (remove artifacts)",

			Config_Path: Some("build.clean"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Compile",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable compilation step",

			Config_Path: Some("build.compile"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Debug",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable debug build mode",

			Config_Path: Some("build.debug"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Electron",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable Electron workbench build",

			Config_Path: Some("workbench.type.electron"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Mountain",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable Mountain workbench build (RECOMMENDED)",

			Config_Path: Some("workbench.type.mountain"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "Wind",

			Layer: "build_flags",

			Kind: "boolean",

			Description: "Enable Wind workbench build",

			Config_Path: Some("workbench.type.wind"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "CI",

			Layer: "ci",

			Kind: "string",

			Description: "CI environment flag",

			Config_Path: Some("ci.enabled"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "CMAKE",

			Layer: "ci",

			Kind: "string",

			Description: "CMake configuration",

			Config_Path: Some("ci.cmake"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "OUT_DIR",

			Layer: "ci",

			Kind: "string",

			Description: "Output directory",

			Config_Path: Some("ci.out_dir"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_BUNDLE_ID_PREFIX",

			Layer: "mountain",

			Kind: "string",

			Description: "Bundle identifier prefix",

			Config_Path: Some("mountain.bundle_prefix"),

			Default: Some("land.editor.binary"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_CONNECTION_TIMEOUT",

			Layer: "mountain",

			Kind: "string",

			Description: "Connection timeout in milliseconds",

			Config_Path: Some("mountain.connection_timeout"),

			Default: Some("30000"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_DIR",

			Layer: "mountain",

			Kind: "string",

			Description: "Mountain project directory",

			Config_Path: Some("mountain.directory"),

			Default: Some("Element/Mountain"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_ENABLE_TLS",

			Layer: "mountain",

			Kind: "string",

			Description: "Enable TLS for gRPC",

			Config_Path: Some("mountain.enable_tls"),

			Default: Some("false"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_HEALTH_CHECK_PERIOD",

			Layer: "mountain",

			Kind: "string",

			Description: "Health check period in milliseconds",

			Config_Path: Some("mountain.health_check_period"),

			Default: Some("30000"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_HOST",

			Layer: "mountain",

			Kind: "string",

			Description: "Mountain gRPC host",

			Config_Path: Some("mountain.host"),

			Default: Some("localhost"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_MAX_RETRIES",

			Layer: "mountain",

			Kind: "string",

			Description: "Maximum connection retries",

			Config_Path: Some("mountain.max_retries"),

			Default: Some("3"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_ORIGINAL_BASE_NAME",

			Layer: "mountain",

			Kind: "string",

			Description: "Mountain base name for product naming",

			Config_Path: Some("mountain.base_name"),

			Default: Some("Mountain"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MOUNTAIN_PORT",

			Layer: "mountain",

			Kind: "string",

			Description: "Mountain gRPC port",

			Config_Path: Some("mountain.port"),

			Default: Some("50051"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "NODE_ENV",

			Layer: "node",

			Kind: "string",

			Description: "Node.js environment",

			Config_Path: Some("node.environment"),

			Default: Some("development"),

			Values: &["development", "production", "test"],

			Sensitive: false,
		},
		External_Row {
			Name: "NODE_OPTIONS",

			Layer: "node",

			Kind: "string",

			Description: "Node.js CLI options",

			Config_Path: Some("node.options"),

			Default: Some("--max-old-space-size=16384"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "NODE_VERSION",

			Layer: "node",

			Kind: "string",

			Description: "Node.js version for sidecar bundling",

			Config_Path: Some("node.version"),

			Default: Some("22"),

			Values: &["22", "20", "18"],

			Sensitive: false,
		},
		External_Row {
			Name: "AIR_LOG_DIR",

			Layer: "other",

			Kind: "string",

			Description: "AIR log directory",

			Config_Path: Some("other.air_log_dir"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "AIR_LOG_FILE",

			Layer: "other",

			Kind: "string",

			Description: "AIR log file path",

			Config_Path: Some("other.air_log_file"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "AIR_LOG_JSON",

			Layer: "other",

			Kind: "string",

			Description: "AIR JSON logging",

			Config_Path: Some("other.air_log_json"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "JAEGER_VERSION",

			Layer: "other",

			Kind: "string",

			Description: "Jaeger version",

			Config_Path: Some("other.jaeger_version"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "VITE_CJS_TRACE",

			Layer: "other",

			Kind: "string",

			Description: "Vite CJS trace",

			Config_Path: Some("other.vite_cjs_trace"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "VSCODE_APP_ROOT",

			Layer: "other",

			Kind: "string",

			Description: "VSCode app root",

			Config_Path: Some("other.vscode_app_root"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "MACOSX_DEPLOYMENT_TARGET",

			Layer: "rust",

			Kind: "string",

			Description: "macOS deployment target version",

			Config_Path: Some("rust.macos_deployment_target"),

			Default: Some("10.13"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "RUST_BACKTRACE",

			Layer: "rust",

			Kind: "string",

			Description: "Rust backtrace mode",

			Config_Path: Some("rust.backtrace"),

			Default: Some("0"),

			Values: &["0", "1", "full"],

			Sensitive: false,
		},
		External_Row {
			Name: "RUST_LOG",

			Layer: "rust",

			Kind: "string",

			Description: "Rust logging level",

			Config_Path: Some("rust.log_level"),

			Default: Some("info"),

			Values: &["error", "warn", "info", "debug", "trace"],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ANDROID_PROJECT_PATH",

			Layer: "tauri",

			Kind: "string",

			Description: "Android project path",

			Config_Path: Some("tauri.android_project_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_BUNDLER_WIX_FIPS_COMPLIANT",

			Layer: "tauri",

			Kind: "string",

			Description: "WiX FIPS compliance",

			Config_Path: Some("tauri.wix_fips_compliant"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_CLI_CONFIG_DEPTH",

			Layer: "tauri",

			Kind: "string",

			Description: "Config search depth",

			Config_Path: Some("tauri.config_depth"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_CLI_NO_DEV_SERVER_WAIT",

			Layer: "tauri",

			Kind: "string",

			Description: "Skip dev server wait",

			Config_Path: Some("tauri.no_dev_server_wait"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_CLI_PORT",

			Layer: "tauri",

			Kind: "string",

			Description: "Tauri CLI port",

			Config_Path: Some("tauri.cli_port"),

			Default: Some("3000"),

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_CLI_WATCHER_IGNORE_FILENAME",

			Layer: "tauri",

			Kind: "string",

			Description: "Watcher ignore filename",

			Config_Path: Some("tauri.watcher_ignore_file"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_DEV_HOST",

			Layer: "tauri",

			Kind: "string",

			Description: "Development server host",

			Config_Path: Some("tauri.dev_host"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_DEV_ROOT_CERTIFICATE_PATH",

			Layer: "tauri",

			Kind: "string",

			Description: "Root certificate path for dev server",

			Config_Path: Some("tauri.dev_cert_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_ARCH",

			Layer: "tauri",

			Kind: "string",

			Description: "Target architecture",

			Config_Path: Some("tauri.arch"),

			Default: None,

			Values: &["x86_64", "aarch64", "arm"],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_DEBUG",

			Layer: "tauri",

			Kind: "string",

			Description: "Tauri debug mode",

			Config_Path: Some("tauri.debug"),

			Default: None,

			Values: &["true", "false"],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_FAMILY",

			Layer: "tauri",

			Kind: "string",

			Description: "OS family",

			Config_Path: Some("tauri.family"),

			Default: None,

			Values: &["unix", "windows"],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_PLATFORM",

			Layer: "tauri",

			Kind: "string",

			Description: "Target platform",

			Config_Path: Some("tauri.platform"),

			Default: None,

			Values: &["darwin", "linux", "win32", "android", "ios"],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_PLATFORM_VERSION",

			Layer: "tauri",

			Kind: "string",

			Description: "Platform version",

			Config_Path: Some("tauri.platform_version"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_ENV_TARGET_TRIPLE",

			Layer: "tauri",

			Kind: "string",

			Description: "Target triple (e.g., x86_64-apple-darwin)",

			Config_Path: Some("tauri.target_triple"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_IOS_PROJECT_PATH",

			Layer: "tauri",

			Kind: "string",

			Description: "iOS project path",

			Config_Path: Some("tauri.ios_project_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_LINUX_AYATANA_APPINDICATOR",

			Layer: "tauri",

			Kind: "string",

			Description: "Linux Ayatana appindicator support",

			Config_Path: Some("tauri.linux_appindicator"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_SIGNING_PRIVATE_KEY",

			Layer: "tauri",

			Kind: "string",

			Description: "Tauri signing private key",

			Config_Path: Some("tauri.signing.private_key"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "TAURI_SIGNING_PRIVATE_KEY_PASSWORD",

			Layer: "tauri",

			Kind: "string",

			Description: "Signing key password",

			Config_Path: Some("tauri.signing.key_password"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "TAURI_SIGNING_RPM_KEY",

			Layer: "tauri",

			Kind: "string",

			Description: "RPM signing key",

			Config_Path: Some("tauri.signing.rpm_key"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "TAURI_SIGNING_RPM_KEY_PASSPHRASE",

			Layer: "tauri",

			Kind: "string",

			Description: "RPM key passphrase",

			Config_Path: Some("tauri.signing.rpm_passphrase"),

			Default: None,

			Values: &[],

			Sensitive: true,
		},
		External_Row {
			Name: "TAURI_SKIP_SIDECAR_SIGNATURE_CHECK",

			Layer: "tauri",

			Kind: "string",

			Description: "Skip sidecar signature check",

			Config_Path: Some("tauri.skip_signature_check"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_WEBVIEW_AUTOMATION",

			Layer: "tauri",

			Kind: "string",

			Description: "Webview automation enabled",

			Config_Path: Some("tauri.webview_automation"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
		External_Row {
			Name: "TAURI_WINDOWS_SIGNTOOL_PATH",

			Layer: "tauri",

			Kind: "string",

			Description: "Windows signtool path",

			Config_Path: Some("tauri.windows_signtool_path"),

			Default: None,

			Values: &[],

			Sensitive: false,
		},
	];

	ROWS
}

/// Every build-derived overlay key in vocabulary order.
pub fn Derived_Rows() -> &'static [Derived_Row] {
	static ROWS: &[Derived_Row] = &[
		Derived_Row {
			Name: "CargoFeatures",

			Owner: "Maintain Template Profiles",

			Description: "Comma-separated Cargo feature list computed for a Reactor profile environment.",
		},
		Derived_Row {
			Name: "Skip",

			Owner: "Mountain Extensions",

			Description: "Extensions overlay switch skipping built-in extensions.",
		},
		Derived_Row {
			Name: "Mute",

			Owner: "Mountain Extensions",

			Description: "Extensions overlay switch muting built-in, user and dev extensions.",
		},
		Derived_Row {
			Name: "Wire",

			Owner: "Mountain Extensions",

			Description: "Extensions overlay switch auto-installing built-in extensions.",
		},
	];

	ROWS
}

/// Classify one environment-variable name against the one vocabulary.
pub fn Classify(Name: &str) -> Class {
	if super::Registry::Find(Name).is_some() {
		return Class::Registry;
	}

	if Derived_Rows().iter().any(|Each| Each.Name == Name) {
		return Class::Derived;
	}

	if External_Rows().iter().any(|Each| Each.Name == Name) {
		return Class::External;
	}

	Class::Unknown
}

/// Whether the vocabulary declares `Name` in any class.
pub fn Known(Name: &str) -> bool { Classify(Name) != Class::Unknown }

/// Validate the one environment vocabulary.
///
/// # Errors
///
/// Returns the first violated vocabulary invariant as a message.
pub fn Validate() -> Result<(), String> {
	let mut Names: BBTreeSet<&str> = BBTreeSet::new();

	for Row in External_Rows() {
		if !Identifier(Row.Name) || !Names.insert(Row.Name) {
			return Err(format!(
				"environment vocabulary: external variable `{}` is invalid or duplicated",
				Row.Name
			));
		}

		if Row.Layer.is_empty()
			|| Row.Kind.is_empty()
			|| Row.Description.trim().is_empty()
		{
			return Err(format!(
				"environment vocabulary: external variable `{}` lacks a layer, type or description",
				Row.Name
			));
		}

		if Row.Config_Path.is_some_and(|Each| Each.trim().is_empty()) {
			return Err(format!(
				"environment vocabulary: external variable `{}` has an empty config path",
				Row.Name
			));
		}

		if Classify(Row.Name) == Class::Derived {
			return Err(format!(
				"environment vocabulary: external variable `{}` collides with a derived key",
				Row.Name
			));
		}
	}

	let mut Derived: BBTreeSet<&str> = BBTreeSet::new();

	for Row in Derived_Rows() {
		if !Identifier(Row.Name) || !Derived.insert(Row.Name) {
			return Err(format!(
				"environment vocabulary: derived key `{}` is invalid or duplicated",
				Row.Name
			));
		}

		if Row.Owner.trim().is_empty() || Row.Description.trim().is_empty() {
			return Err(format!(
				"environment vocabulary: derived key `{}` lacks an owner or description",
				Row.Name
			));
		}

		if Classify(Row.Name) != Class::Derived {
			return Err(format!(
				"environment vocabulary: derived key `{}` collides with a registry or external row",
				Row.Name
			));
		}
	}

	Ok(())
}

fn Identifier(Value: &str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First == '_' || First.is_ascii_alphabetic() => {
			Chars.all(|Each| Each == '_' || Each.is_ascii_alphanumeric())
		},

		_ => false,
	}
}

use bbtree::unsync::BBTreeSet;
