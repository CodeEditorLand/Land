//! # Hosted::Environment::Toolchain::Table: the one authored toolchain descriptor table
//!
//! ## Contract
//!
//! - `Rows`: one `Descriptor` per `Tool::ALL` entry, in authored order.
//! - `Find(Tool)`: the single row for a tool.
//! - Every override name MUST be a row in `Environment::Registry::Rows()`.
//!
//! ## Limits
//!
//! - Rows carry no required versions; the pinned manifest owns those.

/// Every toolchain descriptor in authored order.
pub fn Rows() -> &'static [Descriptor] {
	static ROWS: &[Descriptor] = &[
		Descriptor {
			Tool: Tool::Cargo,

			Program: "cargo",

			Alternates: &[],

			Overrides: &["CARGO"],

			Version_Overrides: &["RUSTUP_TOOLCHAIN"],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Cargo build driver; RUSTUP_TOOLCHAIN overrides the selected channel.",
		},
		Descriptor {
			Tool: Tool::Rustc,

			Program: "rustc",

			Alternates: &[],

			Overrides: &["RUSTC"],

			Version_Overrides: &["RUSTUP_TOOLCHAIN"],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Rust compiler; RUSTUP_TOOLCHAIN overrides the selected channel.",
		},
		Descriptor {
			Tool: Tool::Rustdoc,

			Program: "rustdoc",

			Alternates: &[],

			Overrides: &["RUSTDOC"],

			Version_Overrides: &["RUSTUP_TOOLCHAIN"],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Rust documentation renderer; RUSTUP_TOOLCHAIN overrides the selected channel.",
		},
		Descriptor {
			Tool: Tool::Node,

			Program: "node",

			Alternates: &[],

			Overrides: &["Node"],

			Version_Overrides: &["LAND_NODE_VERSION"],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Node.js runtime; LAND_NODE_VERSION overrides the host version.",
		},
		Descriptor {
			Tool: Tool::Npm,

			Program: "npm",

			Alternates: &[],

			Overrides: &["NPM"],

			Version_Overrides: &["LAND_NPM_VERSION"],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "npm package manager; LAND_NPM_VERSION overrides the host version.",
		},
		Descriptor {
			Tool: Tool::Pnpm,

			Program: "pnpm",

			Alternates: &[],

			Overrides: &["PNPM"],

			Version_Overrides: &[],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "pnpm package manager.",
		},
		Descriptor {
			Tool: Tool::Linker,

			Program: "rust-lld",

			Alternates: &["lld-link", "link"],

			Overrides: &["LAND_LINKER"],

			Version_Overrides: &[],

			Probe_Arguments: &[],

			Override_Arguments: &[],

			Capability: Capability::Presence,

			Docs: "Native linker; rust-lld is the workspace Windows linker.",
		},
		Descriptor {
			Tool: Tool::Protoc,

			Program: "protoc",

			Alternates: &[],

			Overrides: &["PROTOC"],

			Version_Overrides: &[],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Protocol Buffer compiler.",
		},
		Descriptor {
			Tool: Tool::TauriCLI,

			Program: "pnpm",

			Alternates: &[],

			Overrides: &["TAURI_CLI"],

			Version_Overrides: &[],

			Probe_Arguments: &["tauri", "--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "Tauri CLI invoked through pnpm tauri.",
		},
		Descriptor {
			Tool: Tool::MSVC,

			Program: "cl",

			Alternates: &["link"],

			Overrides: &["VCINSTALLDIR", "VSINSTALLDIR", "VCToolsInstallDir"],

			Version_Overrides: &[],

			Probe_Arguments: &[],

			Override_Arguments: &[],

			Capability: Capability::Presence,

			Docs: "Microsoft Visual C++ toolchain; VCINSTALLDIR, VSINSTALLDIR or VCToolsInstallDir names the installation root.",
		},
		Descriptor {
			Tool: Tool::LLVM,

			Program: "llvm-config",

			Alternates: &["clang"],

			Overrides: &["LLVM_CONFIG"],

			Version_Overrides: &[],

			Probe_Arguments: &["--version"],

			Override_Arguments: &["--version"],

			Capability: Capability::Version,

			Docs: "LLVM toolchain through llvm-config or clang.",
		},
	];

	ROWS
}

/// The descriptor row for one tool.
pub fn Find(Tool: Tool) -> Option<&'static Descriptor> {
	Rows().iter().find(|Each| Each.Tool == Tool)
}

use super::{
	Descriptor::{Capability, Descriptor},
	Tool::Tool,
};
