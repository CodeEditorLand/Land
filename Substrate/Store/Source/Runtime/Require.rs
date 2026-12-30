//! # LibraryStore::Runtime::Require: the tools and pinned packages the update pass needs
//!
//! ## Contract
//!
//! - `Require` rows `{ Kind, Name, Version, Why, Probe, Installers }` MUST
//!   record one entry of `Require/Binaries.json` and `Require/Packages.json`.
//! - Rows MUST be declared through `Family!` (`Projection: "requires"`,
//!   `Key_Mode: Summary`); an entry without kind, name or probe MUST be refused
//!   at write.
//! - A missing inventory file MUST derive empty, never a guessed list; a
//!   non-JSON file or missing entry array MUST be reported by name.
//!
//! ## Limits
//!
//! - Authored JSON stays the input; the store answers what the files say.
//! - No second hand-written requirement list.

Family! {

	Require,

	Schema: "Land.Knowledge.Require/dev",

	Table: Tabular::Storage::Table::Model::Policy::Require::Const,

	Title: "Require",

	Projection: "requires",

	Key_Mode: Summary,

	Field {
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

		let Text = match std::fs::read_to_string(&At) {
			Ok(Text) => Text,

			// A missing inventory file derives empty; any other read failure
			// is reported by name rather than treated as an absent file.
			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				continue;
			},

			Err(Cause) => {
				return Err(format!("{}: {Cause}", At.display()));
			},
		};

		let Value:serde_json::Value =
			S!(Context(serde_json::from_str(&Text), At.display()))?;

		let Items = S!(Let_Some(S!(Value.get(List) |> Listed), Items, {
			return Err(format!("{}: no `{List}` array", At.display()));
		}));

		for Item in Items {
			let Text =
				|Key:&str| -> String { S!(Texted(Item, Key, "")).to_string() };

			let Probe:Vec<String> = S!(Item
				|> Key("probe")
				|> Listed
				|> Map(|Each| {
					S!(
						Each
							|> Iterate
							|> Filtered_Map(|One| One.as_str().map(String::from))
							|> Collect
					)
				})
				|> Default);

			let mut Installers:Vec<String> = S!(Item
				|> Key("installers")
				|> Objected
				|> Map(|Each| {
					S!(Each |> Mapped(|(Platform, Command)| {
						format!(
							"{}={}",

							Platform,

							S!(Command.as_str() |> Default)
						)
					}))
				})
				|> Default);

			Installers.sort();

			Out.push(Type {
				Installers,

				Kind:String::from(Kind),

				Name:Text("name"),

				Probe,

				Version:Text("version"),

				Why:Text("why"),
			});
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Kind.clone(), Each.Name.clone())
	});

	Ok(Out)
}
