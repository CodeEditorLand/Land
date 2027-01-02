//! # Hosted::Cache::Layout: one shared root and child scheme for every cache
//!
//! ## Contract
//!
//! - `Kind`: the typed shared cache family: `Stage`, `Emit`, `Fact`,
//!   `Rest_Build`, `Rest_Test_Compile`, `Frontend`, `Bundle`, `Registry` and
//!   `Scan` (the shared `Hosted::Scan` collector parsed-metadata and
//!   directory-manifest cache) and `Mountain_Script` (the Mountain build
//!   script's incremental script-transpile manifest cache), declared once by
//!   `Layout_Kind!`; a row carries the family's `Directory`, `Namespace`,
//!   `Limits_Prefix`, `Override_Env` and override reader, and `All()` comes
//!   from the same rows.
//! - `Directory(Kind)`: the family's child directory below the shared cache
//!   base: `stage-cache`, `emit-cache`, `fact-cache`, `rest-build-cache`,
//!   `rest-test-compile`, `frontend-cache`, `bundle-cache`, `registry-cache`,
//!   `scan-cache` and `land-build-reactor`.
//! - `Namespace(Kind)`: the family's fixed `Hosted::Cache::Manager` namespace
//!   when it owns one (`eliminate-emit`, `rest-test-compile`,
//!   `maintain-frontend`, `maintain-bundle`, `maintain-registry`,
//!   `collector-scan`, `mountain-script`); `None` for families whose namespaces
//!   are caller-chosen or that store a redb database (`Stage`, `Fact`,
//!   `Rest_Build`).
//! - `Limits_Prefix(Kind)`: the environment prefix `Limits::From_Env` reads for
//!   the family (`LAND_STAGE_CACHE`, `LAND_REACTOR_EMIT_CACHE`,
//!   `LAND_REACTOR_REST_CACHE`, `LAND_REACTOR_FRONTEND_CACHE`,
//!   `LAND_REACTOR_BUNDLE_CACHE`, `LAND_SCAN_CACHE`,
//!   `LAND_MOUNTAIN_SCRIPT_CACHE`); `Fact` keeps its own
//!   `LAND_FACT_CACHE_MAX_BYTES` budget and `Registry` keeps its legacy
//!   `LAND_REACTOR_REGISTRY_*` knob names, so both return `None`.
//! - `Override_Env(Kind)`: the typed location override variable when the family
//!   has one (`LAND_REACTOR_BUILD_CACHE`, `LAND_REACTOR_REST_CACHE`,
//!   `LAND_REACTOR_FRONTEND_CACHE`, `LAND_REACTOR_BUNDLE_CACHE`,
//!   `LAND_REACTOR_REGISTRY_CACHE`).
//! - `Limits(Kind) -> Limits`: the family's shared limits policy: `From_Env` of
//!   `Limits_Prefix(Kind)` when the family has one, otherwise
//!   `Limits::default`.
//! - `Knob(Kind, Suffix) -> Option<u64>`: one family-specific numeric knob read
//!   as `{Limits_Prefix(Kind)}_{Suffix}` (for example `TEMP_GRACE_SECS` or
//!   `MAX_RECORDS`), so cache owners never spell a family environment prefix
//!   themselves; malformed or unset values are `None`.
//! - `Root(Root) -> PathBuf`: alias of `Shared::Root`, the one shared cache
//!   base for the checkout owning `Root`.
//! - `Directory(Root, Kind) -> PathBuf`: the default family directory,
//!   `<Shared::Root(Root)>/<Directory(Kind)>`.
//! - `Resolve(Root, Kind) -> PathBuf`: `Directory` with the family's location
//!   override applied: an absolute override wins, a relative one resolves
//!   against the workspace root owning `Root`, and an unset or empty value
//!   keeps the default.
//! - `All() -> &'static [Kind]`: every family in stable order for shared size
//!   accounting and diagnostics.
//!
//! ## Limits
//!
//! - Layout is a location scheme only, never an identity: cache keys and
//!   digests never include the resolved directory.
//! - `Resolve` never creates directories and reads the environment afresh.
//! - `Kind::Fact` supplies the shared fallback directory for the Store-owned
//!   redb fact cache; the Rest resolver passes it to
//!   `Hosted::FactScan::Configuration::Resolve`, which keeps its own
//!   `LAND_FACT_CACHE_DIR` and `$CARGO_TARGET_DIR/fact-cache` overrides.
//! - `Namespace` and `Limits_Prefix` stay `const fn` because their owners
//!   evaluate them in `const` items (`Scan::Cache::Limits_Prefix`,
//!   `Cache::Family::SCAN_NAMESPACE`); `Layout.rs` declares every family once
//!   and does not keep a second per-family list in a caller.

