//! # Carrier::Ontology::Migration::Inventory::Validate: inventory row, key and file-reference laws
//!
//! ## Contract
//!
//! - `Fn` validates every file/module/declaration/test row, 64-lowercase-hex
//!   digests, unique file paths, unique module (path, name), unique declaration
//!   TypeIDs and unique test (path, name, line) keys.
//! - Every out-of-line module Target, declaration Path and test Path must name a
//!   derived File row; a missing target/file is refused.
//!
//! ## Limits
//!
//! - Pure validation only; scanning and publication live in Maintain/Store.

/// Validates one derived inventory snapshot.
pub fn Fn(Snapshot: &super::Snapshot::Struct) -> Result<(), String> {
	fn Valid_Digest(Text: &str, Kind: &str, Key: &str) -> Result<(), String> {
		let Valid = Text.len() == 64
			&& Text.bytes().all(|Each| {
				matches!(Each, b'0'..=b'9' | b'a'..=b'f')
			});

		if !Valid {
			return Err(format!(
				"inventory {Kind} `{Key}` digest must be 64 lowercase hex characters",
			));
		}

		Ok(())
	}

	let mut File_Paths: Vec<&str> = Vec::new();

	for File in &Snapshot.Files {
		File.Validate()?;

		Valid_Digest(&File.Digest, "file", &File.Path)?;

		if File_Paths.contains(&File.Path.as_str()) {
			return Err(format!(
				"inventory file path `{}` is declared twice",
				File.Path
			));
		}

		File_Paths.push(File.Path.as_str());
	}

	let mut Modules: Vec<(&str, &str)> = Vec::new();

	for Module in &Snapshot.Modules {
		Module.Validate()?;

		let Key = (Module.Path.as_str(), Module.Name.as_str());

		if Modules.contains(&Key) {
			return Err(format!(
				"inventory module `{}` in `{}` is declared twice",
				Module.Name, Module.Path
			));
		}

		Modules.push(Key);

		if !Module.Inline {
			if let Some(Target) = &Module.Target {
				if !File_Paths.contains(&Target.as_str()) {
					return Err(format!(
						"inventory module `{}` in `{}` targets missing file `{Target}`",
						Module.Name, Module.Path
					));
				}
			}
		}
	}

	let mut Type_IDs: Vec<&str> = Vec::new();

	for Declaration in &Snapshot.Declarations {
		Declaration.Validate()?;

		Valid_Digest(&Declaration.Digest, "declaration", &Declaration.TypeID)?;

		if Type_IDs.contains(&Declaration.TypeID.as_str()) {
			return Err(format!(
				"inventory declaration `{}` is declared twice",
				Declaration.TypeID
			));
		}

		if !File_Paths.contains(&Declaration.Path.as_str()) {
			return Err(format!(
				"inventory declaration `{}` names missing file `{}`",
				Declaration.TypeID, Declaration.Path
			));
		}

		Type_IDs.push(Declaration.TypeID.as_str());
	}

	let mut Tests: Vec<(&str, &str, u64)> = Vec::new();

	for Test in &Snapshot.Tests {
		Test.Validate()?;

		Valid_Digest(&Test.Digest, "test", &Test.Name)?;

		let Key = (Test.Path.as_str(), Test.Name.as_str(), Test.Line);

		if Tests.contains(&Key) {
			return Err(format!(
				"inventory test `{}` in `{}` is declared twice",
				Test.Name, Test.Path
			));
		}

		if !File_Paths.contains(&Test.Path.as_str()) {
			return Err(format!(
				"inventory test `{}` names missing file `{}`",
				Test.Name, Test.Path
			));
		}

		Tests.push(Key);
	}

	let mut Crate_Names: Vec<&str> = Vec::new();

	for Crate_Row in &Snapshot.Crates {
		Crate_Row.Validate()?;

		if Crate_Names.contains(&Crate_Row.Name.as_str()) {
			return Err(format!(
				"inventory crate `{}` is declared twice",
				Crate_Row.Name
			));
		}

		Crate_Names.push(Crate_Row.Name.as_str());
	}

	if !Crate_Names.is_empty() {
		for File in &Snapshot.Files {
			if !Crate_Names.contains(&File.Crate.as_str()) {
				return Err(format!(
					"inventory file `{}` names missing crate `{}`",
					File.Path, File.Crate
				));
			}
		}
	}

	let mut Feature_Keys: Vec<(&str, &str)> = Vec::new();

	for Feature in &Snapshot.Features {
		Feature.Validate()?;

		if !Crate_Names.is_empty() && !Crate_Names.contains(&Feature.Crate.as_str()) {
			return Err(format!(
				"inventory feature `{}` names missing crate `{}`",
				Feature.Name, Feature.Crate
			));
		}

		let Key = (Feature.Crate.as_str(), Feature.Name.as_str());

		if Feature_Keys.contains(&Key) {
			return Err(format!(
				"inventory feature `{}` of crate `{}` is declared twice",
				Feature.Name, Feature.Crate
			));
		}

		Feature_Keys.push(Key);
	}

	let mut Target_Keys: Vec<(&str, &str, &str)> = Vec::new();

	for Target in &Snapshot.Targets {
		Target.Validate()?;

		if !Crate_Names.is_empty() && !Crate_Names.contains(&Target.Crate.as_str()) {
			return Err(format!(
				"inventory Cargo target `{}` names missing crate `{}`",
				Target.Name, Target.Crate
			));
		}

		let Key = (Target.Crate.as_str(), Target.Kind.As_Str(), Target.Name.as_str());

		if Target_Keys.contains(&Key) {
			return Err(format!(
				"inventory Cargo target `{}` (`{}`) of crate `{}` is declared twice",
				Target.Name,
				Target.Kind.As_Str(),
				Target.Crate
			));
		}

		Target_Keys.push(Key);
	}

	let mut Item_Type_IDs: Vec<&str> = Vec::new();

	for Item in &Snapshot.Items {
		Item.Validate()?;

		Valid_Digest(&Item.Digest, "item", &Item.TypeID)?;

		if Item_Type_IDs.contains(&Item.TypeID.as_str()) {
			return Err(format!(
				"inventory item `{}` is declared twice",
				Item.TypeID
			));
		}

		if !File_Paths.contains(&Item.Path.as_str()) {
			return Err(format!(
				"inventory item `{}` names missing file `{}`",
				Item.TypeID, Item.Path
			));
		}

		Item_Type_IDs.push(Item.TypeID.as_str());
	}

	let mut Import_Keys: Vec<(&str, &str, u64, &str)> = Vec::new();

	for Import in &Snapshot.Imports {
		Import.Validate()?;

		Valid_Digest(&Import.Digest, "import", &Import.Name)?;

		let Key = (
			Import.Path.as_str(),
			Import.Name.as_str(),
			Import.Line,
			Import.Source.as_str(),
		);

		if Import_Keys.contains(&Key) {
			return Err(format!(
				"inventory import `{}` in `{}` is declared twice",
				Import.Name, Import.Path
			));
		}

		if !File_Paths.contains(&Import.Path.as_str()) {
			return Err(format!(
				"inventory import `{}` names missing file `{}`",
				Import.Name, Import.Path
			));
		}

		Import_Keys.push(Key);
	}

	let mut Export_Keys: Vec<(&str, &str, u64, &str)> = Vec::new();

	for Export in &Snapshot.Exports {
		Export.Validate()?;

		Valid_Digest(&Export.Digest, "export", &Export.Name)?;

		let Key = (
			Export.Path.as_str(),
			Export.Name.as_str(),
			Export.Line,
			Export.Source.as_str(),
		);

		if Export_Keys.contains(&Key) {
			return Err(format!(
				"inventory export `{}` in `{}` is declared twice",
				Export.Name, Export.Path
			));
		}

		if !File_Paths.contains(&Export.Path.as_str()) {
			return Err(format!(
				"inventory export `{}` names missing file `{}`",
				Export.Name, Export.Path
			));
		}

		Export_Keys.push(Key);
	}

	let mut Fact_Keys: Vec<(super::FactFamily::Enum, &str, &str)> = Vec::new();

	for Fact in &Snapshot.Facts {
		Fact.Validate()?;

		Valid_Digest(&Fact.Digest, "fact", &Fact.Owner)?;

		let Key = (Fact.Family, Fact.Owner.as_str(), Fact.Attribute.as_str());

		if Fact_Keys.contains(&Key) {
			return Err(format!(
				"inventory fact `{}` of family `{}` is declared twice",
				Fact.Owner,
				Fact.Family.As_Str()
			));
		}

		if !File_Paths.contains(&Fact.Path.as_str()) {
			return Err(format!(
				"inventory fact `{}` names missing file `{}`",
				Fact.Owner, Fact.Path
			));
		}

		Fact_Keys.push(Key);
	}

	Ok(())
}

