//! # Hosted::Environment::Registry: the one typed environment-variable registry
//!
//! ## Contract
//!
//! - `Row`: one environment variable with its name, generated accessor symbol,
//!   owner, type (`Kind`), default, scope (`Scope`), allowed values, docs and
//!   read sites.
//! - `Rows()`: every registered row in stable order; `Find(<Name>)` looks one
//!   up by its exact environment-variable name.
//! - `MUST` be the only hand-maintained list of environment variables; the
//!   generated Rust and TypeScript accessors and the `environment-registry`
//!   validator derive from it (mechanism: `Render::Rust`, `Render::TypeScript`,
//!   `Validate::Check::Environment_Registry::Run`).
//! - `MUST NOT` read the process environment here; `Environment::Read` is the
//!   only raw reader.
//!
//! ## Limits
//!
//! - Compile-time `env!`/`option_env!` and Wind `import.meta.env` build defines
//!   are listed as `Scope::BuildDefine`; their values are owned by Cargo and the
//!   Wind defines generator, while the generated TypeScript accessors expose the
//!   same vocabulary and defaults for host policy readers.
//! - The TypeScript projection covers `Scope::Runtime`, `Scope::Process` and
//!   `Scope::BuildDefine` rows; build, baked and test rows stay Rust-only.
//! - `Scope::Baked` rows are the only rows
//!   `Compositional::Environment::Prewarm` bakes into the runtime snapshot
//!   (`Hosted::Environment::Baked::Snapshot`): build-only inputs that a
//!   packaged binary still needs at launch. Tier capabilities
//!   (`Tier<Capability>`) and product identity (`Product*`) resolve through
//!   `FeatureCore::Runtime` and the product identity owner instead.
//!
//! Schema index: `Registry` declares the environment-variable row shape, its
//! enums and the one authored row table.

/// The typed value shape of an environment variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	/// Boolean switch (`1`/`true`/`on`/`yes`/`enabled` vs the false spellings).
	Boolean,

	/// Unsigned base-10 integer.
	Integer,

	/// Free-form string.
	String,

	/// Filesystem path or directory.
	Path,

	/// One of a closed set of string values.
	Enum,
}

/// Where an environment variable is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
	/// Build tooling, Cargo and codegen processes.
	Build,

	/// Build-time resolved input baked into the runtime snapshot
	/// (`Hosted::Environment::Baked::Snapshot`) because a packaged binary can
	/// launch without the build environment; a runtime value still wins.
	Baked,

	/// Compile-time build define (`import.meta.env`/`option_env!`), projected to
	/// TypeScript accessors.
	BuildDefine,

	/// Runtime process environment.
	Runtime,

	/// Test harnesses and fixtures.
	Test,

	/// Operating system, Node or third-party process environment.
	Process,
}

/// One environment-variable registry row.
#[derive(Debug, Clone, Copy)]
pub struct Row {
	/// Exact environment-variable name, preserved verbatim.
	pub Name: &'static str,

	/// Generated Rust and TypeScript accessor function name.
	pub Symbol: &'static str,

	/// First-party owner or external producer of the variable.
	pub Owner: &'static str,

	/// Typed value shape.
	pub Kind: Kind,

	/// Default or documented fallback spelling; empty when there is none.
	pub Default: &'static str,

	/// Where the variable is read.
	pub Scope: Scope,

	/// Allowed values for `Kind::Enum`; empty otherwise.
	pub Allowed: &'static [&'static str],

	/// One-line documentation.
	pub Docs: &'static str,

	/// Repository-relative read sites.
	pub Sites: &'static [&'static str],
}

macro_rules! row {

	(
		$Name:literal | $Symbol:ident | $Owner:literal | $Kind:ident | $Default:tt |
		$Scope:ident | [$($Allowed:literal),* $(,)?] | $Docs:literal |
		[$($Site:literal),* $(,)?]
	) => {
		Row {
			Name:$Name,

			Symbol:stringify!($Symbol),

			Owner:$Owner,

			Kind:Kind::$Kind,

			Default:$Default,

			Scope:Scope::$Scope,

			Allowed:&[$($Allowed),*],

			Docs:$Docs,

			Sites:&[$($Site),*],
		}
	};
}

macro_rules! tier {

	($Name:literal | $Symbol:ident | $Default:literal | $Docs:literal) => {
		row!(
			$Name | $Symbol | "Maintain" | String | $Default | Build | [] | $Docs |
			["Element/Wind/Source/Utility/Tier.ts", "Element/Maintain/Configuration/Source/Build/Driver/CLI/Resolve/Build.rs"]
		)
	};
}

