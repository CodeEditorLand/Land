//! # Hosted::Environment::Toolchain::Tool: the closed toolchain tool set
//!
//! ## Contract
//!
//! - `Tool`: every tool the shared resolver knows.
//! - `ALL`: every variant in authored order.
//! - `As_Str`/`From_Str`: stable lowercase tool words for plans, diagnostics
//!   and reports.
//!
//! ## Limits
//!
//! - Pure enum; it carries no executable, version or requirement.

/// One tool the shared toolchain resolver knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tool {

	/// The Cargo build driver.
	Cargo,

	/// The Rust compiler.
	Rustc,

	/// The Rust documentation renderer.
	Rustdoc,

	/// The Node.js runtime.
	Node,

	/// The npm package manager.
	Npm,

	/// The pnpm package manager.
	Pnpm,

	/// The native linker selected for the target.
	Linker,

	/// The Protocol Buffer compiler.
	Protoc,

	/// The Tauri command line interface.
	TauriCLI,

	/// The Microsoft Visual C++ toolchain.
	MSVC,

	/// The LLVM toolchain.
	LLVM,
}

impl Tool {

	/// Every tool in authored order.
	pub const ALL:&[Tool] = &[
		Tool::Cargo,

		Tool::Rustc,

		Tool::Rustdoc,

		Tool::Node,

		Tool::Npm,

		Tool::Pnpm,

		Tool::Linker,

		Tool::Protoc,

		Tool::TauriCLI,

		Tool::MSVC,

		Tool::LLVM,
	];

	/// Stable lowercase tool word.
	pub fn As_Str(self) -> &'static str {
		match self {
			Tool::Cargo => "cargo",

			Tool::Rustc => "rustc",

			Tool::Rustdoc => "rustdoc",

			Tool::Node => "node",

			Tool::Npm => "npm",

			Tool::Pnpm => "pnpm",

			Tool::Linker => "linker",

			Tool::Protoc => "protoc",

			Tool::TauriCLI => "tauri-cli",

			Tool::MSVC => "msvc",

			Tool::LLVM => "llvm",
		}
	}

	/// Resolve one stable tool word back to its variant.
	pub fn From_Str(Text:&str) -> Option<Tool> {
		Tool::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
	}
}
