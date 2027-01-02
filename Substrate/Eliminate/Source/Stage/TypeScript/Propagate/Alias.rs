//! # Eliminate::Stage::TypeScript::Propagate::Alias: module alias rules and specifier resolution
//!
//! ## Contract
//!
//! - `Rule`: one module specifier pattern and its target path; a `*` in the
//!   pattern and target substitutes the captured subpath.
//! - `Package(Text:&str, Directory:&str) -> Vec<Rule>`: parse one package
//!   manifest and emit its export-map rules (a `types` or `default` target),
//!   a `<name>/*` direct subpath fallback and a bare package entry rule.
//! - `Tsconfig(Text:&str, Directory:&str) -> Vec<Rule>`: parse one tsconfig
//!   `compilerOptions.paths` map (with `baseUrl`) into alias rules.
//! - `Normalize`/`Join`: slash-normalize paths and resolve dot segments while
//!   preserving leading `/` and a Windows drive prefix.
//! - `Resolve(Modules, Rules, Importer, Specifier) -> Option<String>`: resolve a
//!   relative specifier against the importer directory first, then the longest
//!   matching alias rule, trying exact and extension-remapped candidates
//!   (`.js` to `.ts`/`.tsx`/`.js`/`.jsx`, `.mjs`/`.cjs`, `.jsx`, and
//!   `index` modules) against the supplied module keys.
//!
//! ## Limits
//!
//! - Parses strict JSON manifests; a manifest with comments contributes no
//!   aliases. File existence and package installation are not consulted: only
//!   supplied module keys match.
//! - Does not follow `node_modules`, `package.json` `imports` or subpath
//!   patterns with conditions other than `types`.

/// One specifier pattern to target path rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
	/// Specifier pattern; a `*` captures the subpath.
	pub Pattern: String,

	/// Target module path; a `*` is replaced by the captured subpath.
	pub Target: String,
}

/// Parse one package manifest into alias rules.
pub fn Package(Text: &str, Directory: &str) -> Vec<Rule> {
	let Ok(Value) = serde_json::from_str::<serde_json::Value>(Text) else {
		return Vec::new();
	};

	let Some(Name) = Value.get("name").and_then(|Each| Each.as_str()) else {
		return Vec::new();
	};

	let mut Rules: Vec<Rule> = Vec::new();

	if let Some(Exports) = Value.get("exports") {
		match Exports {
			serde_json::Value::Object(Map) => {
				for (Key, Entry) in Map {
					let Some(Target) = ExportTarget(Entry) else {
						continue;
					};

					let Pattern = ExportPattern(Name, Key);

					Rules.push(Rule {
						Pattern,

						Target: Join(Directory, &Target),
					});
				}
			},

			serde_json::Value::String(Target) => {
				Rules.push(Rule {
					Pattern: Name.to_string(),

					Target: Join(Directory, Target),
				});
			},

			_ => {},
		}
	}

	let Fallback = format!("{Name}/*");

	if !Rules.iter().any(|Each| Each.Pattern == Fallback) {
		Rules.push(Rule {
			Pattern: Fallback,

			Target: format!("{}/{}", Normalize(Directory), "*"),
		});
	}

	if !Rules.iter().any(|Each| Each.Pattern == Name) {
		let Target = match Value.get("main").and_then(|Each| Each.as_str()) {
			Some(Main) => Join(Directory, Main),

			None => Join(Directory, "index"),
		};

		Rules.push(Rule { Pattern: Name.to_string(), Target });
	}

	Rules
}

/// Parse one tsconfig into alias rules from its `compilerOptions.paths` map.
pub fn Tsconfig(Text: &str, Directory: &str) -> Vec<Rule> {
	let Ok(Value) = serde_json::from_str::<serde_json::Value>(Text) else {
		return Vec::new();
	};

	let Base = match Value
		.pointer("/compilerOptions/baseUrl")
		.and_then(|Each| Each.as_str())
	{
		Some(Base) => Join(Directory, Base),

		None => Normalize(Directory),
	};

	let Some(Paths) = Value
		.pointer("/compilerOptions/paths")
		.and_then(|Each| Each.as_object())
	else {
		return Vec::new();
	};

	let mut Rules: Vec<Rule> = Vec::new();

	for (Pattern, Targets) in Paths {
		let Some(Target) = Targets
			.as_array()
			.and_then(|Items| Items.first())
			.and_then(|Each| Each.as_str())
		else {
			continue;
		};

		Rules.push(Rule {
			Pattern: Pattern.clone(),

			Target: Join(&Base, Target),
		});
	}

	Rules
}

/// Normalize one path to forward slashes with dot segments resolved.
pub fn Normalize(Path: &str) -> String {
	let Raw = Path.replace('\\', "/");

	let (Prefix, Rest) = match Raw.strip_prefix('/') {
		Some(After) => ("/".to_string(), After.to_string()),

		None => {
			match Raw.len() > 1
				&& Raw.as_bytes()[1] == b':'
				&& Raw.as_bytes()[0].is_ascii_alphabetic()
			{
				true => {
					let Start = match Raw.as_bytes().get(2) {
						Some(&b'/') => 3,

						_ => 2,
					};

					(Raw[..2].to_string(), Raw[Start..].to_string())
				},

				false => (String::new(), Raw.clone()),
			}
		},
	};

	let mut Parts: Vec<&str> = Vec::new();

	for Part in Rest.split('/') {
		match Part {
			"" | "." => {},

			".." => {
				match Parts.last().is_some() {
					true => {
						Parts.pop();
					},

					false => {
						match Prefix.is_empty() {
							true => Parts.push(".."),

							false => {},
						}
					},
				}
			},

			Other => Parts.push(Other),
		}
	}

	let Body = Parts.join("/");

	match Prefix.as_str() {
		"" => Body,

		"/" => format!("/{Body}"),

		_ => format!("{Prefix}/{Body}"),
	}
}

