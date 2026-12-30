//! # Hosted::Cache::Layout: one shared root and child scheme for every cache
//!
//! ## Contract
//!
//! - `Kind`: the typed shared cache family: `Stage`, `Emit`, `Fact`,
//!   `Rest_Build`, `Rest_Test_Compile`, `Frontend`, `Bundle`, `Registry` and
//!   `Scan` (the shared `Hosted::Scan` collector parsed-metadata and
//!   directory-manifest cache).
//! - `Directory(Kind)`: the family's child directory below the shared cache
//!   base: `stage-cache`, `emit-cache`, `fact-cache`, `rest-build-cache`,
//!   `rest-test-compile`, `frontend-cache`, `bundle-cache`,
//!   `registry-cache` and `scan-cache`.
//! - `Namespace(Kind)`: the family's fixed `Hosted::Cache::Manager` namespace
//!   when it owns one (`eliminate-emit`, `rest-test-compile`,
//!   `maintain-frontend`, `maintain-bundle`, `maintain-registry`,
//!   `collector-scan`); `None` for
//!   families whose namespaces are caller-chosen or that store a redb database
//!   (`Stage`, `Fact`, `Rest_Build`).
//! - `Limits_Prefix(Kind)`: the environment prefix `Limits::From_Env` reads for
//!   the family (`LAND_STAGE_CACHE`, `LAND_REACTOR_EMIT_CACHE`,
//!   `LAND_REACTOR_REST_CACHE`, `LAND_REACTOR_FRONTEND_CACHE`,
//!   `LAND_REACTOR_BUNDLE_CACHE`, `LAND_SCAN_CACHE`); `Fact` keeps its own
//!   `LAND_FACT_CACHE_MAX_BYTES` budget and `Registry` keeps its legacy
//!   `LAND_REACTOR_REGISTRY_*` knob names, so both return `None`.
//! - `Override_Env(Kind)`: the typed location override variable when the family
//!   has one (`LAND_REACTOR_BUILD_CACHE`, `LAND_REACTOR_REST_CACHE`,
//!   `LAND_REACTOR_FRONTEND_CACHE`, `LAND_REACTOR_BUNDLE_CACHE`,
//!   `LAND_REACTOR_REGISTRY_CACHE`).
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

use std::path::{Path, PathBuf};

/// One shared cache family under `Hosted::Cache::Shared::Root`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	Stage,

	Emit,

	Fact,

	Rest_Build,

	Rest_Test_Compile,

	Frontend,

	Bundle,

	Registry,

	Scan,
}

impl Kind {
	/// Child directory name below the shared cache base.
	pub fn Directory(&self) -> &'static str {
		match self {
			Kind::Stage => "stage-cache",

			Kind::Emit => "emit-cache",

			Kind::Fact => "fact-cache",

			Kind::Rest_Build => "rest-build-cache",

			Kind::Rest_Test_Compile => "rest-test-compile",

			Kind::Frontend => "frontend-cache",

			Kind::Bundle => "bundle-cache",

			Kind::Registry => "registry-cache",

			Kind::Scan => "scan-cache",
		}
	}

	/// Fixed manager namespace when the family owns one.
	pub const fn Namespace(&self) -> Option<&'static str> {
		match self {
			Kind::Emit => Some("eliminate-emit"),

			Kind::Rest_Test_Compile => Some("rest-test-compile"),

			Kind::Frontend => Some("maintain-frontend"),

			Kind::Bundle => Some("maintain-bundle"),

			Kind::Registry => Some("maintain-registry"),

			Kind::Scan => Some("collector-scan"),

			Kind::Stage | Kind::Fact | Kind::Rest_Build => None,
		}
	}

	/// Environment prefix for `Limits::From_Env` when the family has one.
	pub const fn Limits_Prefix(&self) -> Option<&'static str> {
		match self {
			Kind::Stage => Some("LAND_STAGE_CACHE"),

			Kind::Emit => Some("LAND_REACTOR_EMIT_CACHE"),

			Kind::Rest_Build | Kind::Rest_Test_Compile => {
				Some("LAND_REACTOR_REST_CACHE")
			},

			Kind::Frontend => Some("LAND_REACTOR_FRONTEND_CACHE"),

			Kind::Bundle => Some("LAND_REACTOR_BUNDLE_CACHE"),

			Kind::Scan => Some("LAND_SCAN_CACHE"),

			Kind::Fact | Kind::Registry => None,
		}
	}

	/// Typed location override variable when the family has one.
	pub fn Override_Env(&self) -> Option<&'static str> {
		match self {
			Kind::Emit => Some("LAND_REACTOR_BUILD_CACHE"),

			Kind::Rest_Build => Some("LAND_REACTOR_REST_CACHE"),

			Kind::Frontend => Some("LAND_REACTOR_FRONTEND_CACHE"),

			Kind::Bundle => Some("LAND_REACTOR_BUNDLE_CACHE"),

			Kind::Registry => Some("LAND_REACTOR_REGISTRY_CACHE"),

			Kind::Stage | Kind::Fact | Kind::Rest_Test_Compile | Kind::Scan => None,
		}
	}
}

/// Every shared cache family in stable order.
pub fn All() -> &'static [Kind] {
	&[
		Kind::Stage,
		Kind::Emit,
		Kind::Fact,
		Kind::Rest_Build,
		Kind::Rest_Test_Compile,
		Kind::Frontend,
		Kind::Bundle,
		Kind::Registry,

		Kind::Scan,
	]
}

/// The shared cache base for the checkout owning `Root`.
pub fn Root(Root:&Path) -> PathBuf { super::Shared::Root(Root) }

/// The default directory of `Kind` for the checkout owning `Root`.
pub fn Directory(Root:&Path, Kind:Kind) -> PathBuf {
	super::Shared::Root(Root).join(Kind.Directory())
}

/// The directory of `Kind` with its typed location override applied.
pub fn Resolve(Root:&Path, Kind:Kind) -> PathBuf {
	let Default = Directory(Root, Kind);

	let Some(Name) = Kind.Override_Env() else {
		return Default;
	};

	let Explicit = match Kind {
		Kind::Emit => crate::Environment::Typed::ReadLandReactorBuildCache(),

		_ => crate::Environment::Read::String(Name),
	};

	let Some(Explicit) = Explicit else {
		return Default;
	};

	let Explicit = Explicit.trim();

	if Explicit.is_empty() {
		return Default;
	}

	let Workspace = crate::File::Workspace_Root::Fn(Root)
		.unwrap_or_else(|| Root.to_path_buf());

	let Given = PathBuf::from(Explicit);

	if Given.is_absolute() { Given } else { Workspace.join(Given) }
}
