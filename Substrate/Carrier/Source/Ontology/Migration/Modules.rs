//! # Carrier::Ontology::Migration::Modules: sharded file-granular module inventory
//!
//! ## Contract
//!
//! - `ModuleFileRow::Struct` records one module file: path, inline module
//!   names, shared namespace classification, optional new path and origin;
//!   `SHARDS` aggregates the owner shards and `Iter`/`Files`/`Len` are
//!   lazy/zero-allocation views. Shard row counts derive from the rows
//!   (`ModuleShardRow::Struct::Len`, `Modules::Len`); shard headers carry no
//!   hand-maintained counts.
//! - Every out-of-line `mod X;` declaration is covered by its child file row;
//!   every inline module is listed in its owning file row (`Modules`).
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.

/// One file-granular module inventory row.
pub mod ModuleFileRow {
	/// One module file row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
	pub struct Struct {
		/// Source file path relative to the Land root (forward slashes).
		pub Path: &'static str,

		/// Inline module names declared in the file (nested paths joined by
		/// `::`).
		pub Modules: &'static [&'static str],

		/// Classification group id resolved in `Classification::GROUPS`.
		pub Classification: &'static str,

		/// Canonical target path when the module moves; `None` keeps Path.
		pub NewPath: Option<&'static str>,

		/// Declaration origin of the module file.
		pub Origin: super::super::Entry::DeclarationOrigin::Enum,
	}

	impl Struct {
		/// Canonical target path (`NewPath` when set, otherwise `Path`).
		pub fn New_Path(&self) -> &'static str {
			self.NewPath.unwrap_or(self.Path)
		}

		/// Whether the module declares inline modules.
		pub fn Has_Inline_Modules(&self) -> bool { !self.Modules.is_empty() }
	}
}

pub mod CommonCore;

pub mod Common;

pub mod CarrierCore;

pub mod Substrate;

pub mod Maintain;

pub mod Rest;

pub mod Mountain;

pub mod Elements;

pub mod TypeScript;

pub mod Generated;

/// One module inventory shard row.
pub mod ModuleShardRow {
	/// One module inventory shard descriptor.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
	pub struct Struct {
		/// Stable shard id.
		pub ID: &'static str,

		/// Owning owner label.
		pub Owner: &'static str,

		/// Static file rows of the shard.
		pub Files: &'static [super::ModuleFileRow::Struct],
	}

	impl Struct {
		/// File row count derived from the shard's static rows.
		pub fn Len(&self) -> usize { self.Files.len() }
	}
}

/// Every module inventory shard in deterministic order.
pub static SHARDS: &[ModuleShardRow::Struct] = &[
	ModuleShardRow::Struct {
		ID: "CommonCore",

		Owner: "Element/Common (core Notice/Surface/Ontology + TS Container/Ontology projections)",

		Files: CommonCore::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Common",

		Owner: "Element/Common (domain contracts and DTOs)",

		Files: Common::FILES,
	},
	ModuleShardRow::Struct {
		ID: "CarrierCore",

		Owner: "Substrate/Carrier (Container/Carrier/Ontology core)",

		Files: CarrierCore::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Substrate",

		Owner: "Substrate (Hosted/Reactor/Store/Tabular/Fact and other Substrates)",

		Files: Substrate::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Maintain",

		Owner: "Element/Maintain",

		Files: Maintain::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Rest",

		Owner: "Element/Rest",

		Files: Rest::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Mountain",

		Owner: "Element/Mountain",

		Files: Mountain::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Elements",

		Owner: "Elements (Air/Cocoon/Grove/Sky/Vine/Water/Wind/Worker/Cache/Echo/Exchange/Mist/SideCar) + TelemetryStack/ConsoleViewer",

		Files: Elements::FILES,
	},
	ModuleShardRow::Struct {
		ID: "TypeScript",

		Owner: "TypeScript/JavaScript declarations outside the core projections",

		Files: TypeScript::FILES,
	},
	ModuleShardRow::Struct {
		ID: "Generated",

		Owner: "Generated Rust projections (Maintain Codegen / build-generated)",

		Files: Generated::FILES,
	},
];

/// Lazily iterates every module inventory file row in shard order.
pub fn Iter() -> impl Iterator<Item = &'static ModuleFileRow::Struct> {
	SHARDS.iter().flat_map(|Shard| Shard.Files.iter())
}

/// Collects every module inventory file row in shard order.
pub fn Files() -> Vec<ModuleFileRow::Struct> { Iter().copied().collect() }

/// Number of module inventory file rows.
pub fn Len() -> usize { Iter().count() }
