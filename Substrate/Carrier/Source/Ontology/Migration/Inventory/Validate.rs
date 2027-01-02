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

	Ok(())
}

