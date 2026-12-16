//! # Store::Env: the keys the `.env.Land*` profiles declare, and who reads them
//!
//! ## What this is
//!
//! `Env` rows: `{ Key, Profiles, Value, Reader, Verdict }` - one row per key
//! declared in any `.env.Land*` file at the Land root, listing the profiles
//! (file names) that declare it, the value from the primary `.env.Land` (or
//! the first profile that sets one), the first source file that reads the key
//! (`Reader`, repo-relative), and the verdict: `Read` when a reader exists,
//! `Orphan` when none does.
//!
//! Declared through `Family!` (`Keys: Summary`); `Derive(Root)` reads the
//! profile files and walks the Element/Shared source once for readers.
//!
//! ## What it refuses
//!
//! - A key without a name or without a profile that declares it.

Family! {

	Env,

	Schema: "Land.Knowledge.Env/dev",

	Table: Env,

	Title: "Env",

	Projection: "env",

	Keys: Summary,

	Fields {
		Key: String,

		Profiles: Vec<String>,

		Value: String,

		Reader: String,

		Verdict: String,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() || Each.Profiles.is_empty() {
			return Err(String::from(
				"an env key needs a name and at least one profile",
			));
		}

		if !["Read", "Orphan"].contains(&Each.Verdict.as_str()) {
			return Err(format!(
				"env key `{}`: verdict `{}` is not Read or Orphan",

				Each.Key, Each.Verdict
			));
		}

		Ok(())
	},

	Message: "every env key names a key, its profiles, a reader and a verdict",
}

fn Walk(Dir:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let At = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		if At.is_dir() {
			if ["Target", "node_modules", "Dependency", ".git", "test"]
				.contains(&Name.as_str())

			{
				continue;
			}

			Walk(&At, Out);
		} else if At.extension().is_some_and(|Each| {
			Each == "rs"
				|| Each == "ts"
				|| Each == "json"
				|| Each == "sh"
				|| Each == "toml"
		}) {
			Out.push(At);
		}
	}
}

/// Read every `.env.Land*` file at `Root` into one row per key, then walk the
/// source once to find the first reader of each key.
pub fn Derive(Root:&std::path::Path) -> Result<Vec<Type>, String> {

	let Ok(Entries) = std::fs::read_dir(Root) else {
		return Ok(Vec::new());
	};

	let mut Files:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.starts_with(".env.Land") {
			Files.push((Name, Entry.path()));
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Rows:std::collections::BTreeMap<String, (Vec<String>, String)> =
		std::collections::BTreeMap::new();

	for (Name, At) in Files {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() || Line.starts_with('#') {
				continue;
			}

			let Line = Line.strip_prefix("export ").unwrap_or(Line);

			let Some((Key, Value)) = Line.split_once('=') else {
				continue;
			};

			let Key = Key.trim();

			if Key.is_empty()

				|| !Key
					.chars()
					.all(|Each| Each.is_alphanumeric() || Each == '_')

			{
				continue;
			}

			let Value = Value.trim().trim_matches('"').to_string();

			let Entry = Rows
				.entry(Key.to_string())
				.or_insert_with(|| (Vec::new(), String::new()));

			if !Entry.0.contains(&Name) {
				Entry.0.push(Name.clone());
			}

			if Entry.1.is_empty() && !Value.is_empty() {
				Entry.1 = Value;
			}
		}
	}

	// One walk over the source for readers.
	let mut Readers:std::collections::BTreeMap<String, String> =
		std::collections::BTreeMap::new();

	let mut Source:Vec<std::path::PathBuf> = Vec::new();

	for Dir in ["Element", "Shared"] {
		let Base = Root.join(Dir);

		let Ok(Entries) = std::fs::read_dir(&Base) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let At = Entry.path();

			if At.is_dir() {
				let Current = At.join("Configuration/Source");

				let SourceRoot =
					if Current.is_dir() { Current } else { At.join("Source") };

				Walk(&SourceRoot, &mut Source);

				let Build = {
					let Current = At.join("Configuration/Build.rs");

					if Current.is_file() {
						Current
					} else {
						At.join("Build.rs")
					}
				};

				if Build.is_file() {
					Source.push(Build);
				}

				let Package = At.join("package.json");

				if Package.is_file() {
					Source.push(Package);
				}
			}
		}
	}

	Source.sort();

	for At in Source {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Relative =
			At.strip_prefix(Root).unwrap_or(&At).display().to_string();

		for Key in Rows.keys() {
			if Readers.contains_key(Key) {
				continue;
			}

			if Text.contains(Key.as_str()) {
				Readers.insert(Key.clone(), Relative.clone());
			}
		}
	}

	Ok(Rows
		.into_iter()
		.map(|(Key, (Profiles, Value))| {
			let Reader = Readers.get(&Key).cloned().unwrap_or_default();

			let Verdict = if Reader.is_empty() {
				String::from("Orphan")
			} else {
				String::from("Read")
			};

			Type { Key, Profiles, Value, Reader, Verdict }
		})
		.collect())
}