use std::path::{Path, PathBuf};

/// Declares the one authored cache-family table: the closed `Kind` enum, its
/// directory, namespace, limits-prefix and override columns, and `All()` from
/// the same rows.
macro_rules! Layout_Kind {
	($(
		Kind::$Variant:ident => {
			Directory: $Directory:literal,
			Namespace: $Namespace:expr,
			Limits_Prefix: $Limits_Prefix:expr,
			Override_Env: $Override_Env:expr,
			Override_Typed: $Override_Typed:expr $(,)?
		}
	),+ $(,)?
	) => {
		/// One shared cache family under `Hosted::Cache::Shared::Root`.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum Kind {
			$($Variant,)+
		}

		impl Kind {
			/// Child directory name below the shared cache base.
			pub fn Directory(&self) -> &'static str {
				match self {
					$(Kind::$Variant => $Directory,)+
				}
			}

			/// Fixed manager namespace when the family owns one.
			pub const fn Namespace(&self) -> Option<&'static str> {
				match self {
					$(Kind::$Variant => $Namespace,)+
				}
			}

			/// Environment prefix for `Limits::From_Env` when the family has one.
			pub const fn Limits_Prefix(&self) -> Option<&'static str> {
				match self {
					$(Kind::$Variant => $Limits_Prefix,)+
				}
			}

			/// Typed location override variable when the family has one.
			pub fn Override_Env(&self) -> Option<&'static str> {
				match self {
					$(Kind::$Variant => $Override_Env,)+
				}
			}

			/// Whether the override variable is read through the typed Land
			/// Reactor build-cache accessor instead of the generic environment
			/// reader.
			fn Override_Typed(&self) -> bool {
				match self {
					$(Kind::$Variant => $Override_Typed,)+
				}
			}
		}

		/// Every shared cache family in stable order.
		pub fn All() -> &'static [Kind] {
			&[$(Kind::$Variant),+]
		}
	};
}

Layout_Kind! {
	Kind::Stage => {
		Directory: "stage-cache",
		Namespace: None,
		Limits_Prefix: Some("LAND_STAGE_CACHE"),
		Override_Env: None,
		Override_Typed: false,
	},

	Kind::Emit => {
		Directory: "emit-cache",
		Namespace: Some("eliminate-emit"),
		Limits_Prefix: Some("LAND_REACTOR_EMIT_CACHE"),
		Override_Env: Some("LAND_REACTOR_BUILD_CACHE"),
		Override_Typed: true,
	},

	Kind::Fact => {
		Directory: "fact-cache",
		Namespace: None,
		Limits_Prefix: None,
		Override_Env: None,
		Override_Typed: false,
	},

	Kind::Rest_Build => {
		Directory: "rest-build-cache",
		Namespace: None,
		Limits_Prefix: Some("LAND_REACTOR_REST_CACHE"),
		Override_Env: Some("LAND_REACTOR_REST_CACHE"),
		Override_Typed: false,
	},

	Kind::Rest_Test_Compile => {
		Directory: "rest-test-compile",
		Namespace: Some("rest-test-compile"),
		Limits_Prefix: Some("LAND_REACTOR_REST_CACHE"),
		Override_Env: None,
		Override_Typed: false,
	},

	Kind::Frontend => {
		Directory: "frontend-cache",
		Namespace: Some("maintain-frontend"),
		Limits_Prefix: Some("LAND_REACTOR_FRONTEND_CACHE"),
		Override_Env: Some("LAND_REACTOR_FRONTEND_CACHE"),
		Override_Typed: false,
	},

	Kind::Bundle => {
		Directory: "bundle-cache",
		Namespace: Some("maintain-bundle"),
		Limits_Prefix: Some("LAND_REACTOR_BUNDLE_CACHE"),
		Override_Env: Some("LAND_REACTOR_BUNDLE_CACHE"),
		Override_Typed: false,
	},

	Kind::Registry => {
		Directory: "registry-cache",
		Namespace: Some("maintain-registry"),
		Limits_Prefix: None,
		Override_Env: Some("LAND_REACTOR_REGISTRY_CACHE"),
		Override_Typed: false,
	},

	Kind::Scan => {
		Directory: "scan-cache",
		Namespace: Some("collector-scan"),
		Limits_Prefix: Some("LAND_SCAN_CACHE"),
		Override_Env: None,
		Override_Typed: false,
	},

	Kind::Mountain_Script => {
		Directory: "land-build-reactor",
		Namespace: Some("mountain-script"),
		Limits_Prefix: Some("LAND_MOUNTAIN_SCRIPT_CACHE"),
		Override_Env: None,
		Override_Typed: false,
	},
}

