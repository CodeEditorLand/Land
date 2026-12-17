//! # Backplane::Environment: one reader for `.env.Land*`
//!
//! ## What this is
//!
//! The build-script half that discovers the Land root, merges the `.env.Land*`
//! files in the documented order, parses their key/value lines, pre-warms the
//! discovered keys into `cargo:rustc-env` and renders the generated
//! `Environment.rs` module. Every build script reads the same files through
//! this one module instead of carrying its own copy of the discovery order.
//!
//! ## Why it exists
//!
//! The env-file order (root, production root, six domain overlays, production
//! siblings, arbitrary overlays, caller environment) and the shell unquoting
//! rules are the same for every Element. One reader keeps them in one place
//! and lets a new `Tier*`, `Product*` or sentinel key be discovered rather
//! than listed.
//!
//! ## What it refuses
//!
//! - A hardcoded key list: keys come from the files and the caller.
//! - A missing root: falls back to the caller environment with no watches.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use super::Build::Build;

/// The domain overlays merged in this order.
pub const Domains:[&str; 6] =
	[".Node", ".Extensions", ".PostHog", ".Diagnostics", ".Bundled", ".Shim"];

/// Discover the Land root: the first ancestor of `CARGO_MANIFEST_DIR` that
/// holds `.env.Land` or `.env.Land.Sample`.
pub fn Land_Root() -> Option<PathBuf> {
	let Manifest = std::env::var("CARGO_MANIFEST_DIR").ok()?;

	for Base in PathBuf::from(Manifest).ancestors().take(5) {
		if Base.join(".env.Land").is_file()
			|| Base.join(".env.Land.Sample").is_file()
		{
			return Some(Base.to_path_buf());
		}
	}

	None
}

/// Whether this run is a production build.
pub fn Is_Production() -> bool {
	let Node = std::env::var("NODE_ENV").unwrap_or_default();

	let Profile = std::env::var("Profile").unwrap_or_default();

	Node == "production"
		|| Profile.contains("release")
		|| Profile.contains("Release")
}

/// Strip the shell quoting an `.env.Land*` value may carry.
pub fn Unquote(Value:&str) -> String {
	let Value = Value.trim();

	for Quote in ['"', '\''] {
		if Value.len() >= 2
			&& Value.starts_with(Quote)
			&& Value.ends_with(Quote)
		{
			return Value[1..Value.len() - 1].to_string();
		}
	}

	match Value.find(" #") {
		Some(Index) => Value[..Index].trim_end().to_string(),

		None => Value.to_string(),
	}
}

/// Parse `.env.Land*` text into the map and the discovered key set.
pub fn Parse_Into(
	Text:&str,

	Out:&mut BTreeMap<String, String>,

	Discovered:&mut BTreeSet<String>,
) {
	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Trimmed = Trimmed.strip_prefix("export ").unwrap_or(Trimmed);

		let Some((Key, Value)) = Trimmed.split_once('=') else {
			continue;
		};

		let Key = Key.trim();

		if Key.is_empty()
			|| !Key.chars().all(|Each| Each.is_alphanumeric() || Each == '_')
		{
			continue;
		}

		Out.insert(Key.to_string(), Unquote(Value));

		Discovered.insert(Key.to_string());
	}
}

/// Read one `.env.Land*` file into the map, ignoring an unreadable file.
pub fn Read_File(
	At:&Path,

	Out:&mut BTreeMap<String, String>,

	Discovered:&mut BTreeSet<String>,
) {
	let Ok(Contents) = std::fs::read_to_string(At) else {
		return;
	};

	Parse_Into(&Contents, Out, Discovered);
}