/// Every source file the env reader scan walks:
/// `Element/*/Configuration/Source` (legacy `Element/*/Source` while Elements
/// migrate), `Shared/*/Source`, each `Configuration/Build.rs` or legacy
/// `Build.rs`, and `package.json`.
fn Sources(Root:&std::path::Path) -> Vec<std::path::PathBuf> {

	let mut Source:Vec<std::path::PathBuf> = Vec::new();

	for Dir in ["Element", "Shared"] {
		let Base = Root.join(Dir);

		let Ok(Entries) = std::fs::read_dir(&Base) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let At = Entry.path();

			if At.is_dir() {
				let Current = At.join("Configuration/Source");

				let SourceRoot =
					if Current.is_dir() { Current } else { At.join("Source") };

				Walk(&SourceRoot, &mut Source);

				let Build = {
					let Current = At.join("Configuration/Build.rs");

					if Current.is_file() {
						Current
					} else {
						At.join("Build.rs")
					}
				};

				if Build.is_file() {
					Source.push(Build);
				}

				let Package = At.join("package.json");

				if Package.is_file() {
					Source.push(Package);
				}
			}
		}
	}

	Source.sort();

	Source
}

/// Whether a key is in a Land-owned env namespace (`Tier*`, `Product*`,
/// `Network*`): a prefix followed by an uppercase letter or digit, so the
/// bare runtime spellings (`Product`, `Tier`) are not namespace keys.
fn Land_Key(Key:&str) -> bool {

	for Prefix in ["Tier", "Product", "Network"] {
		if let Some(Tail) = Key.strip_prefix(Prefix) {
			let mut Chars = Tail.chars();

			return match Chars.next() {
				Some(First) => {
					(First.is_ascii_uppercase() || First.is_ascii_digit())

						&& Chars.all(|Each| {
							Each.is_ascii_alphanumeric() || Each == '_'
						})
				},

				None => false,
			};
		}
	}

	false
}

/// Collect the literal keys one text reads in the Land-owned namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
fn Scan(Text:&str, Into:&mut std::collections::BTreeSet<String>) {

	for Marker in ["option_env!(\"", "env!(\"", "env::var(\"", "process.env[\""]
	{
		let mut Rest = Text;

		while let Some(At) = Rest.find(Marker) {
			Rest = &Rest[At + Marker.len()..];

			if let Some(End) = Rest.find('"') {
				let Key = &Rest[..End];

				if Land_Key(Key) {
					Into.insert(Key.to_string());
				}
			}
		}
	}

	let Marker = "process.env.";

	let mut Rest = Text;

	while let Some(At) = Rest.find(Marker) {
		Rest = &Rest[At + Marker.len()..];

		let Key:String = Rest
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		if Land_Key(&Key) {
			Into.insert(Key);
		}
	}
}

/// Every key the source reads literally in the Land-owned namespaces.
pub fn Read_Keys(Root:&std::path::Path) -> Vec<String> {

	let mut Out:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for At in Sources(Root) {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		Scan(&Text, &mut Out);
	}

	Out.into_iter().collect()
}

/// Keys the source reads in a Land-owned namespace that the store's `Env`
/// table does not declare.
pub fn Undeclared(
	Store:&std::path::Path,

	Root:&std::path::Path,
) -> Vec<String> {

	let Declared:std::collections::BTreeSet<String> = crate::Env::Read(Store)
		.unwrap_or_default()
		.into_iter()
		.map(|Each| Each.Key)
		.collect();

	Read_Keys(Root)
		.into_iter()
		.filter(|Each| !Declared.contains(Each))
		.collect()
}
