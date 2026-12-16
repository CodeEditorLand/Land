//! # Store::Require: the tools and pinned packages the update pass needs
//!
//! ## What this is
//!
//! `Require` rows: `{ Kind, Name, Version, Why, Probe, Installers }` - one row
//! per entry of `Require/Binaries.json` and `Require/Packages.json`, the
//! authored inventories of what a maintainer's machine must carry.
//!
//! Declared through `Family!` (`Projection: "requires"`, `Keys: Summary`).
//!
//! ## Why it exists
//!
//! The inventory stays authored JSON (the file is the input, like
//! `.env.Land*`), and a fact row records what the files say, so the store -
//! not a second hand-written list - answers which tools and pinned packages
//! Land requires.
//!
//! ## What it refuses
//!
//! - An entry without a kind, a name or a probe: refused at write.
//! - A missing inventory file: an empty derivation, never a guessed list.
//! - A file that is not JSON or has no entry array: reported by name.

crate::Family! {

	Require,

	Schema: "Land.Knowledge.Require/dev",

	Table: Require,

	Title: "Require",

	Projection: "requires",

	Keys: Summary,

	Fields {
		Kind: String,

		Name: String,

		Version: String,

		Why: String,

		Probe: Vec<String>,

		Installers: Vec<String>,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Kind, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Kind.is_empty() || Each.Name.is_empty() || Each.Probe.is_empty() {
			return Err(String::from(
				"a requirement needs a kind, a name and a probe",
			));
		}

		Ok(())
	},

	Message: "every requirement names its kind, name, probe and installers",
}

/// Derive the requirement rows from `Require/Binaries.json` and
/// `Require/Packages.json` below `Root`.
pub fn Derive(Root:&std::path::Path) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Vec::new();

	for (File, List, Kind) in [
		("Require/Binaries.json", "binaries", "Binary"),
		("Require/Packages.json", "packages", "Package"),
	] {
		let At = Root.join(File);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Value:serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Each| format!("{}: {Each}", At.display()))?;

		let Some(Items) = Value.get(List).and_then(|Each| Each.as_array())
		else {
			return Err(format!("{}: no `{List}` array", At.display()));
		};

		for Item in Items {
			let Text = |Key:&str| -> String {
				Item.get(Key)
					.and_then(|Each| Each.as_str())
					.unwrap_or_default()
					.to_string()
			};

			let Probe:Vec<String> = Item
				.get("probe")
				.and_then(|Each| Each.as_array())
				.map(|Each| {
					Each.iter()
						.filter_map(|One| One.as_str().map(String::from))
						.collect()
				})
				.unwrap_or_default();

			let mut Installers:Vec<String> = Item
				.get("installers")
				.and_then(|Each| Each.as_object())
				.map(|Each| {
					Each.iter()
						.map(|(Platform, Command)| {
							format!(
								"{}={}",
								Platform,
								Command.as_str().unwrap_or_default()
							)
						})
						.collect()
				})
				.unwrap_or_default();

			Installers.sort();

			Out.push(Type {
				Kind:String::from(Kind),

				Name:Text("name"),

				Version:Text("version"),

				Why:Text("why"),

				Probe,

				Installers,
			});
		}
	}

	Out.sort_by(|A, B| A.Kind.cmp(&B.Kind).then_with(|| A.Name.cmp(&B.Name)));

	Ok(Out)
}