/// Discover and merge every `.env.Land*` input: root file, production root
/// when production, each domain overlay and its production sibling, any other
/// overlay, then the caller's own environment last.
pub fn Resolve(
	Directives:&mut Build,
) -> (BTreeMap<String, String>, BTreeSet<String>) {
	let mut Resolved:BTreeMap<String, String> = BTreeMap::new();

	let mut Discovered:BTreeSet<String> = BTreeSet::new();

	let Some(Root) = Land_Root() else {
		for (Key, Value) in std::env::vars() {
			Resolved.insert(Key, Value);
		}

		return (Resolved, Discovered);
	};

	for Name in [".env.Land", ".env.Land.Sample"] {
		let At = Root.join(Name);

		if At.is_file() {
			Read_File(&At, &mut Resolved, &mut Discovered);

			Directives.Watch(&At.display().to_string());

			break;
		}
	}

	let Release = Is_Production();

	if Release {
		let At = Root.join(".env.Land.Production");

		if At.is_file() {
			Read_File(&At, &mut Resolved, &mut Discovered);

			Directives.Watch(&At.display().to_string());
		}
	}

	for Domain in Domains {
		let Base = format!(".env.Land{Domain}");

		for Name in [Base.clone(), format!("{Base}.Sample")] {
			let At = Root.join(&Name);

			if At.is_file() {
				Read_File(&At, &mut Resolved, &mut Discovered);

				Directives.Watch(&At.display().to_string());

				break;
			}
		}

		if Release {
			let At = Root.join(format!(".env.Land.Production{Domain}"));

			if At.is_file() {
				Read_File(&At, &mut Resolved, &mut Discovered);

				Directives.Watch(&At.display().to_string());
			}
		}
	}

	// Every other `.env.Land*` file is an optional overlay; editing it
	// invalidates the build script.
	if let Ok(Entries) = std::fs::read_dir(&Root) {
		for Entry in Entries.flatten() {
			let Name = Entry.file_name().to_string_lossy().to_string();

			if !Name.starts_with(".env.Land") {
				continue;
			}

			let At = Entry.path();

			Directives.Watch(&At.display().to_string());
		}
	}

	// Caller environment wins, matching the product merge's last layer.
	for (Key, Value) in std::env::vars() {
		Resolved.insert(Key, Value);
	}

	(Resolved, Discovered)
}