/// Every registered environment variable in stable order.
pub fn Rows() -> &'static [Row] {
	static ROWS: &[Row] = &[
		// --- First-party runtime feature gates and build caches ---
		row!(
			"LAND_REACTOR_BUILD"
				| ReadLandReactorBuild
				| "Hosted"
				| Boolean
				| "true"
				| Runtime
				| []
				| "Reactor build cache gate; 0, false, off, no or disabled disable the cache."
				| ["Substrate/Hosted/Source/Cache/Enabled.rs"]
		),
		row!(
			"LAND_STORE_DURABILITY"
				| ReadLandStoreDurability
				| "Store"
				| Enum
				| ""
				| Runtime
				| ["none"]
				| "Store durability opt-in; none skips the fsync per commit."
				| ["Substrate/Store/Source/Foundation/Family/Non_Durable.rs"]
		),
		row!(
			"ConsoleTelemetry"
				| ReadConsoleTelemetry
				| "Console"
				| Boolean
				| "false"
				| Runtime
				| []
				| "Console telemetry switch; on, true or 1 enable telemetry."
				| [
					"Substrate/Console/Source/Telemetry/Control/Switch/Enabled.rs"
				]
		),
		row!(
			"Pipe"
				| ReadPipe
				| "Console"
				| String
				| "http://127.0.0.1:4318"
				| Runtime
				| []
				| "OTLP telemetry pipe endpoint; empty falls back to the OTel endpoint then the local default."
				| [
					"Substrate/Console/Source/Telemetry/Control/Config/Resolve_Endpoint.rs"
				]
		),
		row!(
			"OTEL_EXPORTER_OTLP_ENDPOINT"
				| ReadOTelExporterOTLPEndpoint
				| "OTel"
				| String
				| ""
				| Process
				| []
				| "OpenTelemetry OTLP endpoint fallback for the telemetry pipe."
				| [
					"Substrate/Console/Source/Telemetry/Control/Config/Resolve_Endpoint.rs"
				]
		),
		row!(
			"Trace"
				| ReadTrace
				| "Console"
				| String
				| ""
				| Runtime
				| []
				| "Dev log and Cocoon debug trace tag list; comma separated."
				| [
					"Substrate/Console/Source/DevLog/Filter/EnabledTags.rs",
					"Element/Cocoon/Source/Services/Dev/Log/Function/CocoonDevLog.ts"
				]
		),
		row!(
			"LAND_MIST_WS_TIMEOUT_MS"
				| ReadLandMistWebSocketTimeoutMilliseconds
				| "Mist"
				| Integer
				| ""
				| Runtime
				| []
				| "Mist WebSocket per-request deadline in milliseconds; zero degrades to one second."
				| ["Element/Mist/Configuration/Source/WebSocket/Timeout.rs"]
		),
		row!(
			"LAND_ASSET_CACHE_MAX_BYTES"
				| ReadLandAssetCacheMaximumBytes
				| "Cache"
				| Integer
				| ""
				| Runtime
				| []
				| "Mapped-byte budget for the asset memory map cache."
				| [
					"Element/Cache/Configuration/Source/AssetMemoryMap/Map/Budget.rs"
				]
		),
		row!(
			"MistDNS"
				| ReadMistDNS
				| "Mist"
				| Enum
				| "Disabled"
				| Baked
				| ["Enabled", "Disabled"]
				| "Mist DNS server enablement; runtime value wins over the compile-time value."
				| [
					"Element/Mist/Configuration/Source/Function/Enabled.rs",
					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Setup.rs"
				]
		),
		row!(
			"LAND_REACTOR_BUILD_CACHE"
				| ReadLandReactorBuildCache
				| "Eliminate"
				| Path
				| ""
				| Build
				| []
				| "Emit cache directory override; relative paths resolve under the workspace root."
				| ["Substrate/Eliminate/Source/Stage/Emit/Cache.rs"]
		),
		row!(
			"LAND_REACTOR_BUILD_PARALLEL"
				| ReadLandReactorBuildParallel
				| "Eliminate"
				| Integer
				| ""
				| Build
				| []
				| "Worker count for the Eliminate emit batch."
				| ["Substrate/Eliminate/Source/Stage/Emit/Batch.rs"]
		),
		row!(
			"LAND_REACTOR_EMIT_CACHE"
				| ReadLandReactorEmitCache
				| "Eliminate"
				| String
				| ""
				| Build
				| []
				| "Prefix for the emit cache limit variables."
				| ["Substrate/Eliminate/Source/Stage/Emit/Cache.rs"]
		),
		row!(
			"LAND_REACTOR_REST_CACHE"
				| ReadLandReactorRestCache
				| "Rest"
				| String
				| ""
				| Build
				| []
				| "Prefix for the Rest build cache limit variables."
				| ["Element/Rest/Configuration/Build/Cache.rs"]
		),
		row!(
			"LAND_SHARED_CACHE"
				| ReadLandSharedCache
				| "Hosted"
				| Path
				| ""
				| Build
				| []
				| "Shared cache base directory for all Land worktrees and agents; absolute or relative to the shared workspace root."
				| ["Substrate/Hosted/Source/Cache/Shared.rs"]
		),
		row!(
			"LAND_DERIVER_CACHE"
				| ReadLandDeriverCache
				| "Hosted"
				| Enum
				| "off"
				| Build
				| ["off", "auto", "verify"]
				| "Derivation incremental cache mode."
				| ["Substrate/Hosted/Source/Derivation/Incremental.rs"]
		),
		// --- Execution topology tuning (Hosted::Execution::Environment) ---
		row!(
			"LAND_RUNTIME_WORKERS"
				| ReadLandRuntimeWorkers
				| "Mountain"
				| Integer
				| ""
				| Runtime
				| []
				| "Multi-thread Tokio worker count for the Mountain boot runtime; default available parallelism clamped 1..=512."
				| [
					"Substrate/Hosted/Source/Execution/Environment.rs",
					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run/RuntimeConfig.rs"
				]
		),
		row!(
			"LAND_RUNTIME_MAX_BLOCKING"
				| ReadLandRuntimeMaximumBlocking
				| "Mountain"
				| Integer
				| "64"
				| Runtime
				| []
				| "Blocking-pool thread cap for the Mountain boot runtime; clamped 1..=512."
				| [
					"Substrate/Hosted/Source/Execution/Environment.rs",
					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run/RuntimeConfig.rs"
				]
		),
		row!(
			"MAINTAIN_WORKERS"
				| ReadMaintainWorkers
				| "Maintain"
				| Integer
				| ""
				| Runtime
				| []
				| "Worker cap for Maintain and Rest rayon and tokio pools; zero, unset or invalid uses memory-aware adaptive sizing."
				| [
					"Substrate/Hosted/Source/Execution/Environment.rs",
					"Element/Maintain/Runtime/Source/Runtime/Pool/Capacity/Workers.rs"
				]
		),
		row!(
			"CARGO_BUILD_JOBS"
				| ReadCargoBuildJobs
				| "Cargo"
				| Integer
				| ""
				| Build
				| []
				| "Explicit Cargo job cap passed to build children; zero, unset or invalid uses memory-aware adaptive sizing."
				| ["Substrate/Hosted/Source/Execution/Worker.rs"]
		),
		row!(
			"REST_WORKERS"
				| ReadRestWorkers
				| "Rest"
				| Integer
				| ""
				| Build
				| []
				| "Worker cap for the Rest parallel compile and walk fan-out; zero, unset or invalid uses memory-aware adaptive sizing."
				| [
					"Element/Rest/Configuration/Source/CLI/Path/Parallel/Workers.rs"
				]
		),
		row!(
			"LandTestJobs"
				| ReadLandTestJobs
				| "Rest"
				| Integer
				| ""
				| Test
				| []
				| "Worker cap for the Rest test compile and extension pools; zero, unset or invalid uses memory-aware adaptive sizing."
				| ["Element/Rest/Configuration/Source/Test/Build/Jobs.rs"]
		),
		row!(
			"LAND_ASSET_WORKERS"
				| ReadLandAssetWorkers
				| "Maintain"
				| Integer
				| ""
				| Build
				| []
				| "Worker cap for the Maintain asset materialization copy lane; zero, unset or invalid uses memory-aware adaptive sizing."
				| [
					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Asset_Proactor.rs"
				]
		),
		row!(
			"LAND_REACTOR_LANES_INTERACTIVE_CAPACITY"
				| ReadLandReactorLanesInteractiveCapacity
				| "Mountain"
				| Integer
				| "64"
				| Runtime
				| []
				| "Bounded execution lanes interactive capacity; invalid or zero values are ignored."
				| ["Substrate/Hosted/Source/Execution/Capacity.rs"]
		),
		row!(
			"LAND_REACTOR_LANES_NORMAL_CAPACITY"
				| ReadLandReactorLanesNormalCapacity
				| "Mountain"
				| Integer
				| "128"
				| Runtime
				| []
				| "Bounded execution lanes normal capacity; invalid or zero values are ignored."
				| ["Substrate/Hosted/Source/Execution/Capacity.rs"]
		),
		row!(
			"LAND_REACTOR_LANES_BACKGROUND_CAPACITY"
				| ReadLandReactorLanesBackgroundCapacity
				| "Mountain"
				| Integer
				| "32"
				| Runtime
				| []
				| "Bounded execution lanes background capacity; invalid or zero values are ignored."
				| ["Substrate/Hosted/Source/Execution/Capacity.rs"]
		),
		row!(
			"LAND_DERIVER_WORKERS"
				| ReadLandDeriverWorkers
				| "Hosted"
				| Integer
				| ""
				| Build
				| []
				| "Worker cap for the derivation incremental cache; zero, unset or invalid uses memory-aware adaptive sizing."
				| ["Substrate/Hosted/Source/Derivation/Incremental.rs"]
		),
		row!(
			"LAND_FACT_CACHE"
				| ReadLandFactCache
				| "Hosted"
				| Boolean
				| "true"
				| Runtime
				| []
				| "Fact scan cache gate."
				| ["Substrate/Hosted/Source/FactScan/Configuration/Resolve.rs"]
		),
		row!(
			"LAND_FACT_CACHE_DIR"
				| ReadLandFactCacheDirectory
				| "Hosted"
				| Path
				| ""
				| Runtime
				| []
				| "Fact scan cache directory override."
				| ["Substrate/Hosted/Source/FactScan/Configuration/Resolve.rs"]
		),
		row!(
			"LAND_FACT_CACHE_MAX_BYTES"
				| ReadLandFactCacheMaximumBytes
				| "Hosted"
				| Integer
				| ""
				| Runtime
				| []
				| "Fact scan cache byte limit."
				| ["Substrate/Hosted/Source/FactScan/Configuration/Resolve.rs"]
		),
		row!(
			"LAND_FACT_SCAN_THREADS"
				| ReadLandFactScanThreads
				| "Hosted"
				| Integer
				| ""
				| Runtime
				| []
				| "Fact scan worker thread count."
				| ["Substrate/Hosted/Source/FactScan/Configuration/Resolve.rs"]
		),
		// --- Build tooling and repository selection ---
		row!(
			"LAND_STORE"
				| ReadLandStore
				| "Store"
				| String
				| ""
				| Test
				| []
				| "Store location selected by store model and server product tests."
				| [
					"Substrate/Store/Test/Model/the_store_requirements_projection_is_current.rs",
					"Element/Rest/Test/Server/Product/ProductResolvesDeclaredSelectionsAndFreezeContracts.rs"
				]
		),
		row!(
			"ProductFlavor"
				| ReadProductFlavor
				| "Rest"
				| String
				| ""
				| Build
				| []
				| "Product flavor selected by the build tooling."
				| [
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Resolve/Build.rs"
				]
		),
		row!(
			"LAND_BUILD_IDENTITY"
				| ReadLandBuildIdentity
				| "Hosted"
				| String
				| ""
				| Build
				| []
				| "Compile-time build identity embedded in BuildVersion."
				| ["Substrate/Hosted/Source/BuildVersion.rs"]
		),
		row!(
			"LAND_QUERY_MODE"
				| ReadLandQueryMode
				| "Maintain"
				| String
				| ""
				| Build
				| []
				| "Maintain Intake query mode."
				| [
					"Element/Maintain/Intake/Configuration/Source/Record/Client/Cargo.rs"
				]
		),
		row!(
			"LAND_BUILD_GC"
				| ReadLandBuildGC
				| "Maintain"
				| Enum
				| "off"
				| Build
				| ["apply", "dry-run", "report", "off"]
				| "Build garbage collection hook mode."
				| [
					"Element/Maintain/Configuration/Source/Tools/PruneIncremental.rs"
				]
		),
		row!(
			"LAND_BUILD_GC_KEEP"
				| ReadLandBuildGCKeep
				| "Maintain"
				| Integer
				| ""
				| Build
				| []
				| "Incremental sessions kept by the build garbage collection hook."
				| [
					"Element/Maintain/Configuration/Source/Tools/PruneIncremental.rs"
				]
		),
		row!(
			"LAND_TAURI_PROFILE_ACL"
				| ReadLandTauriProfileACL
				| "Mountain"
				| Boolean
				| "false"
				| Build
				| []
				| "Opt-in per-profile Tauri ACL table."
				| [
					"Element/Mountain/Configuration/Source/Library/Tables/TauriSecurity.rs"
				]
		),
		row!(
			"LAND_DERIVER_CACHE_DIR"
				| ReadLandDeriverCacheDirectory
				| "Hosted"
				| Path
				| ""
				| Build
				| []
				| "Derivation incremental cache directory override."
				| ["Substrate/Hosted/Source/Derivation/Incremental.rs"]
		),
		// --- Service, updater and transport runtime ---
		row!(
			"MountainWebSocketSecret"
				| ReadMountainWebSocketSecret
				| "Grove"
				| String
				| ""
				| Runtime
				| []
				| "Shared secret for the Mountain WebSocket transport."
				| [
					"Element/Grove/Configuration/Source/Transport/Channel/MistTransport.rs"
				]
		),
		row!(
			"LandTree"
				| ReadLandTree
				| "SideCar"
				| Path
				| ""
				| Build
				| []
				| "SideCar serve tree root override."
				| [
					"Element/SideCar/Configuration/Source/CLI/Serve/Run/Support/Directory/Tree.rs"
				]
		),
		row!(
			"Node"
				| ReadNode
				| "SideCar"
				| Path
				| ""
				| Build
				| []
				| "Node executable override for toolchain probes and the SideCar serve binary."
				| [
					"Element/SideCar/Configuration/Source/CLI/Serve/Run/Support/Binary/Node.rs",
					"Substrate/Hosted/Source/Environment/Toolchain/Table.rs"
				]
		),
		row!(
			"Port"
				| ReadPort
				| "SideCar"
				| Integer
				| ""
				| Build
				| []
				| "SideCar serve port override."
				| ["Element/SideCar/Configuration/Source/CLI/Serve/Run.rs"]
		),
		row!(
			"PATHEXT"
				| ReadPathExt
				| "OS"
				| String
				| ""
				| Process
				| []
				| "Windows executable suffix list used to resolve Node."
				| [
					"Element/SideCar/Configuration/Source/CLI/Serve/Run/Support/Path/Suffixes.rs"
				]
		),
		row!(
			"PATH"
				| ReadPath
				| "OS"
				| String
				| ""
				| Process
				| []
				| "Process executable search path."
				| [
					"Element/SideCar/Configuration/Source/CLI/Serve/Run/Support/Path/OnPath.rs"
				]
		),
		row!(
			"LAND_WINDOWS_UPDATER"
				| ReadLandWindowsUpdater
				| "Air"
				| Path
				| ""
				| Runtime
				| []
				| "Windows updater executable override."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyWindowsUpdate.rs"
				]
		),
		row!(
			"LAND_MACOS_INSTALL_DIR"
				| ReadLandMacOSInstallDirectory
				| "Air"
				| Path
				| ""
				| Runtime
				| []
				| "macOS install directory override for updates."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyMacOSUpdate.rs"
				]
		),
		row!(
			"LAND_RPM_INSTALLER"
				| ReadLandRPMInstaller
				| "Air"
				| Path
				| ""
				| Runtime
				| []
				| "RPM installer executable override."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxRpmUpdate.rs"
				]
		),
		row!(
			"LAND_DEB_INSTALLER"
				| ReadLandDEBInstaller
				| "Air"
				| Path
				| ""
				| Runtime
				| []
				| "DEB installer executable override."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxDebUpdate.rs"
				]
		),
		row!(
			"LAND_APPIMAGE_PATH"
				| ReadLandAppImagePath
				| "Air"
				| Path
				| ""
				| Runtime
				| []
				| "Current AppImage path override."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxAppImageUpdate.rs"
				]
		),
		row!(
			"LAND_UPDATE_PUBLIC_KEY"
				| ReadLandUpdatePublicKey
				| "Air"
				| String
				| ""
				| Runtime
				| []
				| "Base64 update signature public key override."
				| [
					"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs"
				]
		),
		// --- Process and OS environment ---
		row!(
			"NODE_ENV"
				| ReadNodeEnvironment
				| "Node"
				| Enum
				| ""
				| Process
				| ["production", "development", "test"]
				| "Node environment name; production marks a production run."
				| [
					"Substrate/Compositional/Source/Environment/Root/Is_Production.rs",
					"Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts"
				]
		),
		row!(
			"Profile"
				| ReadProfile
				| "Maintain"
				| String
				| ""
				| Build
				| []
				| "Land build profile name; release profiles mark production runs."
				| [
					"Substrate/Compositional/Source/Environment/Root/Is_Production.rs"
				]
		),
		row!(
			"HOME"
				| ReadHomeDirectory
				| "OS"
				| Path
				| ""
				| Process
				| []
				| "POSIX home directory used for dev log discovery."
				| [
					"Substrate/Console/Source/DevLog/Path/Detect_AppDataPrefix.rs"
				]
		),
		row!(
			"APPDATA"
				| ReadAppDataDirectory
				| "OS"
				| Path
				| ""
				| Process
				| []
				| "Windows roaming application data directory."
				| [
					"Substrate/Console/Source/DevLog/Path/Detect_AppDataPrefix.rs"
				]
		),
		row!(
			"XDG_DATA_HOME"
				| ReadXDGDataHome
				| "OS"
				| Path
				| ""
				| Process
				| []
				| "XDG data home directory."
				| [
					"Substrate/Console/Source/DevLog/Path/Detect_AppDataPrefix.rs"
				]
		),
		row!(
			"CARGO_MANIFEST_DIR"
				| ReadCargoManifestDirectory
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "Cargo crate manifest directory available to build scripts and tests."
				| [
					"Substrate/Compositional/Source/Environment/Root/Land_Root.rs"
				]
		),
		row!(
			"CARGO_TARGET_DIR"
				| ReadCargoTargetDirectory
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "Cargo target directory override used by the fact scan cache."
				| ["Substrate/Hosted/Source/FactScan/Configuration/Resolve.rs"]
		),
		row!(
			"OUT_DIR"
				| ReadOutDirectory
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "Cargo build-script output directory."
				| [
					"Substrate/Constructive/Source/Registry/Output/Write.rs",
					"Substrate/Store/Source/Build/Emit/Out.rs"
				]
		),
		row!(
			"CARGO_PKG_VERSION"
				| ReadCargoPackageVersion
				| "Cargo"
				| String
				| ""
				| Build
				| []
				| "Cargo package version available at compile time."
				| ["Substrate/Hosted/Source/BuildVersion.rs"]
		),
		row!(
			"CARGO_PKG_NAME"
				| ReadCargoPackageName
				| "Cargo"
				| String
				| ""
				| Build
				| []
				| "Cargo package name available at compile time."
				| ["Substrate/Hosted/Source/BuildVersion.rs"]
		),
		row!(
			"LANG"
				| ReadLanguage
				| "OS"
				| String
				| ""
				| Process
				| []
				| "Locale language for NLS."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Language/ResolveLanguage.ts"
				]
		),
		row!(
			"LC_ALL"
				| ReadLCAll
				| "OS"
				| String
				| ""
				| Process
				| []
				| "Locale override for NLS."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Language/ResolveLanguage.ts"
				]
		),
		row!(
			"VSLANG"
				| ReadVSLanguage
				| "OS"
				| String
				| ""
				| Process
				| []
				| "VS Code display language override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Language/ResolveLanguage.ts"
				]
		),
		row!(
			"HOST"
				| ReadHost
				| "OS"
				| String
				| ""
				| Process
				| []
				| "Host name for debug host detection."
				| ["Element/Sky/Source/Function/Debug/Value/Host.ts"]
		),
		row!(
			"PORT"
				| ReadPortNumber
				| "OS"
				| Integer
				| ""
				| Process
				| []
				| "Process port for the test harness vendor server."
				| [
					"Element/Sky/Source/Workbench/TestHarness/vendor/sinon-esm.js"
				]
		),
		row!(
			"DEBUG"
				| ReadDebug
				| "Node"
				| String
				| ""
				| Process
				| []
				| "Node debug namespaces."
				| ["Element/Sky/Source/Workbench/TestHarness/vendor/mocha.js"]
		),
		row!(
			"MOCHA_COLORS"
				| ReadMochaColors
				| "Test"
				| Boolean
				| "false"
				| Process
				| []
				| "Mocha color switch."
				| ["Element/Sky/Source/Workbench/TestHarness/vendor/mocha.js"]
		),
		row!(
			"NODE_DEBUG"
				| ReadNodeDebug
				| "Node"
				| String
				| ""
				| Process
				| []
				| "Node debug namespaces for the vendor test harness."
				| [
					"Element/Sky/Source/Workbench/TestHarness/vendor/sinon-esm.js"
				]
		),
		// --- Test harness variables ---
		row!(
			"LAND_TESTSUPPORT_STDIO_MARKER"
				| ReadLandTestSupportStdioMarker
				| "Hosted"
				| Path
				| ""
				| Test
				| []
				| "Marker file written by the stdio closed-pipe test."
				| [
					"Substrate/Hosted/Test/Behavior/Stdio/Closed_Pipe_Writes_Do_Not_Panic.rs"
				]
		),
		row!(
			"LAND_REPL_PORT"
				| ReadLandReplPort
				| "Mountain"
				| Integer
				| ""
				| Test
				| []
				| "Mountain REPL port for the test harness."
				| ["Element/Mountain/Test/Repl/Support/Endpoint.rs"]
		),
		row!(
			"LAND_REPL_TIMEOUT_MS"
				| ReadLandReplTimeoutMilliseconds
				| "Mountain"
				| Integer
				| ""
				| Test
				| []
				| "Mountain REPL timeout in milliseconds for the test harness."
				| ["Element/Mountain/Test/Repl/Support/Timeout.rs"]
		),
		row!(
			"LAND_REPL_REQUIRE"
				| ReadLandReplRequire
				| "Mountain"
				| String
				| ""
				| Test
				| []
				| "Mountain REPL prelude requirement for the test harness."
				| ["Element/Mountain/Test/Repl/Support/Require.rs"]
		),
		row!(
			"MOUNTAIN_APP_BINARY"
				| ReadMountainApplicationBinary
				| "Mountain"
				| Path
				| ""
				| Test
				| []
				| "Packaged Mountain binary override for first-launch tests."
				| [
					"Element/Mountain/Test/FirstLaunch/Support/Bundle_Binary.rs"
				]
		),
		row!(
			"LAND_MODEL_WRITE"
				| ReadLandModelWrite
				| "Rest"
				| Boolean
				| "false"
				| Test
				| []
				| "Rest model write switch used by tests."
				| ["Element/Rest/Test/Model/Support/Projected.rs"]
		),
		row!(
			"LAND_SERVE_GENERATED"
				| ReadLandServeGenerated
				| "Rest"
				| Path
				| ""
				| Test
				| []
				| "Generated serve entry override for tests."
				| ["Element/Rest/Test/Upstream/ServeEntry.test.mjs"]
		),
		row!(
			"LAND_TEST_BROWSER_MODE"
				| ReadLandTestBrowserMode
				| "Rest"
				| String
				| ""
				| Test
				| []
				| "Automation browser mode for tests."
				| ["Element/Rest/Test/Upstream/Automate.mjs"]
		),
		row!(
			"LAND_ACTIVATION_MARKER"
				| ReadLandActivationMarker
				| "Cocoon"
				| Path
				| ""
				| Test
				| []
				| "Activation marker file for extension-host tests."
				| [
					"Element/Cocoon/Test/Fixtures/Rest/vs/workbench/api/node/extensionHostProcess.js"
				]
		),
		row!(
			"LAND_PARITY_MARKER"
				| ReadLandParityMarker
				| "Cocoon"
				| Path
				| ""
				| Test
				| []
				| "Parity marker file for extension-host tests."
				| [
					"Element/Cocoon/Test/Fixtures/Rest/vs/workbench/api/node/extensionHostProcess.js"
				]
		),
		row!(
			"LAND_INIT_MARKER"
				| ReadLandInitMarker
				| "Cocoon"
				| Path
				| ""
				| Test
				| []
				| "Initialization marker file for extension-host tests."
				| [
					"Element/Cocoon/Test/Fixtures/Rest/vs/workbench/api/node/extensionHostProcess.js"
				]
		),
		row!(
			"LAND_HANDSHAKE_MARKER"
				| ReadLandHandshakeMarker
				| "Cocoon"
				| Path
				| ""
				| Test
				| []
				| "Handshake marker file for extension-host tests."
				| [
					"Element/Cocoon/Test/Fixtures/Rest/vs/workbench/api/node/extensionHostProcess.js"
				]
		),
		// --- Cocoon extension-host runtime ---
		row!(
			"LAND_VSCODE_OUT"
				| ReadLandVSCodeOut
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Cocoon output directory override."
				| [
					"Element/Cocoon/Source/Protocol/Rest/Function/ResolveOut.ts"
				]
		),
		row!(
			"LAND_INIT_DATA_FILE"
				| ReadLandInitDataFile
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Init-data file override for Cocoon."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/ReadInitDataFile.ts"
				]
		),
		row!(
			"LAND_ENVIRONMENT_DESCRIPTOR"
				| ReadLandEnvironmentDescriptor
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Serialized environment descriptor for init-data assembly."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"LAND_STORAGE_HOME"
				| ReadLandStorageHome
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Cocoon storage home override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"LAND_LOGS_DIR"
				| ReadLandLogsDirectory
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Cocoon logs directory override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"LAND_NORMALIZED_EXTENSIONS_FILE"
				| ReadLandNormalizedExtensionsFile
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Normalized extension inventory file override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/ScanExtensions.ts"
				]
		),
		row!(
			"LAND_EXTENSION_DIRS"
				| ReadLandExtensionDirectories
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Colon-separated extension directories override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/ScanExtensions.ts"
				]
		),
		row!(
			"LAND_EXTENSION_DELTA_FILE"
				| ReadLandExtensionDeltaFile
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Extension delta file override for the Cocoon drive."
				| ["Element/Cocoon/Source/Protocol/Drive/Function/Drive.ts"]
		),
		row!(
			"LAND_SHIM_EXIT_AFTER_MS"
				| ReadLandShimExitAfterMilliseconds
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Delayed exit for the Cocoon shim in milliseconds."
				| [
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts"
				]
		),
		row!(
			"LAND_DRIVE_DELAY_MS"
				| ReadLandDriveDelayMilliseconds
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Drive startup delay in milliseconds."
				| ["Element/Cocoon/Source/Protocol/Drive/Function/Drive.ts"]
		),
		row!(
			"LAND_ACTIVATE_EVENT"
				| ReadLandActivateEvent
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Activation event override for the Cocoon drive."
				| ["Element/Cocoon/Source/Protocol/Drive/Function/Drive.ts"]
		),
		row!(
			"LAND_MOUNTAIN_GRPC"
				| ReadLandMountaingRPC
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Full Mountain gRPC address override."
				| [
					"Element/Cocoon/Source/Protocol/Relay/Function/Address/RelayAddress.ts"
				]
		),
		row!(
			"MOUNTAIN_GRPC_HOST"
				| ReadMountaingRPCHost
				| "Cocoon"
				| String
				| "127.0.0.1"
				| Runtime
				| []
				| "Mountain gRPC host."
				| [
					"Element/Cocoon/Source/Protocol/Relay/Function/Address/RelayAddress.ts"
				]
		),
		row!(
			"MOUNTAIN_GRPC_PORT"
				| ReadMountaingRPCPort
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Mountain gRPC port."
				| [
					"Element/Cocoon/Source/Protocol/Relay/Function/Address/RelayAddress.ts"
				]
		),
		row!(
			"MOUNTAIN_TLS_CA"
				| ReadMountainTLSCertificateAuthority
				| "Cocoon"
				| Path
				| ""
				| Runtime
				| []
				| "Mountain TLS certificate authority path."
				| [
					"Element/Cocoon/Source/Protocol/Relay/Function/Address/RequireTLS.ts"
				]
		),
		row!(
			"VINE_AUTH_TOKEN"
				| ReadVineAuthToken
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Vine relay authorization token."
				| [
					"Element/Cocoon/Source/Protocol/Server/Function/Stream/Authorized.ts"
				]
		),
		row!(
			"COCOON_GRPC_PORT"
				| ReadCocoongRPCPort
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Cocoon gRPC stream port."
				| [
					"Element/Cocoon/Source/Protocol/Server/Function/Stream/PortNumber.ts"
				]
		),
		row!(
			"VSCODE_NLS_CONFIG"
				| ReadVSCodeNLSConfiguration
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "VS Code NLS configuration JSON."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Language/ResolveLanguage.ts"
				]
		),
		row!(
			"VSCODE_EXTHOST_IPC_HOOK"
				| ReadVSCodeExtensionHostIPCHook
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "VS Code extension host IPC hook path."
				| [
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts"
				]
		),
		row!(
			"VSCODE_PARENT_PID"
				| ReadVSCodeParentProcessID
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Parent process ID of the extension host."
				| [
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts"
				]
		),
		row!(
			"VSCODE_WILL_SEND_MESSAGE_PORT"
				| ReadVSCodeWillSendMessagePort
				| "Cocoon"
				| Boolean
				| "false"
				| Runtime
				| []
				| "Whether VS Code sends the message port handshake."
				| [
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry/WorkerEntry.ts"
				]
		),
		row!(
			"VSCODE_SMOKE_TEST_DRIVER"
				| ReadVSCodeSmokeTestDriver
				| "Wind"
				| Boolean
				| "false"
				| Runtime
				| []
				| "VS Code smoke-test driver opt-in."
				| [
					"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts"
				]
		),
		row!(
			"Mend"
				| ReadMend
				| "Cocoon"
				| String
				| "short"
				| Runtime
				| []
				| "Cocoon LandFix log mode or comma-separated tag allowlist; off, short or long select a mode."
				| ["Element/Cocoon/Source/Utility/Land/Fix/Log.ts"]
		),
		row!(
			"ProductCommit"
				| ReadProductCommit
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Product commit override for init-data."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"ProductQuality"
				| ReadProductQuality
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Product quality override for init-data."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"ProductVersion"
				| ReadProductVersion
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Product version override for init-data."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts"
				]
		),
		row!(
			"ProductURLProtocol"
				| ReadProductURLProtocol
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Product URL protocol override."
				| [
					"Element/Cocoon/Source/Protocol/InitData/Function/URI/ResolveURIScheme.ts"
				]
		),
		row!(
			"DebugServer"
				| ReadDebugServer
				| "Cocoon"
				| String
				| ""
				| Runtime
				| []
				| "Cocoon debug server mode."
				| ["Element/Cocoon/Source/Debug/Server/Function/ParseMode.ts"]
		),
		row!(
			"DebugServerPort"
				| ReadDebugServerPort
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Cocoon debug server port."
				| [
					"Element/Cocoon/Source/Debug/Server/Function/HandleRequest.ts"
				]
		),
		row!(
			"DebugServerPortCocoon"
				| ReadDebugServerPortCocoon
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Cocoon debug server Cocoon port."
				| ["Element/Cocoon/Source/Debug/Server/Function/CocoonPort.ts"]
		),
		row!(
			"DebugServerPortMountain"
				| ReadDebugServerPortMountain
				| "Cocoon"
				| Integer
				| ""
				| Runtime
				| []
				| "Cocoon debug server Mountain port."
				| [
					"Element/Cocoon/Source/Debug/Server/Function/HandleRequest.ts"
				]
		),
		row!(
			"REST_BINARY_PATH"
				| ReadRestBinaryPath
				| "Rest"
				| Path
				| ""
				| Runtime
				| []
				| "Rest CLI binary path override."
				| ["Element/Rest/Configuration/Source/Bin/Rest.ts"]
		),
		// --- Compile-time build defines (documented only; owned by Defines)
		// ---
		row!(
			"PROD"
				| ReadProd
				| "Wind"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Build define marking a production bundle."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"DEV"
				| ReadDev
				| "Wind"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Build define marking a development bundle."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"__DEV__"
				| ReadDevelopmentFlag
				| "Sky"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Development flag used for injected tier overrides."
				| ["Element/Wind/Source/Utility/Tier.ts"]
		),
		row!(
			"Disable"
				| ReadDisable
				| "Wind"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Build define disabling optional features."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"DisableUIFixes"
				| ReadDisableUIFixes
				| "Wind"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Build define disabling UI fixes."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"Render"
				| ReadRender
				| "Wind"
				| Boolean
				| "true"
				| BuildDefine
				| []
				| "Build define enabling renderer features."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"Smoke"
				| ReadSmoke
				| "Wind"
				| Boolean
				| "false"
				| BuildDefine
				| []
				| "Build define enabling the smoke-test driver."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"Capture"
				| ReadCapture
				| "Wind"
				| Boolean
				| "true"
				| BuildDefine
				| []
				| "Build define enabling telemetry span capture."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		row!(
			"Emit"
				| ReadEmit
				| "Wind"
				| Boolean
				| "true"
				| BuildDefine
				| []
				| "Build define enabling telemetry emission."
				| ["Element/Wind/Source/Configuration/Defines.ts"]
		),
		// --- Tier capability overrides (build define in Wind; process env in
		// build tooling) ---
		tier!(
			"TierRemoteProcedureCall"
				| ReadTierRemoteProcedureCall
				| "gRPC"
				| "Remote procedure call tier."
		),
		tier!(
			"TierHTTPProxy"
				| ReadTierHTTPProxy
				| "HandRolled"
				| "HTTP proxy tier."
		),
		tier!("TierLogger" | ReadTierLogger | "Standard" | "Logger tier."),
		tier!(
			"TierFileSystem"
				| ReadTierFileSystem
				| "Layer2"
				| "File system tier."
		),
		tier!(
			"TierFindFiles" | ReadTierFindFiles | "Layer3" | "Find files tier."
		),
		tier!("TierGlob" | ReadTierGlob | "JavaScript" | "Glob tier."),
		tier!(
			"TierFileWatcher"
				| ReadTierFileWatcher
				| "Layer4"
				| "File watcher tier."
		),
		tier!(
			"TierSchemeAssets"
				| ReadTierSchemeAssets
				| "Embedded"
				| "Scheme assets tier."
		),
		tier!(
			"TierConfiguration"
				| ReadTierConfiguration
				| "Cache"
				| "Configuration tier."
		),
		tier!(
			"TierDiagnostics"
				| ReadTierDiagnostics
				| "Full"
				| "Diagnostics tier."
		),
		tier!(
			"TierClipboard" | ReadTierClipboard | "Layer3" | "Clipboard tier."
		),
		tier!(
			"TierOpenExternal"
				| ReadTierOpenExternal
				| "Layer3"
				| "Open external tier."
		),
		tier!(
			"TierDocumentMirror"
				| ReadTierDocumentMirror
				| "Full"
				| "Document mirror tier."
		),
		tier!(
			"TierExtensionActivation"
				| ReadTierExtensionActivation
				| "Parallel8"
				| "Extension activation tier."
		),
		tier!(
			"TierExtensionScan"
				| ReadTierExtensionScan
				| "Sequential"
				| "Extension scan tier."
		),
		tier!(
			"TierModuleCache"
				| ReadTierModuleCache
				| "Simple"
				| "Module cache tier."
		),
		tier!(
			"TierTelemetry"
				| ReadTierTelemetry
				| "Synchronous"
				| "Telemetry tier."
		),
		tier!("TierIPC" | ReadTierIPC | "Mountain" | "IPC tier."),
		tier!(
			"TierTerminal" | ReadTierTerminal | "Mountain" | "Terminal tier."
		),
		tier!("TierSCM" | ReadTierSCM | "Mountain" | "Source control tier."),
		tier!("TierDebug" | ReadTierDebug | "Mountain" | "Debug tier."),
		tier!(
			"TierLanguageFeatures"
				| ReadTierLanguageFeatures
				| "Mountain"
				| "Language features tier."
		),
		tier!("TierSearch" | ReadTierSearch | "Mountain" | "Search tier."),
		tier!(
			"TierOutputChannel"
				| ReadTierOutputChannel
				| "Mountain"
				| "Output channel tier."
		),
		tier!(
			"TierNativeHost"
				| ReadTierNativeHost
				| "Mountain"
				| "Native host tier."
		),
		tier!(
			"TierTreeView" | ReadTierTreeView | "Mountain" | "Tree view tier."
		),
		tier!("TierStorage" | ReadTierStorage | "Mountain" | "Storage tier."),
		tier!("TierModel" | ReadTierModel | "Mountain" | "Model tier."),
		tier!("TierTasks" | ReadTierTasks | "Node" | "Tasks tier."),
		tier!("TierAuth" | ReadTierAuth | "Mountain" | "Authentication tier."),
		tier!(
			"TierEncryption"
				| ReadTierEncryption
				| "Mountain"
				| "Encryption tier."
		),
		tier!(
			"TierExtensionHost"
				| ReadTierExtensionHost
				| "Process"
				| "Extension host tier."
		),
		tier!(
			"TierWebSocket"
				| ReadTierWebSocket
				| "Disabled"
				| "WebSocket tier."
		),
		tier!(
			"TierServerNode"
				| ReadTierServerNode
				| "ServerNode"
				| "Stock upstream ServerNode extension host tier."
		),
		tier!(
			"TierServerWS"
				| ReadTierServerWS
				| "ServerWS"
				| "Stock upstream ServerWS transport tier."
		),
		row!(
			"TierCommandEventBroadcast"
				| ReadTierCommandEventBroadcast
				| "Mountain"
				| String
				| "Off"
				| Baked
				| []
				| "Command event broadcast tier; runtime value wins over the baked build-only input."
				| [
					"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs"
				]
		),
		// --- Toolchain executable and version overrides ---
		row!(
			"CARGO"
				| ReadCargo
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "Cargo executable override for toolchain probes and build launchers."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"RUSTC"
				| ReadRustc
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "rustc executable override for toolchain probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"RUSTDOC"
				| ReadRustdoc
				| "Cargo"
				| Path
				| ""
				| Build
				| []
				| "rustdoc executable override for documentation verification."
				| [
					"Substrate/Hosted/Source/Environment/Toolchain/Table.rs",
					"Element/Maintain/Configuration/Source/Documentation/Verify.rs"
				]
		),
		row!(
			"RUSTUP_TOOLCHAIN"
				| ReadRustupToolchain
				| "Cargo"
				| String
				| ""
				| Build
				| []
				| "Rust toolchain channel override for cargo, rustc and rustdoc probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"NPM"
				| ReadNpm
				| "Node"
				| Path
				| ""
				| Build
				| []
				| "npm executable override for host engine checks."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"PNPM"
				| ReadPnpm
				| "Node"
				| Path
				| ""
				| Build
				| []
				| "pnpm executable override for toolchain probes and launchers."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"LAND_NODE_VERSION"
				| ReadLandNodeVersion
				| "Hosted"
				| String
				| ""
				| Build
				| []
				| "Node host version override for package engine checks."
				| [
					"Substrate/Hosted/Source/Environment/Toolchain/Table.rs",
					"Element/Rest/Configuration/Source/Modules/Engines.rs"
				]
		),
		row!(
			"LAND_NPM_VERSION"
				| ReadLandNpmVersion
				| "Hosted"
				| String
				| ""
				| Build
				| []
				| "npm host version override for package engine checks."
				| [
					"Substrate/Hosted/Source/Environment/Toolchain/Table.rs",
					"Element/Rest/Configuration/Source/Modules/Engines.rs"
				]
		),
		row!(
			"LAND_LINKER"
				| ReadLandLinker
				| "Hosted"
				| Path
				| ""
				| Build
				| []
				| "Linker executable override for toolchain probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"PROTOC"
				| ReadProtoc
				| "Hosted"
				| Path
				| ""
				| Build
				| []
				| "protoc executable override for proto capability probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"TAURI_CLI"
				| ReadTauriCLI
				| "Maintain"
				| Path
				| ""
				| Build
				| []
				| "Tauri CLI executable override for toolchain probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"VCINSTALLDIR"
				| ReadVisualCInstallDirectory
				| "OS"
				| Path
				| ""
				| Build
				| []
				| "Visual C++ installation root used for MSVC capability probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"VSINSTALLDIR"
				| ReadVisualStudioInstallDirectory
				| "OS"
				| Path
				| ""
				| Build
				| []
				| "Visual Studio installation root used for MSVC capability probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"VCToolsInstallDir"
				| ReadVisualCToolsInstallDirectory
				| "OS"
				| Path
				| ""
				| Build
				| []
				| "Visual C++ tools installation root used for MSVC capability probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		row!(
			"LLVM_CONFIG"
				| ReadLLVMConfiguration
				| "OS"
				| Path
				| ""
				| Build
				| []
				| "llvm-config executable override for LLVM capability probes."
				| ["Substrate/Hosted/Source/Environment/Toolchain/Table.rs"]
		),
		// --- Mountain build-profile and overlay keys (baked snapshot rows)
		// ---
		row!(
			"Boot"
				| ReadBoot
				| "Mountain"
				| Boolean
				| "false"
				| Build
				| []
				| "Boot switch for the Mountain boot path."
				| []
		),
		row!(
			"HotReload"
				| ReadHotReload
				| "Mountain"
				| Boolean
				| "true"
				| Build
				| []
				| "Hot reload switch for the Mountain development host."
				| []
		),
		row!(
			"Inspect"
				| ReadInspect
				| "Mountain"
				| String
				| "1"
				| Build
				| []
				| "Inspect mode value for the Mountain host."
				| []
		),
		row!(
			"Install"
				| ReadInstall
				| "Mountain"
				| Boolean
				| "true"
				| Build
				| []
				| "Install switch for the Mountain build profile."
				| []
		),
		row!(
			"LiveReloadPort"
				| ReadLiveReloadPort
				| "Mountain"
				| Integer
				| "8129"
				| Build
				| []
				| "Live reload port for the Mountain development host."
				| []
		),
		row!(
			"NetworkCocoonPort"
				| ReadNetworkCocoonPort
				| "Mountain"
				| Integer
				| "50052"
				| Build
				| []
				| "Cocoon network port for the Mountain host."
				| []
		),
		row!(
			"NetworkMountainPort"
				| ReadNetworkMountainPort
				| "Mountain"
				| Integer
				| "50051"
				| Build
				| []
				| "Mountain network port for the Mountain host."
				| []
		),
		row!(
			"Pack"
				| ReadPack
				| "Mountain"
				| String
				| ""
				| Build
				| []
				| "Pack selection for the Mountain build profile."
				| []
		),
		row!(
			"ProductApplicationName"
				| ReadProductApplicationName
				| "Mountain"
				| String
				| "fiddee"
				| Build
				| []
				| "Product application name baked into the Mountain build profile."
				| []
		),
		row!(
			"ProductDataFolderName"
				| ReadProductDataFolderName
				| "Mountain"
				| String
				| ".fiddee"
				| Build
				| []
				| "Product data folder name baked into the Mountain build profile."
				| []
		),
		row!(
			"ProductEmbedderIdentifier"
				| ReadProductEmbedderIdentifier
				| "Mountain"
				| String
				| "fiddee-desktop"
				| Build
				| []
				| "Product embedder identifier baked into the Mountain build profile."
				| []
		),
		row!(
			"ProductNameLong"
				| ReadProductNameLong
				| "Mountain"
				| String
				| "FIDDEE"
				| Build
				| []
				| "Long product display name baked into the Mountain build profile."
				| []
		),
		row!(
			"ProductNameShort"
				| ReadProductNameShort
				| "Mountain"
				| String
				| "FIDDEE"
				| Build
				| []
				| "Short product display name baked into the Mountain build profile."
				| []
		),
		row!(
			"ProductServerApplicationName"
				| ReadProductServerApplicationName
				| "Mountain"
				| String
				| "fiddee-server"
				| Build
				| []
				| "Server application name baked into the Mountain build profile."
				| []
		),
		row!(
			"Record"
				| ReadRecord
				| "Mountain"
				| String
				| "0"
				| Build
				| []
				| "Record switch value for the Mountain build profile."
				| []
		),
		row!(
			"Require"
				| ReadRequire
				| "Mountain"
				| Integer
				| { crate::Environment::Toolchain::Requirement::Node_Minimum_Text }
				| Build
				| []
				| "Runtime Node minimum major for the bundled extension host; 20 by default, Require overrides."
				| []
		),
		row!(
			"TierShim"
				| ReadTierShim
				| "Mountain"
				| String
				| "None"
				| Build
				| []
				| "Tier shim mode for the Mountain host."
				| []
		),
		row!(
			"Watch"
				| ReadWatch
				| "Mountain"
				| Boolean
				| "true"
				| Build
				| []
				| "Watch switch for the Mountain development host."
				| []
		),
		row!(
			"LAND_VSCODE_SOURCE"
				| ReadLandVSCodeSource
				| "Rest"
				| Path
				| ""
				| Build
				| []
				| "Upstream VS Code checkout root override for Rest fact derivation; empty uses the pinned Editor tree."
				| [
					"Element/Rest/Configuration/Source/Fact/Upstream/Identity.rs"
				]
		),
	];

	ROWS
}

/// Look one row up by its exact environment-variable name.
pub fn Find(Name: &str) -> Option<&'static Row> {
	Rows().iter().find(|Each| Each.Name == Name)
}
