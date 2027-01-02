//! # Carrier::Ontology::Migration::Inventory::Query: typed lookups over one derived snapshot
//!
//! ## Contract
//!
//! - Typed lookups over `Snapshot::Struct` so validators, gates and anchors
//!   read parsed facts instead of source text or regexes: file owners and crate
//!   files, Cargo crates/features/targets/test-targets, module declarations and
//!   out-of-line targets, declarations and items by kind/crate/path, imports
//!   and exporters/importers, exports, tests and test anchors.
//! - `Anchors` derives every `<Path>#<Symbol>` anchor from declarations, items
//!   and tests; `Resolve_Anchor` succeeds only for exactly one match and fails
//!   closed with a typed message for a missing or ambiguous anchor.
//! - Rows stay in the deterministic order written by Maintain (files/modules/
//!   declarations/tests/items/imports/exports/crates/features/targets are
//!   sorted before validation), so every lookup returns deterministic order.
//!
//! ## Limits
//!
//! - Read-only lookups only; derivation, publication and validation live in
//!   Maintain and the Inventory siblings.

impl super::Snapshot::Struct {
	/// The owning crate of one derived file row.
	pub fn Owner(&self, Path: &str) -> Option<&str> {
		self.File(Path).map(|Each| Each.Crate.as_str())
	}