/// The rows pre-warmed into `cargo:rustc-env` and the generated module.
pub fn Prewarm_Rows(
	Environment:&BTreeMap<String, String>,

	Discovered:&BTreeSet<String>,
) -> Vec<(String, String)> {
	let mut Rows:Vec<(String, String)> = Vec::new();

	for Key in Discovered {
		if let Some(Value) = Environment.get(Key) {
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	for (Key, Value) in Environment {
		let Named = Key.starts_with("Tier")
			|| Key.starts_with("Product")
			|| Key.starts_with("Network");

		if Named && !Discovered.contains(Key) {
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	Rows.sort();

	Rows
}

/// Render the generated `Environment.rs` module text for the resolved rows.
pub fn Prewarm_Text(
	Environment:&BTreeMap<String, String>,

	Discovered:&BTreeSet<String>,
) -> String {
	let Rows = Prewarm_Rows(Environment, Discovered);

	let mut Text = String::from(
		"// Generated by Mountain/Build.rs from the resolved .env.Land* \
		 environment.\n// Do not edit.\npub const ALL: &[(&str, &str)] = &[\n",
	);

	for (Key, Value) in &Rows {
		Text.push_str(&format!("\t({:?}, {:?}),\n", Key, Value));
	}

	Text.push_str(
		"];\n\npub fn Get(Key:&str) -> Option<&'static str> \
		 {\nALL.iter()\n.find(|(Each, _)| *Each == Key)\n.map(|(_, Value)| \
		 *Value)\n}\n\npub fn Resolve(Key:&str) -> Option<String> \
		 {\nstd::env::var(Key)\n.ok()\n.or_else(|| Get(Key).map(|Each| \
		 Each.to_string()))\n}\n\npub fn Tiers() -> impl Iterator<Item = \
		 (&'static str, &'static str)> \
		 {\nALL.iter()\n.copied()\n.filter(|(Key, _)| \
		 Key.starts_with(\"Tier\"))\n}\n",
	);

	Text
}

/// Emit compile-time defaults for every `Tier*` key declared in any
/// `.env.Land*` file at the Land root.
pub fn Emit_Tier_Defaults(Directives:&mut Build) {
	let mut Defaults:BTreeMap<String, String> = BTreeMap::new();

	if let Some(Root) = Land_Root() {
		let mut Files:Vec<(String, PathBuf)> = std::fs::read_dir(&Root)
			.into_iter()
			.flatten()
			.flatten()
			.filter_map(|Entry| {
				let Name = Entry.file_name().to_string_lossy().to_string();

				Name.starts_with(".env.Land").then(|| (Name, Entry.path()))
			})
			.collect();

		Files.sort_by(|A, B| A.0.cmp(&B.0));

		for (_, At) in Files {
			let Ok(Contents) = std::fs::read_to_string(&At) else {
				continue;
			};

			for Line in Contents.lines() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty() || Trimmed.starts_with('#') {
					continue;
				}

				let Trimmed =
					Trimmed.strip_prefix("export ").unwrap_or(Trimmed);

				let Some((Key, Value)) = Trimmed.split_once('=') else {
					continue;
				};

				let Key = Key.trim();

				if Key.starts_with("Tier") && !Defaults.contains_key(Key) {
					Defaults.insert(Key.to_string(), Unquote(Value));
				}
			}
		}
	}

	for (Key, Value) in Defaults {
		Directives.Set(&Key, &Value);
	}
}

/// The feature names a crate declares in its own `Cargo.toml`.
pub fn Declared_Features(Manifest:&Path) -> BTreeSet<String> {
	let Ok(Text) = std::fs::read_to_string(Manifest) else {
		return BTreeSet::new();
	};

	let Ok(Value) = toml::from_str::<toml::Value>(&Text) else {
		return BTreeSet::new();
	};

	Value
		.get("features")
		.and_then(|Each| Each.as_table())
		.map(|Table| Table.keys().cloned().collect())
		.unwrap_or_default()
}

/// The binary name a crate builds, read from its own `Cargo.toml`
/// (`[[bin]] name`, falling back to `[package] name`).
pub fn Binary_Name(Manifest:&Path) -> Option<String> {
	let Text = std::fs::read_to_string(Manifest).ok()?;

	let Value = toml::from_str::<toml::Value>(&Text).ok()?;

	Value
		.get("bin")
		.and_then(|Each| Each.as_array())
		.and_then(|List| List.first())
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
		.or_else(|| {
			Value
				.get("package")
				.and_then(|Each| Each.get("name"))
				.and_then(|Each| Each.as_str())
				.map(|Each| Each.to_string())
		})
}

/// Emit Cargo feature cfgs from the resolved `Tier*` values and the feature
/// names this crate declares.
pub fn Emit_Tier_Features(
	Directives:&mut Build,

	Environment:&BTreeMap<String, String>,

	Declared:&BTreeSet<String>,
) {
	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") || Value.is_empty() {
			continue;
		}

		let Base = Key.strip_prefix("Tier").unwrap_or(Key);

		let Exact = format!("{Key}{Value}");

		let Known = Declared.contains(Base) || Declared.contains(&Exact);

		if !Known {
			continue;
		}

		if matches!(
			Value.as_str(),
			"Disabled" | "Node" | "None" | "Off" | "false"
		) {
			continue;
		}

		let Routed = matches!(
			Value.as_str(),
			"Mountain" | "Node" | "Disabled" | "Process" | "WebWorker"
		);

		if Routed && Declared.contains(Base) {
			Directives.Value("feature", Base);
		}

		if Declared.contains(&Exact) {
			Directives.Value("feature", &Exact);
		}
	}
}

/// Emit the profile sentinel (`Profile`, `Pack`, `Bundle`, `Compiler`) from the
/// resolved environment, watching the keys that select them.
pub fn Emit_Profile(
	Directives:&mut Build,

	Environment:&BTreeMap<String, String>,
) {
	let Get = |Key:&str| Environment.get(Key).cloned().unwrap_or_default();

	let Browser = Get("Browser");

	let MountainProfile = Get("Mountain");

	let Electron = Get("Electron");

	let Bundle = Get("Bundle");

	let Compiler = Get("Compiler");

	for Key in
		["Browser", "Mountain", "Electron", "Bundle", "Compiler", "Profile"]
	{
		Directives.Watch_Env(Key);
	}

	let Named = match Environment.get("Profile") {
		Some(Value) => Value.clone(),

		None => {
			if Electron == "true" {
				if Compiler.eq_ignore_ascii_case("rest") {
					"debug-electron-rest".into()
				} else {
					"debug-electron".into()
				}
			} else if MountainProfile == "true" {
				"debug-mountain".into()
			} else if Browser == "true" {
				"debug".into()
			} else {
				"unknown".into()
			}
		},
	};

	let Workbench = if Electron == "true" {
		"Electron"
	} else if MountainProfile == "true" {
		"Mountain"
	} else if Browser == "true" {
		"Browser"
	} else {
		"Unknown"
	};

	let CompilerLabel =
		if Compiler.is_empty() { "default" } else { Compiler.as_str() };

	Directives.Set("Profile", &Named);
	Directives.Set("Pack", Workbench);
	Directives.Set("Bundle", &Bundle);
	Directives.Set("Compiler", CompilerLabel);
}

/// Emit the PostHog/OTLP sentinel values as `cargo:rustc-env` with defaults.
pub fn Emit_PostHog(
	Directives:&mut Build,

	Environment:&BTreeMap<String, String>,
) {
	let Get = |Key:&str, Default:&str| {
		Environment.get(Key).cloned().unwrap_or_else(|| Default.to_string())
	};

	let Key = Get("Authorize", "");

	let Host = Get("Beam", "https://eu.i.posthog.com");

	let Enabled = Get("Report", "true");

	let DistinctID = Get("Brand", "");

	let Pipe = Get("Pipe", "http://127.0.0.1:4318");

	let Emit = Get("Emit", "true");

	let TelemetryCapture = Get("Capture", "true");

	let TraceFilter = Get("Trace", "all");

	Directives.Set("Authorize", &Key);
	Directives.Set("Beam", &Host);
	Directives.Set("Report", &Enabled);
	Directives.Set("Brand", &DistinctID);
	Directives.Set("Pipe", &Pipe);
	Directives.Set("Emit", &Emit);
	Directives.Set("Capture", &TelemetryCapture);
	Directives.Set("Trace", &TraceFilter);
}

/// Emit tier defaults, tier features, every `Tier*` value as `cargo:rustc-env`
/// and the `no_node_host` cfg for a `WebWorker` extension host.
pub fn Emit_Tiers(
	Directives:&mut Build,

	Environment:&BTreeMap<String, String>,

	Declared:&BTreeSet<String>,
) {
	Emit_Tier_Defaults(Directives);

	Emit_Tier_Features(Directives, Environment, Declared);

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") {
			continue;
		}

		Directives.Set(Key, Value);
		Directives.Watch_Env(Key);
	}

	let TierExtensionHost = Environment
		.get("TierExtensionHost")
		.cloned()
		.unwrap_or_else(|| String::from("Process"));

	if TierExtensionHost == "WebWorker" {
		Directives.Flag("no_node_host");
	}
}

/// Read `[package].version` from a `Cargo.toml` text.
pub fn Manifest_Version(Manifest:&str) -> Result<String, String> {
	let Value:toml::Value = toml::from_str(Manifest)
		.map_err(|Why| format!("Cargo.toml does not parse: {Why}"))?;

	Value
		.get("package")
		.and_then(|Each| Each.get("version"))
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string())
		.ok_or_else(|| String::from("Cargo.toml states no package.version"))
}

/// Watch `Cargo.toml`, emit `CARGO_PKG_VERSION` from its version and return
/// that version.
pub fn Package_Boilerplate(Directives:&mut Build) -> Result<String, String> {
	Directives.Watch("Cargo.toml");

	let Text = std::fs::read_to_string("Cargo.toml")
		.map_err(|Why| format!("Cargo.toml cannot be read: {Why}"))?;

	let Version = Manifest_Version(&Text)?;

	Directives.Set("CARGO_PKG_VERSION", &Version);

	Ok(Version)
}
