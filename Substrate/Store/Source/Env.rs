//! # LibraryStore::Env: the keys the `.env.Land*` profiles declare, and who reads them
//!
//! ## Contract
//!
//! - `Env` rows `{ Key, Profiles, Value, Reader, Verdict }` MUST record one key
//!   per `.env.Land*` file, profiles, primary value, first reader and verdict
//!   (`Read`/`Orphan`).
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`);
//!   `Derive(Root)` MUST read profile files and walk source once for readers; a
//!   key without name or declaring profile MUST be refused.
//!
//! ## Limits
//!
//! - Authored `.env.Land*` stays the input; the store answers who reads each
//!   key.
//! - No hand-written env list.

Family! {

	Env,

	Schema: "Land.Knowledge.Env/dev",

	Table: Env,

	Title: "Env",

	Projection: "env",

	Key_Mode: Summary,

	Field {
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

		S!(Guard(
			["Read", "Orphan"].contains(&Each.Verdict.as_str()),

			format!(
				"env key `{}`: verdict `{}` is not Read or Orphan",

				Each.Key, Each.Verdict
			)
		));

		Ok(())
	},

	Message: "every env key names a key, its profiles, a reader and a verdict",
}

fn Walk(Dir:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {

	Out.extend(::Hosted::Walk::FilesAnySkipping::Fn(
		Dir,

		&["rs", "ts", "json", "sh", "toml"],

		&["Target", "node_modules", "Dependency", ".git", "test"],
	));
}

/// Read every `.env.Land*` file at `Root` into one row per key, then walk the
/// source once to find the first reader of each key.
pub fn Derive(Root:&std::path::Path) -> Result<Vec<Type>, String> {

	let Ok(Entries) = std::fs::read_dir(Root) else {
		return Ok(Vec::new());
	};

	let mut Files:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Name = S!(Entry.file_name() |> Lossy);

		if Name.starts_with(".env.Land") {
			Files.push((Name, Entry.path()));
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Row:bbtree::unsync::BBTreeMap<String, (Vec<String>, String)> =
		bbtree::unsync::BBTreeMap::new();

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

			let Entry = Row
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
	let mut Readers:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let mut Source:Vec<std::path::PathBuf> = Vec::new();

	for Dir in ["Element", "Substrate"] {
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

		let Relative = Spatial::Path::Relative_Or(Root, &At);

		for Key in Row.keys() {
			if Readers.contains_key(Key) {
				continue;
			}

			if Text.contains(Key.as_str()) {
				Readers.insert(Key.clone(), Relative.clone());
			}
		}
	}

	Ok(Row
		.into_iter()
		.map(|(Key, (Profiles, Value))| {
			let Reader = S!(Readers.get(&Key).cloned() |> Default);

			let Verdict = if Reader.is_empty() {
				String::from("Orphan")
			} else {
				String::from("Read")
			};

			Type { Key, Profiles, Reader, Value, Verdict }
		})
		.collect())
}

/// Every source file the env reader scan walks:
/// `Element/*/Configuration/Source` (legacy `Element/*/Source` while Elements
/// migrate), `Substrate/*/Source`, each `Configuration/Build.rs` or legacy
/// `Build.rs`, and `package.json`.
fn Sources(Root:&std::path::Path) -> Vec<std::path::PathBuf> {

	let mut Source:Vec<std::path::PathBuf> = Vec::new();

	for Dir in ["Element", "Substrate"] {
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

	::Hosted::Code::EnvKey::Fn(Key, &["Tier", "Product", "Network"])
}

/// Collect the literal keys one text reads in the Land-owned namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
fn Scan(Text:&str, Into:&mut bbtree::unsync::BBTreeSet<String>) {

	::Hosted::Code::EnvKeys::Fn(Text, &["Tier", "Product", "Network"], Into);
}

/// Every key the source reads literally in the Land-owned namespaces.
pub fn Read_Keys(Root:&std::path::Path) -> Vec<String> {

	let mut Out:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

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

	let Declared:bbtree::unsync::BBTreeSet<String> = S!(crate::Env::Read(Store)
		|> Default)
	.into_iter()
	.map(|Each| Each.Key)
	.collect();

	Read_Keys(Root)
		.into_iter()
		.filter(|Each| !Declared.contains(Each))
		.collect()
}