	/// Every derived file row of one crate, in path order.
	pub fn Files_Of_Crate(&self, Crate: &str) -> Vec<&super::FileRow::Struct> {
		self.Files
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Every derived file row equal to or under one path prefix.
	pub fn Files_Under(&self, Prefix: &str) -> Vec<&super::FileRow::Struct> {
		let Base = match Prefix.ends_with('/') {
			true => Prefix.to_string(),

			false => format!("{Prefix}/"),
		};

		self.Files
			.iter()
			.filter(|Each| Each.Path.as_str() == Prefix || Each.Path.starts_with(&Base))
			.collect()
	}

	/// One crate owner row by package name.
	pub fn Crate(&self, Name: &str) -> Option<&super::CrateRow::Struct> {
		self.Crates.iter().find(|Each| Each.Name.as_str() == Name)
	}

	/// Every feature row of one crate, in name order.
	pub fn Features_Of(&self, Crate: &str) -> Vec<&super::CargoFeatureRow::Struct> {
		self.Features
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// One feature row by crate and feature name.
	pub fn Feature(
		&self,
		Crate: &str,
		Name: &str,
	) -> Option<&super::CargoFeatureRow::Struct> {
		self.Features
			.iter()
			.find(|Each| Each.Crate.as_str() == Crate && Each.Name.as_str() == Name)
	}

	/// Names of the features one crate enables by default.
	pub fn Default_Features(&self, Crate: &str) -> Vec<&str> {
		self.Features_Of(Crate)
			.into_iter()
			.filter(|Each| Each.Default)
			.map(|Each| Each.Name.as_str())
			.collect()
	}

	/// Every Cargo target row of one crate.
	pub fn Targets_Of(&self, Crate: &str) -> Vec<&super::CargoTargetRow::Struct> {
		self.Targets
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Cargo test targets of one crate.
	pub fn Test_Targets_Of(&self, Crate: &str) -> Vec<&super::CargoTargetRow::Struct> {
		self.Targets
			.iter()
			.filter(|Each| {
				Each.Crate.as_str() == Crate
					&& Each.Kind == super::CargoTargetKind::Enum::Test
			})
			.collect()
	}

	/// One Cargo target of one crate by kind and name.
	pub fn Target(
		&self,
		Crate: &str,
		Kind: super::CargoTargetKind::Enum,
		Name: &str,
	) -> Option<&super::CargoTargetRow::Struct> {
		self.Targets.iter().find(|Each| {
			Each.Crate.as_str() == Crate
				&& Each.Kind == Kind
				&& Each.Name.as_str() == Name
		})
	}

	/// Module declaration rows owned by one source file.
	pub fn Modules_At(&self, Path: &str) -> Vec<&super::ModuleRow::Struct> {
		self.Modules
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Module declaration rows carrying one full module path.
	pub fn Modules_Of(&self, ModulePath: &str) -> Vec<&super::ModuleRow::Struct> {
		self.Modules
			.iter()
			.filter(|Each| Each.ModulePath.as_str() == ModulePath)
			.collect()
	}

	/// Out-of-line target file of module `Name` declared in `Path`.
	pub fn Module_Target(&self, Path: &str, Name: &str) -> Option<&str> {
		self.Modules
			.iter()
			.find(|Each| Each.Path.as_str() == Path && Each.Name.as_str() == Name)
			.and_then(|Each| Each.Target.as_deref())
	}

	/// Declarations of one closed declaration kind.
	pub fn Declarations_Of_Kind(
		&self,
		Kind: DeclarationKind::Enum,
	) -> Vec<&super::DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Declaration == Kind)
			.collect()
	}

	/// Declarations owned by one crate.
	pub fn Declarations_Of_Crate(
		&self,
		Crate: &str,
	) -> Vec<&super::DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Index of one derived declaration by current TypeID.
	pub fn Declaration_Index(&self, TypeID: &str) -> Option<usize> {
		self.Declarations
			.iter()
			.position(|Each| Each.TypeID.as_str() == TypeID)
	}

	/// Indices of declarations in `Path` whose name is one of `Names`.
	pub fn Declaration_Indices_At(&self, Path: &str, Names: &[&str]) -> Vec<usize> {
		self.Declarations
			.iter()
			.enumerate()
			.filter(|Pair| {
				let Each = Pair.1;

				Each.Path.as_str() == Path
					&& Names.iter().any(|Name| Each.Name.as_str() == *Name)
			})
			.map(|Pair| Pair.0)
			.collect()
	}

	/// Derived item rows owned by one source file.
	pub fn Items_At(&self, Path: &str) -> Vec<&super::ItemRow::Struct> {
		self.Items
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// One derived item row by TypeID.
	pub fn Item(&self, TypeID: &str) -> Option<&super::ItemRow::Struct> {
		self.Items.iter().find(|Each| Each.TypeID.as_str() == TypeID)
	}

	/// Derived item rows of one closed item kind.
	pub fn Items_Of_Kind(&self, Kind: super::ItemKind::Enum) -> Vec<&super::ItemRow::Struct> {
		self.Items
			.iter()
			.filter(|Each| Each.Item == Kind)
			.collect()
	}

	/// Derived import rows owned by one source file.
	pub fn Imports_At(&self, Path: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Import rows whose source path or module specifier equals `Source`.
	pub fn Importers_Of(&self, Source: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Source.as_str() == Source)
			.collect()
	}

	/// Import rows whose local binding name equals `Name`.
	pub fn Imports_Named(&self, Name: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Name.as_str() == Name)
			.collect()
	}

	/// Derived export rows owned by one source file.
	pub fn Exports_At(&self, Path: &str) -> Vec<&super::ExportRow::Struct> {
		self.Exports
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Export rows carrying one exported name.
	pub fn Exports_Named(&self, Name: &str) -> Vec<&super::ExportRow::Struct> {
		self.Exports
			.iter()
			.filter(|Each| Each.Name.as_str() == Name)
			.collect()
	}

	/// Derived test rows owned by one source file.
	pub fn Tests_At(&self, Path: &str) -> Vec<&super::TestRow::Struct> {
		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Test rows in `Path` carrying one test name.
	pub fn Find_Tests(&self, Path: &str, Name: &str) -> Vec<&super::TestRow::Struct> {
		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Path && Each.Name.as_str() == Name)
			.collect()
	}

	/// Test rows equal to or under one path prefix.
	pub fn Tests_Under(&self, Prefix: &str) -> Vec<&super::TestRow::Struct> {
		let Base = match Prefix.ends_with('/') {
			true => Prefix.to_string(),

			false => format!("{Prefix}/"),
		};

		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Prefix || Each.Path.starts_with(&Base))
			.collect()
	}

	/// Every derived anchor in declaration, item then test family order.
	pub fn Anchors(&self) -> Vec<super::Anchor::Struct> {
		let mut Out: Vec<super::Anchor::Struct> = Vec::new();

		for Each in &self.Declarations {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Declaration,
				TypeID: Each.TypeID.clone(),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		for Each in &self.Items {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Item,
				TypeID: Each.TypeID.clone(),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		for Each in &self.Tests {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Test,
				TypeID: format!("{}#{}", Each.ModulePath, Each.Name),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		Out
	}

	/// Derived anchors owned by one source file.
	pub fn Anchors_At(&self, Path: &str) -> Vec<super::Anchor::Struct> {
		self.Anchors()
			.into_iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Resolve one `<Path>#<Symbol>` anchor to exactly one derived row.
	pub fn Resolve_Anchor(&self, Text: &str) -> Result<super::Anchor::Struct, String> {
		let Some((Path, Symbol)) = Text.split_once('#') else {
			return Err(format!(
				"anchor `{Text}` must be a `<Path>#<Symbol>` string"
			));
		};

		let Matches: Vec<super::Anchor::Struct> = self
			.Anchors()
			.into_iter()
			.filter(|Each| Each.Path.as_str() == Path && Each.Symbol.as_str() == Symbol)
			.collect();

		match Matches.len() {
			1 => Ok(Matches.into_iter().next().expect("one anchor")),

			0 => Err(format!(
				"anchor `{Text}` does not resolve to a derived declaration, item or test"
			)),

			Count => Err(format!(
				"anchor `{Text}` is ambiguous: {Count} derived rows declare it"
			)),
		}
	}
}

use crate::Ontology::Migration::Entry::DeclarationKind;
