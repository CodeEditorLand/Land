//! # Compositional::Environment: one reader for `.env.Land*`
//!
//! ## Contract
//!
//! - The reader MUST discover the Land root, merge `.env.Land*` in documented
//!   order, parse key/value lines, pre-warm keys into `cargo:rustc-env` and
//!   render the generated `Environment.rs` module.
//! - A hardcoded key list MUST be refused; keys come from files and caller; a
//!   missing root MUST fall back to caller environment with no watches.
//!
//! ## Limits
//!
//! - One reader keeps the env-file order and shell unquoting rules for every
//!   Element.
//! - No per-build-script copy of the discovery order.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use super::Build::Build;

/// The domain overlays merged in this order.
pub const Domains:[&str; 6] =
	[".Node", ".Extensions", ".Telemetry", ".Diagnostics", ".Bundled", ".Shim"];

/// The documented header of the generated `Environment.rs`; prose lives in the
/// sibling `Environment.md` asset, fenced so editors do not reformat it.
const Environment_Header_Text:&str = include_str!("Environment.md");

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

/// Discover and merge every `.env.Land*` input with the strict parser,
/// watching every file read and every `.env.Land*` overlay in the root.
pub fn Resolve(
	Directives:&mut Build,
) -> Result<(BBTreeMap<String, String>, BBTreeSet<String>), String> {

	let Some(Root) = Land_Root() else {
		return Ok((std::env::vars().collect(), BBTreeSet::new()));
	};

	let mut Watched = |At:&Path| {
		Directives.Watch(&At.display().to_string());
	};

	let (Resolved, Discovered) =
		Resolve_Files(&Root, Is_Production(), |_| true, &mut Watched)?;

	// Every other `.env.Land*` file is an optional overlay; editing it
	// invalidates the build script. The listing is sorted by name so the
	// directives are the same on every filesystem.
	let mut Overlays:Vec<(String, PathBuf)> = std::fs::read_dir(&Root)
		.into_iter()
		.flatten()
		.flatten()
		.filter_map(|Entry| {
			let Name = Entry.file_name().to_string_lossy().to_string();

			Name.starts_with(".env.Land").then(|| (Name, Entry.path()))
		})
		.collect();

	Overlays.sort_by(|A, B| A.0.cmp(&B.0));

	for (_, At) in Overlays {
		Directives.Watch(&At.display().to_string());
	}

	Ok((Resolved, Discovered))
}

