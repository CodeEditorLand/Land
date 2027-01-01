//! # Build::Build: one build script's Cargo directives as data

/// One build script's Cargo directives as data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildBuild {
	/// Paths Cargo must watch (`cargo:rerun-if-changed=...`).
	pub Rerun: Vec<String>,

	/// Environment names Cargo must watch (`cargo:rerun-if-env-changed=...`).
	pub Env_Watch: Vec<String>,

	/// Environment values for the crate (`cargo:rustc-env=K=V`).
	pub Env: Vec<(String, String)>,

	/// Enabled cfg flags (`cargo:rustc-cfg=K` or `K="V"`).
	pub Cfg: Vec<(String, Option<String>)>,

	/// Known cfg names (`cargo:rustc-check-cfg=cfg(...)`).
	pub Check: Vec<String>,

	/// Build-script warnings (`cargo:warning=...`).
	pub Warning: Vec<String>,
}

pub mod Cfg_Value;

pub mod Check;

pub mod Digest;

pub mod Emit;

pub mod Emit_Watch;

pub mod Emit_Watch_Env;

pub mod Flag;

pub mod From_Cfg;

pub mod Is_Empty;

pub mod Len;

pub mod Lines;

pub mod Merge;

pub mod New;

pub mod Parse;

pub mod Set;

pub mod Text;

pub mod Validate;

pub mod Value;

pub mod Warn;

pub mod Watch;

pub mod Watch_Env;

pub mod Watch_Env_Exact;

pub mod Watch_Exact;

pub mod Watch_Existing;
