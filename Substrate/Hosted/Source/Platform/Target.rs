//! # Hosted::Platform::Target: the one supported build-platform table and triple mapping
//!
//! ## Contract
//!
//! - `Const`: every platform a release covers plus the known Linux arm64
//!   triple the SideCar detector accepts: compile-time `OS`/`Arch` names, the
//!   Tauri target triple, the human-readable name and the `IsSupported` flag;
//!   each triple, name and support flag is stated once here.
//! - `Find(OS, Arch)`: row lookup by compile-time OS and architecture names.
//! - `Triple(OS, Arch)`: the row triple for a known pair; an unknown pair keeps
//!   the generic `{Arch}-{OS}` mapping (macOS -> `apple-darwin`, Linux ->
//!   `unknown-linux-gnu`, Windows -> `pc-windows-msvc`) with unknown halves
//!   passed through unchanged.
//!
//! ## Limits
//!
//! - Static release-coverage data: never probes the runtime host.

/// One platform row: compile-time OS and architecture names, the Tauri Rust
/// target triple, the human-readable name and whether a release build covers
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
	/// Compile-time operating system name (std::env::consts::OS spelling).
	pub OS: &'static str,

	/// Compile-time architecture name (std::env::consts::ARCH spelling).
	pub Arch: &'static str,

	/// The full Rust target triple (Tauri's contract).
	pub Triple: &'static str,

	/// The human-readable platform name.
	pub Name: &'static str,

	/// Whether a release build is supported on this platform.
	pub IsSupported: bool,
}

/// The one platform table: every platform a release covers plus the known
/// Linux arm64 triple the sidecar detector accepts. Every triple, name and
/// support flag is stated once here.
pub const Const: &[Row] = &[
	Row {
		OS: "macos",

		Arch: "aarch64",

		Triple: "aarch64-apple-darwin",

		Name: "macOS (Apple Silicon)",

		IsSupported: true,
	},

	Row {
		OS: "macos",

		Arch: "x86_64",

		Triple: "x86_64-apple-darwin",

		Name: "macOS (Intel)",

		IsSupported: true,
	},

	Row {
		OS: "linux",

		Arch: "x86_64",

		Triple: "x86_64-unknown-linux-gnu",

		Name: "Linux (x86_64)",

		IsSupported: true,
	},

	Row {
		OS: "windows",

		Arch: "x86_64",

		Triple: "x86_64-pc-windows-msvc",

		Name: "Windows (x86_64)",

		IsSupported: true,
	},

	Row {
		OS: "linux",

		Arch: "aarch64",

		Triple: "aarch64-unknown-linux-gnu",

		Name: "Linux (aarch64)",

		IsSupported: false,
	},
];

/// Finds one platform row by compile-time OS and architecture names.
pub fn Find(OS: &str, Arch: &str) -> Option<&'static Row> {
	Const.iter().find(|Each| Each.OS == OS && Each.Arch == Arch)
}

/// The target triple for one compile-time OS and architecture pair.
///
/// A row in `Const` supplies the triple; an unknown pair keeps the generic
/// `{Arch}-{OS}` mapping with macOS -> `apple-darwin`, Linux ->
/// `unknown-linux-gnu`, Windows -> `pc-windows-msvc` and unknown halves passed
/// through unchanged.
pub fn Triple(OS: &str, Arch: &str) -> String {
	match Find(OS, Arch) {
		Some(Row) => Row.Triple.to_string(),

		None => {
			let Arch = match Arch {
				"aarch64" => "aarch64",

				"x86_64" => "x86_64",

				Other => Other,
			};

			let OS = match OS {
				"macos" => "apple-darwin",

				"linux" => "unknown-linux-gnu",

				"windows" => "pc-windows-msvc",

				Other => Other,
			};

			format!("{Arch}-{OS}")
		},
	}
}