/// Join one relative path under a normalized base path.
pub fn Join(Base: &str, Relative: &str) -> String {
	match Relative.starts_with('/')
		|| (Relative.len() > 1
			&& Relative.as_bytes()[1] == b':'
			&& Relative.as_bytes()[0].is_ascii_alphabetic())
	{
		true => Normalize(Relative),

		false => match Base.is_empty() {
			true => Normalize(Relative),

			false => Normalize(&format!("{Base}/{Relative}")),
		},
	}
}

/// Resolve one module specifier to a module key present in `Modules`.
pub(super) fn Resolve(
	Modules: &bbtree::unsync::BBTreeMap<String, String>,

	Rules: &[Rule],

	Importer: &str,

	Specifier: &str,
) -> Option<String> {
	match Specifier.starts_with('.') || Specifier.starts_with('/') {
		true => {
			let Directory = match Importer.rfind('/') {
				Some(Index) => &Importer[..Index],

				None => "",
			};

			let Base = match Specifier.starts_with('/') {
				true => Normalize(Specifier),

				false => Normalize(&format!("{Directory}/{Specifier}")),
			};

			return Try(Modules, &Base);
		},

		false => {},
	}

	let mut Ordered: Vec<&Rule> = Rules.iter().collect();

	Ordered.sort_by_key(|Each| {
		std::cmp::Reverse(
			Each.Pattern.split('*').next().unwrap_or("").len(),
		)
	});

	for Each in Ordered {
		let Some(Candidate) = Apply(Each, Specifier) else {
			continue;
		};

		if let Some(Found) = Try(Modules, &Candidate) {
			return Some(Found);
		}
	}

	None
}

/// Apply one alias rule to a specifier.
fn Apply(Rule: &Rule, Specifier: &str) -> Option<String> {
	match Rule.Pattern.split_once('*') {
		Some((Prefix, Suffix)) => {
			match Specifier.starts_with(Prefix)
				&& Specifier.ends_with(Suffix)
				&& Specifier.len() >= Prefix.len() + Suffix.len()
			{
				true => {
					let Middle =
						&Specifier[Prefix.len()..Specifier.len() - Suffix.len()];

					Some(Normalize(&Rule.Target.replace('*', Middle)))
				},

				false => None,
			}
		},

		None => match Rule.Pattern == Specifier {
			true => Some(Normalize(&Rule.Target)),

			false => None,
		},
	}
}

/// Try one candidate path and its extension/index variants against the module keys.
fn Try(
	Modules: &bbtree::unsync::BBTreeMap<String, String>,
	Base: &str,
) -> Option<String> {
	if Modules.get(Base).is_some() {
		return Some(Base.to_string());
	}

	let (Stem, Extension) = match Base.rsplit('/').next().and_then(|File| {
		File.rsplit_once('.')
	}) {
		Some((_, Extension)) => {
			(Base[..Base.len() - Extension.len() - 1].to_string(), Extension.to_string())
		},

		None => (Base.to_string(), String::new()),
	};

	let Candidates: Vec<String> = match Extension.as_str() {
		"js" => vec![
			format!("{Stem}.ts"),
			format!("{Stem}.tsx"),
			format!("{Stem}.js"),
			format!("{Stem}.jsx"),
		],

		"mjs" => vec![format!("{Stem}.mts"), format!("{Stem}.mjs")],

		"cjs" => vec![format!("{Stem}.cts"), format!("{Stem}.cjs")],

		"jsx" => vec![format!("{Stem}.tsx"), format!("{Stem}.jsx")],

		"ts" | "tsx" | "mts" | "cts" => vec![Base.to_string()],

		_ => vec![
			format!("{Base}.ts"),
			format!("{Base}.tsx"),
			format!("{Base}.mts"),
			format!("{Base}.cts"),
			format!("{Base}.js"),
			format!("{Base}.jsx"),
			format!("{Base}.mjs"),
			format!("{Base}.cjs"),
			format!("{Base}/index.ts"),
			format!("{Base}/index.tsx"),
			format!("{Base}/index.mts"),
			format!("{Base}/index.cts"),
			format!("{Base}/index.js"),
			format!("{Base}/index.jsx"),
		],
	};

	for Candidate in Candidates {
		if Modules.get(Candidate.as_str()).is_some() {
			return Some(Candidate);
		}
	}

	None
}

/// The specifier pattern one export-map entry names.
fn ExportPattern(Name: &str, Key: &str) -> String {
	match Key {
		"." => Name.to_string(),

		_ => match Key.strip_prefix("./") {
			Some(Rest) => format!("{Name}/{Rest}"),

			None => format!("{Name}/{Key}"),
		},
	}
}

/// The preferred target string of one export-map entry.
fn ExportTarget(Value: &serde_json::Value) -> Option<String> {
	match Value {
		serde_json::Value::String(Text) => Some(Text.clone()),

		serde_json::Value::Array(Items) => Items.iter().find_map(ExportTarget),

		serde_json::Value::Object(Map) => {
			for Key in ["types", "default", "import", "require", "node"] {
				if let Some(Found) =
					Map.get(Key).and_then(ExportTarget)
				{
					return Some(Found);
				}
			}

			Map.values().find_map(ExportTarget)
		},

		_ => None,
	}
}