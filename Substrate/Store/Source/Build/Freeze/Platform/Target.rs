//! # LibraryStore::Build::Freeze::Platform::Target: the build target axes
//!
//! ## Contract
//!
//! - `Target::Fn(Env) -> Target`: resolve the OS and host mode from the build
//!   environment and expose the axes `platform.ts` branches on.
//! - `Label() -> String`: the derivation label written on every row
//!   (`host/<os>` for native and Node targets, `<mode>/<os>` otherwise).
//! - `MUST` prefer an explicit `PlatformOS`/`PlatformHost` override, then the
//!   Cargo target OS, then the host OS.
//!
//! ## Limits
//!
//! - Unknown `PlatformOS`/`PlatformHost` values fall back to the detected axis
//!   instead of refusing, so a typo cannot freeze a wrong target silently
//!   without changing the derivation label (the detected value is recorded).

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

/// The build target a `platform.ts` flag is frozen for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
	/// `windows` | `macos` | `linux` | the host's own OS string.
	pub OS: String,

	/// `native` | `node` | `web` | `worker` | `electron`.
	pub Host: String,

	/// The native `nodeProcess` branch is taken (`native`, `node`,
	/// `electron`).
	pub Native: bool,

	/// The web `navigator` branch is taken (`web`, `worker`).
	pub Web: bool,

	/// The Electron renderer branch is taken.
	pub Electron: bool,

	/// A web worker is the runtime.
	pub Worker: bool,

	/// A CI environment is declared.
	pub CI: bool,

	/// A mobile device is declared (`PlatformMobile`).
	pub Mobile: bool,

	/// iOS is declared (`PlatformIOS`).
	pub IOS: bool,

	/// ChromeOS is declared (`PlatformChromeOS`).
	pub ChromeOS: bool,

	/// A Linux snap is declared (`PlatformLinuxSnap`).
	pub LinuxSnap: bool,
}

impl Target {
	/// Resolve the target from the merged build environment.
	pub fn Fn(Env: &BBTreeMap<String, String>) -> Self {
		let OS = OS_Of(Env);

		let Host = Host_Of(Env);

		let Web = Host == "web" || Host == "worker";

		let Worker = Host == "worker";

		let Electron = Host == "electron";

		let Native = !Web;

		let Flag = |Key: &str| {
			Env.get(Key)
				.map(|Each| Each.eq_ignore_ascii_case("true"))
				.unwrap_or(false)
		};

		// Explicit only: ambient CI markers differ between a developer shell
		// and a CI runner, and a freeze set must be reproducible from the
		// declared build environment alone.
		let CI = Flag("PlatformCI");

		Target {
			LinuxSnap: Flag("PlatformLinuxSnap") && OS == "linux",

			ChromeOS: Flag("PlatformChromeOS"),

			IOS: Flag("PlatformIOS"),

			Mobile: Flag("PlatformMobile"),

			CI,

			Worker,

			Electron,

			Web,

			Native,

			Host,

			OS,
		}
	}

	/// The derivation label written on every row.
	pub fn Label(&self) -> String {
		match self.Host.as_str() {
			"native" | "node" => format!("host/{}", self.OS),

			Other => format!("{Other}/{}", self.OS),
		}
	}
}

fn Normalize(Value: &str) -> Option<&'static str> {
	match Value.to_ascii_lowercase().as_str() {
		"windows" | "win32" | "win" => Some("windows"),

		"macos" | "darwin" | "mac" | "osx" => Some("macos"),

		"linux" => Some("linux"),

		_ => None,
	}
}

fn OS_Of(Env: &BBTreeMap<String, String>) -> String {
	for Key in ["PlatformOS", "TargetOS", "CARGO_CFG_TARGET_OS"] {
		if let Some(Value) = Env.get(Key) {
			if let Some(Known) = Normalize(Value) {
				return Known.to_string();
			}
		}
	}

	Normalize(std::env::consts::OS)
		.map(str::to_string)
		.unwrap_or_else(|| std::env::consts::OS.to_string())
}

fn Host_Of(Env: &BBTreeMap<String, String>) -> String {
	if let Some(Value) = Env.get("PlatformHost") {
		match Value.to_ascii_lowercase().as_str() {
			"native" | "tauri" | "desktop" | "node" => {
				return match Value.eq_ignore_ascii_case("node") {
					true => "node".to_string(),

					false => "native".to_string(),
				};
			},

			"web" | "browser" => return "web".to_string(),

			"worker" | "webworker" | "web-worker" => {
				return "worker".to_string();
			},

			"electron" => return "electron".to_string(),

			_ => {},
		}
	}

	let Is = |Key: &str, Value: &str| {
		Env.get(Key)
			.map(|Each| Each.eq_ignore_ascii_case(Value))
			.unwrap_or(false)
	};

	if Is("Electron", "true")
		|| Is("Variant", "Electron")
		|| Is("LandPreset", "Electron")
	{
		return "electron".to_string();
	}

	// The route preset names the runtime shell directly (`Route/Table/
	// Presets.rs`): Electron is the Electron renderer, Worker runs the
	// workbench in a web worker, the *Browser presets serve a browser page,
	// and the Node/Headless presets run the Node server tree. `WorkerBrowser`
	// is a browser page with a worker extension host, not a worker runtime.
	if let Some(Preset) = Env.get("LandPreset") {
		match Preset.as_str() {
			"Electron" => return "electron".to_string(),

			"Worker" => return "worker".to_string(),

			"GroveWeb" | "ServerBrowser" | "WorkerBrowser" | "Browser" => {
				return "web".to_string();
			},

			"Headless" | "HeadlessWorker" | "ServerNode" => {
				return "node".to_string();
			},

			_ => {},
		}
	}

	if Is("Browser", "true")
		|| Is("Variant", "Browser")
		|| Is("Variant", "Bundled/Browser")
	{
		return "web".to_string();
	}

	if Is("Variant", "Worker") {
		return "worker".to_string();
	}

	if Is("Variant", "Node")
		|| ["Server", "ExtensionHost", "ExtensionHostWorker"]
			.iter()
			.any(|Value| Is("Product", Value))
	{
		return "node".to_string();
	}

	"native".to_string()
}