/// The rows pre-warmed into `cargo:rustc-env` and the generated module.
pub fn Prewarm_Rows(
	Environment:&BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> Vec<(String, String)> {

	let mut Rows:Vec<(String, String)> = Vec::new();

	for Key in Discovered {
		if let Some(Value) = Environment.get(Key) {
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	for (Key, Value) in Environment {
		if (Key.starts_with("Tier")
			|| Key.starts_with("Product")
			|| Key.starts_with("Network"))

			&& !Discovered.contains(Key)

		{
			Rows.push((Key.clone(), Value.clone()));
		}
	}

	Rows.sort();

	Rows
}

/// Render the generated `Environment.rs` module text for the resolved rows:
/// `ALL`, `Get`, `Resolve` (recursive over `${Key}` / `$Key` references, env
/// first then the table at each level, depth-guarded at 16) and `Tiers`. The
/// body is tokens rendered through `Compositional::Build::Render` (`quote!` +
/// `prettyplease`), never string concatenation.
pub fn Prewarm_Text(
	Environment:&BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> String {

	let Rows = Prewarm_Rows(Environment, Discovered);

	let Pairs = Rows.iter().map(|(Key, Value)| quote! { (#Key, #Value) });

	let Tokens = quote! {
		pub const ALL:&[(&str, &str)] = &[ #(#Pairs),* ];

		pub fn Get(Key:&str) -> Option<&'static str> {
			ALL.iter().find(|(Each, _)| *Each == Key).map(|(_, Value)| *Value)
		}

		/// Resolve a key: the process environment first, then the generated
		/// table, then every `${Key}` / `$Key` reference in the value
		/// recursively (multi-pass, env first at each level, depth-guarded at
		/// 16 so a cycle yields the reference unexpanded instead of looping).
		pub fn Resolve(Key:&str) -> Option<String> {
			Resolve_Depth(Key, 0)
		}

		fn Resolve_Depth(Key:&str, Depth:u8) -> Option<String> {
			if Depth > 16 {
				return None;
			}

			let Value = std::env::var(Key)
				.ok()
				.or_else(|| Get(Key).map(|Each| Each.to_string()))?;

			Some(Expand(&Value, Depth))
		}

		fn Expand(Value:&str, Depth:u8) -> String {
			let mut Out = Hosted::Text::Builder::New();

			let mut Rest = Value;

			while let Some(At) = Rest.find('$') {
				Out.Text(&Rest[..At]);

				let After = &Rest[At + 1..];

				let (Name, Next) = match After.strip_prefix('{') {
					Some(Body) => match Body.find('}') {
						Some(End) => (Body[..End].to_string(), &Body[End + 1..]),

						None => (String::new(), After),
					},

					None => {
						let Len = After
							.bytes()
							.take_while(|Each| {
								Each.is_ascii_alphanumeric() || *Each == b'_'
							})
							.count();

						(After[..Len].to_string(), &After[Len..])
					},
				};

				if Name.is_empty() {
					Out.Char('$');

					Rest = After;

					continue;
				}

				match Resolve_Depth(&Name, Depth + 1) {
					Some(Resolved) => {
						Out.Text(&Resolved);
					}

					None => {
						Out.Char('$');

						Out.Text(&Name);
					},
				}

				Rest = Next;
			}

			Out.Text(Rest);

			Out.Finish()
		}

		pub fn Tiers() -> impl Iterator<Item = (&'static str, &'static str)> {
			ALL.iter().copied().filter(|(Key, _)| Key.starts_with("Tier"))
		}
	};

	let Body = match super::Build::Render(Tokens) {
		Ok(Body) => Body,

		Err(Cause) => format!("compile_error!({Cause:?});\n"),
	};

	let Header = Hosted::Markdown::FenceBody::Fn(Environment_Header_Text);

	format!("{Header}{Body}")
}

/// Emit every prewarm row as a build directive and return the generated
/// `Environment.rs` text for the caller to write into `OUT_DIR`.
pub fn Prewarm(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> String {

	for (Key, Value) in Prewarm_Rows(Environment, Discovered) {
		Directives.Set(&Key, &Value);

		Directives.Watch_Env(&Key);
	}

	Prewarm_Text(Environment, Discovered)
}

/// Emit compile-time defaults for every `Tier*` key declared in any
/// `.env.Land*` file at the Land root.
pub fn Emit_Tier_Defaults(Directives:&mut Build) {

	let mut Defaults:BBTreeMap<String, String> = BBTreeMap::new();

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
			let mut Parsed:BBTreeMap<String, String> = BBTreeMap::new();

			let mut Discovered:BBTreeSet<String> = BBTreeSet::new();

			if Apply_Strict(&mut Parsed, &mut Discovered, &At).is_err() {
				continue;
			}

			for (Key, Value) in Parsed {
				if Key.starts_with("Tier") && !Defaults.contains_key(&Key) {
					Defaults.insert(Key, Value);
				}
			}
		}
	}

	for (Key, Value) in Defaults {
		Directives.Set(&Key, &Value);
	}
}

/// The feature names a crate declares in its own `Cargo.toml`.
pub fn Declared_Features(Manifest:&Path) -> BBTreeSet<String> {

	let Ok(Text) = std::fs::read_to_string(Manifest) else {
		return BBTreeSet::new();
	};

	let Ok(Value) = toml::from_str::<toml::Value>(&Text) else {
		return BBTreeSet::new();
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

	Environment:&BBTreeMap<String, String>,

	Declared:&BBTreeSet<String>,
) {

	for (Key, Value) in Environment {
		if !Key.starts_with("Tier") || Value.is_empty() {
			continue;
		}

		let Base = Key.strip_prefix("Tier").unwrap_or(Key);

		let Exact = format!("{Key}{Value}");

		if !(Declared.contains(Base) || Declared.contains(&Exact)) {
			continue;
		}

		if matches!(
			Value.as_str(),

			"Disabled" | "Node" | "None" | "Off" | "false"
		) {
			continue;
		}

		if matches!(
			Value.as_str(),

			"Mountain" | "Node" | "Disabled" | "Process"
		) && Declared.contains(Base)

		{
			Directives.Cfg_Value("feature", Base);
		}

		if Declared.contains(&Exact) {
			Directives.Cfg_Value("feature", &Exact);
		}
	}
}

/// Emit the profile sentinel (`Profile`, `Pack`, `Bundle`, `Compiler`) from the
/// resolved environment, watching the keys that select them.
pub fn Emit_Profile(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,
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

/// Emit the OTLP telemetry sentinel values as `cargo:rustc-env` with defaults.
pub fn Emit_Telemetry(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,
) {

	let Get = |Key:&str, Default:&str| {
		Environment.get(Key).cloned().unwrap_or_else(|| Default.to_string())
	};

	let Pipe = Get("Pipe", "http://127.0.0.1:4318");

	let Emit = Get("Emit", "true");

	let TelemetryCapture = Get("Capture", "true");

	let TraceFilter = Get("Trace", "all");

	Directives.Set("Pipe", &Pipe);

	Directives.Set("Emit", &Emit);

	Directives.Set("Capture", &TelemetryCapture);

	Directives.Set("Trace", &TraceFilter);
}

/// Emit tier defaults, tier features and every `Tier*` value as
/// `cargo:rustc-env`.
pub fn Emit_Tiers(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,

	Declared:&BBTreeSet<String>,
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
}

/// Read `[package].version` from a `Cargo.toml` text.
///
/// A manifest that inherits the field (`version.workspace = true`) resolves
/// it from the enclosing workspace root's `[workspace.package].version`,
/// walking up from the current directory (the crate root in a build script).
pub fn Manifest_Version(Manifest:&str) -> Result<String, String> {

	let Value:toml::Value = toml::from_str(Manifest)
		.map_err(|Why| format!("Cargo.toml does not parse: {Why}"))?;

	match Value.get("package").and_then(|Each| Each.get("version")) {
		Some(toml::Value::String(Version)) => Ok(Version.clone()),

		Some(toml::Value::Table(Table))

			if Table.get("workspace").and_then(|Each| Each.as_bool())

				== Some(true) =>
		{
			let Ok(Start) = std::env::current_dir() else {
				return Err(String::from(
					"Cargo.toml inherits package.version from a workspace, \
					 but the current directory is unreadable",
				));
			};

			let mut Cursor = Some(Start.as_path());

			while let Some(At) = Cursor {
				if let Ok(Text) =
					std::fs::read_to_string(&At.join("Cargo.toml"))

				{
					if let Ok(Root) = toml::from_str::<toml::Value>(&Text) {
						if let Some(Version) = Root
							.get("workspace")
							.and_then(|Each| Each.get("package"))
							.and_then(|Each| Each.get("version"))
							.and_then(|Each| Each.as_str())

						{
							return Ok(Version.to_string());
						}
					}
				}

				Cursor = At.parent();
			}

			Err(String::from(
				"Cargo.toml inherits package.version from a workspace that \
				 states none",
			))
		},

		_ => Err(String::from("Cargo.toml states no package.version")),
	}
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

/// The root environment file names, in the order the shell looked for them.
pub const Root_Files:[&str; 2] = [".env.Land", ".env.Land.Sample"];

/// Resolve the `.env.Land*` files under `LandRoot` with the strict shell-like
/// parser: `$`/backticks outside single quotes and malformed lines are refused
/// with `file:line`, and caller variables win only when `Caller` accepts them.
pub fn Resolve_Map<F:Fn(&str) -> bool>(
	LandRoot:&Path,

	Release:bool,

	Caller:F,
) -> Result<BBTreeMap<String, String>, String> {

	let mut Ignore = |_:&Path| {};

	Resolve_Files(LandRoot, Release, Caller, &mut Ignore).map(|(Map, _)| Map)
}

/// The one file-order + strict-parse core both `Resolve` and `Resolve_Map`
/// use: root, production root, each domain overlay and its production sibling,
/// then the accepted caller variables last. `On_File` is called for every file
/// read so a build script can watch it.
fn Resolve_Files<F:Fn(&str) -> bool, G:FnMut(&Path)>(
	LandRoot:&Path,

	Release:bool,

	Caller:F,

	On_File:&mut G,
) -> Result<(BBTreeMap<String, String>, BBTreeSet<String>), String> {

	let mut Resolved:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Discovered:BBTreeSet<String> = BBTreeSet::new();

	if let Some(At) = Root_File(LandRoot) {
		On_File(&At);

		Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
	}

	if Release {
		if let Some(At) = Production_File(LandRoot, "") {
			On_File(&At);

			Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
		}
	}

	for Domain in Domains {
		if let Some(At) = Overlay_File(LandRoot, Domain) {
			On_File(&At);

			Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
		}

		if Release {
			if let Some(At) = Production_File(LandRoot, Domain) {
				On_File(&At);

				Apply_Strict(&mut Resolved, &mut Discovered, &At)?;
			}
		}
	}

	for (Key, Value) in std::env::vars() {
		if Caller(&Key) {
			Resolved.insert(Key, Value);
		}
	}

	Ok((Resolved, Discovered))
}

fn Root_File(LandRoot:&Path) -> Option<PathBuf> {

	for Name in Root_Files {
		let At = LandRoot.join(Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

fn Overlay_File(LandRoot:&Path, Suffix:&str) -> Option<PathBuf> {

	let Base = format!(".env.Land{Suffix}");

	for Name in [Base.clone(), format!("{Base}.Sample")] {
		let At = LandRoot.join(&Name);

		if At.is_file() {
			return Some(At);
		}
	}

	None
}

fn Production_File(LandRoot:&Path, Suffix:&str) -> Option<PathBuf> {

	let At = LandRoot.join(format!(".env.Land.Production{Suffix}"));

	match At.is_file() {
		true => Some(At),

		false => None,
	}
}

fn Apply_Strict(
	Resolved:&mut BBTreeMap<String, String>,

	Discovered:&mut BBTreeSet<String>,

	At:&Path,
) -> Result<(), String> {

	let Text = std::fs::read_to_string(At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	for (Index, Raw) in Text.lines().enumerate() {
		Parse_Line_Strict(Resolved, Discovered, At, Index + 1, Raw)?;
	}

	Ok(())
}

fn Parse_Line_Strict(
	Resolved:&mut BBTreeMap<String, String>,

	Discovered:&mut BBTreeSet<String>,

	At:&Path,

	Line:usize,

	Raw:&str,
) -> Result<(), String> {

	let Trimmed = Raw.trim();

	if Trimmed.is_empty() || Trimmed.starts_with('#') {
		return Ok(());
	}

	let Trimmed = match Trimmed.strip_prefix("export ") {
		Some(Rest) => Rest.trim_start(),

		None => Trimmed,
	};

	let (Key, Value) = match Trimmed.split_once('=') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"{}:{Line}: expected `key=value`",

				At.display()
			));
		},
	};

	let Key = Key.trim();

	if !Valid_Key(Key) {
		return Err(format!(
			"{}:{Line}: `{Key}` is not a shell variable name",

			At.display()
		));
	}

	let Value = Literal_Strict(At, Line, Key, Value.trim())?;

	Resolved.insert(Key.to_string(), Value);

	Discovered.insert(Key.to_string());

	Ok(())
}

fn Literal_Strict(
	At:&Path,

	Line:usize,

	Key:&str,

	Raw:&str,
) -> Result<String, String> {

	let Where = format!("{}:{Line}", At.display());

	let Quote = '"';

	match Raw.strip_prefix(Quote) {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once(Quote) {
				Some(Pair) => Pair,

				None => {
					return Err(format!(
						"{Where}: unterminated double quote in `{Key}`"
					));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(format!("{Where}: trailing text after `{Key}`"));
			}

			return Unescape_Strict(&Where, Key, Body);
		},

		None => {},
	}

	match Raw.strip_prefix('\'') {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once('\'') {
				Some(Pair) => Pair,

				None => {
					return Err(format!(
						"{Where}: unterminated single quote in `{Key}`"
					));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(format!("{Where}: trailing text after `{Key}`"));
			}

			return Ok(Body.to_string());
		},

		None => {},
	}

	let Value = match Raw.find(" #") {
		Some(Index) => &Raw[..Index],

		None => Raw,
	};

	let Value = Value.trim_end();

	if Value.contains('$') || Value.contains('`') {
		return Err(format!(
			"{Where}: `{Key}` needs shell expansion; write it literally"
		));
	}

	Ok(Value.to_string())
}

fn Unescape_Strict(Where:&str, Key:&str, Body:&str) -> Result<String, String> {

	let mut Out = String::new();

	let mut Chars = Body.chars();

	while let Some(Ch) = Chars.next() {
		match Ch {
			'\\' => {
				match Chars.next() {
					Some('n') => Out.push('\n'),

					Some('t') => Out.push('\t'),

					Some('r') => Out.push('\r'),

					Some('"') => Out.push('"'),

					Some('\\') => Out.push('\\'),

					Some('$') => Out.push('$'),

					Some('`') => Out.push('`'),

					Some(Other) => {
						Out.push('\\');

						Out.push(Other);
					},

					None => {
						return Err(format!(
							"{Where}: trailing backslash in `{Key}`"
						));
					},
				}
			},

			'$' | '`' => {
				return Err(format!(
					"{Where}: `{Key}` needs shell expansion; escape it or use \
					 single quotes"
				));
			},

			Other => Out.push(Other),
		}
	}

	Ok(Out)
}

fn Valid_Key(Key:&str) -> bool {

	let mut Chars = Key.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() || First == '_' => {},

		_ => return false,
	}

	Chars.all(|Ch| Ch.is_ascii_alphanumeric() || Ch == '_')
}