/// The shared cache base for the checkout owning `Root`.
pub fn Root(Root: &Path) -> PathBuf { super::Shared::Root(Root) }

/// The shared limits policy for `Kind` from its layout environment prefix.
pub fn Limits(Kind: Kind) -> super::Limits::Limits {
	match Kind.Limits_Prefix() {
		Some(Prefix) => super::Limits::Limits::From_Env(Prefix),

		None => super::Limits::Limits::default(),
	}
}

/// Read one numeric family knob as `{Limits_Prefix(Kind)}_{Suffix}`.
pub fn Knob(Kind: Kind, Suffix: &str) -> Option<u64> {
	let Prefix = Kind.Limits_Prefix()?;

	crate::Environment::Read::String(&format!("{Prefix}_{Suffix}"))?
		.trim()
		.parse::<u64>()
		.ok()
}

/// The default directory of `Kind` for the checkout owning `Root`.
pub fn Directory(Root: &Path, Kind: Kind) -> PathBuf {
	super::Shared::Root(Root).join(Kind.Directory())
}

/// The directory of `Kind` with its typed location override applied.
pub fn Resolve(Root: &Path, Kind: Kind) -> PathBuf {
	let Default = Directory(Root, Kind);

	let Some(Name) = Kind.Override_Env() else {
		return Default;
	};

	let Explicit = match Kind.Override_Typed() {
		true => crate::Environment::Typed::ReadLandReactorBuildCache(),

		false => crate::Environment::Read::String(Name),
	};

	let Some(Explicit) = Explicit else {
		return Default;
	};

	let Explicit = Explicit.trim();

	if Explicit.is_empty() {
		return Default;
	}

	let Workspace = crate::File::Reads::Workspace_Root::Fn(Root)
		.unwrap_or_else(|| Root.to_path_buf());

	let Given = PathBuf::from(Explicit);

	if Given.is_absolute() { Given } else { Workspace.join(Given) }
}

#[cfg(test)]
mod Tests {
	use super::{All, Kind};

	/// Whether values are non-empty and unique.
	fn Unique(Values: &[&str]) -> bool {
		let mut Seen: Vec<&str> = Vec::new();

		for &Each in Values {
			if Each.is_empty() || Seen.contains(&Each) {
				return false;
			}

			Seen.push(Each);
		}

		true
	}

	#[test]
	fn Layout_Declares_Every_Family_In_Stable_Order() {
		let Expected = [
			Kind::Stage,
			Kind::Emit,
			Kind::Fact,
			Kind::Rest_Build,
			Kind::Rest_Test_Compile,
			Kind::Frontend,
			Kind::Bundle,
			Kind::Registry,
			Kind::Scan,
			Kind::Mountain_Script,
		];

		assert_eq!(
			All(),
			Expected.as_slice(),
			"the families keep their stable declaration order"
		);

		let Directories: Vec<&str> =
			All().iter().map(|Each| Each.Directory()).collect();

		assert!(Unique(&Directories), "every family has its own directory");

		let Namespaces: Vec<&str> = All()
			.iter()
			.filter_map(|Each| Each.Namespace())
			.collect();

		assert!(
			Unique(&Namespaces),
			"every fixed manager namespace belongs to one family"
		);

		let Prefixes: Vec<&str> = All()
			.iter()
			.filter_map(|Each| Each.Limits_Prefix())
			.collect();

		assert!(
			Unique(&Prefixes),
			"every limits prefix belongs to one family"
		);

		let Overrides: Vec<&str> = All()
			.iter()
			.filter_map(|Each| Each.Override_Env())
			.collect();

		assert!(
			Unique(&Overrides),
			"every override variable belongs to one family"
		);
	}

	#[test]
	fn Layout_Metadata_Helper_Refuses_Empty_And_Repeated_Values() {
		assert!(Unique(&["stage-cache", "emit-cache"]));

		assert!(!Unique(&["stage-cache", "stage-cache"]));

		assert!(!Unique(&[""]));
	}

	#[test]
	fn Layout_Prefix_And_Namespace_Stay_Const_Evaluable() {
		const Scan: &str = match Kind::Scan.Limits_Prefix() {
			Some(Value) => Value,

			None => "",
		};

		assert_eq!(Scan, "LAND_SCAN_CACHE");

		const Emit: Option<&str> = Kind::Emit.Namespace();

		assert_eq!(Emit, Some("eliminate-emit"));
	}
}
