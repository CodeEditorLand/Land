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

// One tool the shared toolchain resolver knows.
Carrier::Define_Closed_Enum!(
	Tool,
	Labels = [
		"cargo",
		"rustc",
		"rustdoc",
		"node",
		"npm",
		"pnpm",
		"linker",
		"protoc",
		"tauri-cli",
		"msvc",
		"llvm"
	],
	Cargo,
	Rustc,
	Rustdoc,
	Node,
	Npm,
	Pnpm,
	Linker,
	Protoc,
	TauriCLI,
	MSVC,
	LLVM
);
