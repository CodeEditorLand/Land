//! # LibraryStore::Build::Freeze::Platform::Rows: Freeze rows for platform.ts
//!
//! ## Contract
//!
//! - `Fn(Root, Variant, Env) -> Result<Vec<Freeze>, String>`: merge the store's
//!   `Env` rows with the build process environment, resolve the target, read
//!   the pinned `platform.ts` under `Root`, and emit one `Platform` Freeze row
//!   per flag keyed by `Variant`.
//! - Every row MUST carry `Digest_For::Fn(row)` and the target label as its
//!   `Derivation`.
//!
//! ## Limits
//!
//! - `Root` is optional: a scratch store with no Land root has no pinned source
//!   and falls back to the eleven host flags.
//! - The process environment overrides the store's `Env` rows for the target
//!   keys, because a profile build sets them only in its process.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// The pinned VS Code platform module, relative to the Land root.
pub const SourcePath: &str =
	"Dependency/Microsoft/Dependency/Editor/src/vs/base/common/platform.ts";

/// The target keys the process environment may override.
const Target_Keys: &[&str] = &[
	"PlatformOS",
	"TargetOS",
	"CARGO_CFG_TARGET_OS",
	"PlatformHost",
	"Variant",
	"LandPreset",
	"Product",
	"Electron",
	"Browser",
	"PlatformMobile",
	"PlatformIOS",
	"PlatformChromeOS",
	"PlatformLinuxSnap",
	"PlatformCI",
];

/// Emit the Platform Freeze rows for one variant.
///
/// # Errors
///
/// Returns the derivation error when the present `platform.ts` no longer
/// exports a core flag.
pub fn Fn(
	Root: Option<&Path>,

	Variant: &str,

	Envs: &[crate::Runtime::Env::Type],
) -> Result<Vec<Type>, String> {
	let mut Env: BBTreeMap<String, String> = Envs
		.iter()
		.map(|Each| (Each.Key.clone(), Each.Value.clone()))
		.collect();

	for Key in Target_Keys {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert((*Key).to_string(), Value);
		}
	}

	let Input = super::Derivation::Input {
		Root: Root.map(|Each| Each.to_path_buf()).unwrap_or_default(),

		Variant: Variant.to_string(),

		Env,
	};

	let Output = super::Derivation::PlatformFreeze::Compute(&Input)?;

	Ok(Output
		.Flags
		.into_iter()
		.map(|Flag| {
			let mut Row = Type {
				Derivation: Flag.Derivation,

				Digest: String::new(),

				ID: format!(
					"{Variant}/Platform/vs/base/common/platform/{}",
					Flag.Key
				),

				Key: Flag.Key,

				Kind: "Platform".to_string(),

				Target: "vs/base/common/platform".to_string(),

				Value: Flag.Value.to_string(),

				Variant: Variant.to_string(),
			};

			Row.Digest = Digest_For::Fn(&Row);

			Row
		})
		.collect())
}

use super::super::*;
