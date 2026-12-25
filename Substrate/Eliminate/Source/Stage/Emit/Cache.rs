//! # Eliminate::Stage::Emit::Cache: content-addressed skip cache for emitted files
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: true only when `LAND_REACTOR_BUILD=1`; a default
//!   build never reads or writes the cache.
//! - `Context::Of() -> Option<Context>`: resolves the cache directory from
//!   `LAND_REACTOR_BUILD_CACHE` (absolute, or relative to the workspace root)
//!   or `<workspace>/Target/build-reactor/emit-cache`; the workspace root is
//!   the nearest ancestor `Cargo.toml` with a `[workspace]` table.
//! - `Write_At(&Context, At, Text, Producer)`: key the output by normalized
//!   output path, exact input text bytes, producer, inliner/format version tag
//!   and the default `Options` values. On a hit, where the manifest row for
//!   that path records this exact input digest and the existing output file's
//!   SHA-256 equals the recorded output digest, return `Ok(false)` without
//!   running `Form`/`Save`; otherwise run the unchanged `Form::Fn` + `Save::Fn`
//!   path and record the output digest atomically.
//! - `MUST` never fail a build because cache I/O failed: an unreadable,
//!   malformed or unwritable manifest degrades to a miss and the existing path
//!   still writes the output.
//! - `MUST` leave rows sorted by output path and rewrite the manifest only when
//!   its text changed (mechanism: `Render`, `Write_Manifest`).
//!
//! ## Limits
//!
//! - Only `Stage::Emit::Write` is cached; `Write_Checked::Fn` carries a
//!   caller-supplied validator with no stable identity, so it always runs the
//!   existing path.
//! - Rows for outputs that are no longer emitted stay in the manifest and are
//!   ignored unless that path is emitted again with a matching output file;
//!   nothing is deleted from the cache.
//! - The source fingerprint is best effort: when the `Eliminate`, `Hosted` and
//!   `Syntactic` source trees are absent only the static `INLINER` tag
//!   invalidates cached outputs. The external tsrs binary version is not part
//!   of the key.
//! - No locking across processes: one build-script process owns the manifest;
//!   concurrent writers can only lose rows (a later miss), never corrupt an
//!   output.

/// Manifest/key format version. Bump it when the key or manifest semantics
/// change.
const FORMAT:&str = "land-emit-cache/1";

/// Inliner/format version tag. Bump it whenever the output of `Form`/`Save`
/// changes; the source fingerprint below catches most edits automatically.
const INLINER:&str = "eliminate-inliner/1";

/// The manifest header line.
const HEADER:&str = "# land-emit-cache manifest v1\n";

/// Whether the reactor build cache is enabled for this process.
pub(super) fn Enabled() -> bool {
	std::env::var("LAND_REACTOR_BUILD").ok().as_deref() == Some("1")
}

/// Where the cache lives and how output paths are normalized.
#[derive(Clone)]
pub(super) struct Context {
	/// Cache directory holding `manifest.tsv`.
	Dir:PathBuf,

	/// Directory relative `At` paths resolve against.
	Cwd:PathBuf,

	/// Workspace root: output paths under it are keyed repo-relative.
	Workspace:PathBuf,
}

impl Context {
	/// Resolve the cache context from the environment and current directory.
	pub(super) fn Of() -> Option<Self> {
		let Cwd = std::env::current_dir().ok()?;

		let Workspace = Workspace_Root(&Cwd).unwrap_or_else(|| Cwd.clone());

		let Dir = match std::env::var("LAND_REACTOR_BUILD_CACHE") {
			Ok(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => {
				Workspace
					.join("Target")
					.join("build-reactor")
					.join("emit-cache")
			},
		};

		Some(Self { Dir, Cwd, Workspace })
	}
}

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
fn Workspace_Root(Start:&Path) -> Option<PathBuf> {
	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Text) = std::fs::read_to_string(Dir.join("Cargo.toml")) {
			if Text.lines().any(|Line| Line.trim() == "[workspace]") {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}

/// One output's key: normalized path plus the digest of every input factor.
struct Key {
	Path:String,

	Input:String,
}

/// One manifest row: the input digest that produced `Output` at this path.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
	Input:String,

	Output:String,
}

/// What one `Write_At` call decided before doing any inlining.
struct Plan {
	Key:Key,

	Dir:PathBuf,

	Hit:bool,
}

/// The inliner/format version tag: format, inliner, crate version, the default
/// `Options` that affect output, and a best-effort fingerprint of the inliner,
/// formatting and validation source trees.
fn Version_Tag(Workspace:&Path) -> String {
	let Options = crate::Contract::Options::Struct::Default();

	format!(
		"{FORMAT}\0{INLINER}\0{}\0MaxSize={}\0InlineComments={}\0{}",
		env!("CARGO_PKG_VERSION"),
		Options.MaxSize,
		Options.InlineComments,
		Source_Tag(Workspace),
	)
}

/// Fingerprint of the `Eliminate`, `Hosted` and `Syntactic` source trees,
/// cached per process; empty when those trees are not beside the workspace.
fn Source_Tag(Workspace:&Path) -> String {
	static Cached:OnceLock<(PathBuf, String)> = OnceLock::new();

	let Known = Cached.get_or_init(|| {
		(Workspace.to_path_buf(), Source_Fingerprint(Workspace))
	});

	if Known.0 == Workspace {
		Known.1.clone()
	} else {
		Source_Fingerprint(Workspace)
	}
}

/// SHA-256 over crate names, sorted relative paths and per-file digests of
/// every non-test `.rs` file under the inliner, formatting and validation
/// source trees.
fn Source_Fingerprint(Workspace:&Path) -> String {
	let mut Material = Vec::new();

	for Crate in ["Eliminate", "Hosted", "Syntactic"] {
		let Root = Workspace.join("Substrate").join(Crate).join("Source");

		let mut Files = Vec::new();

		Collect_Sources(&Root, &Root, &mut Files);

		Files.sort();

		for Rel in &Files {
			let Ok(Bytes) = std::fs::read(Root.join(Rel)) else {
				continue;
			};

			Material.extend_from_slice(Crate.as_bytes());

			Material.push(0);

			Material.extend_from_slice(Rel.as_bytes());

			Material.push(0);

			Material.extend_from_slice(
				Hosted::Digest::Bytes::Fn(&Bytes).as_bytes(),
			);

			Material.push(b'\n');
		}
	}

	if Material.is_empty() {
		return String::new();
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
fn Collect_Sources(Root:&Path, Dir:&Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Collect_Sources(Root, &Path, Out);
		} else if Name.ends_with(".rs") {
			if let Ok(Rel) = Path.strip_prefix(Root) {
				Out.push(Rel.to_string_lossy().replace('\\', "/"));
			}
		}
	}
}

/// The key of one emit: `At` normalized against the workspace, and the digest
/// of path, producer, version tag and the exact input text bytes.
fn Key_Of(At:&Path, Text:&str, Producer:&str, Context:&Context) -> Option<Key> {
	let Path = Key_Path(At, &Context.Cwd, &Context.Workspace)?;

	let Tag = Version_Tag(&Context.Workspace);

	let mut Material = Vec::with_capacity(
		Text.len() + Tag.len() + Path.len() + Producer.len() + 96,
	);

	Material.extend_from_slice(b"land-emit-cache-key/1\0");

	Material.extend_from_slice(Tag.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Producer.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Path.as_bytes());

	Material.push(0);

	Material.extend_from_slice(&(Text.len() as u64).to_be_bytes());

	Material.extend_from_slice(Text.as_bytes());

	Some(Key { Path, Input:Hosted::Digest::Bytes::Fn(&Material) })
}

/// Normalize `At` to a stable workspace-relative, forward-slash key path.
fn Key_Path(At:&Path, Cwd:&Path, Workspace:&Path) -> Option<String> {
	let Absolute =
		if At.is_absolute() { At.to_path_buf() } else { Cwd.join(At) };

	let Cleaned = Clean(&Absolute);

	let Shown = Cleaned
		.strip_prefix(Workspace)
		.map(Path::to_path_buf)
		.unwrap_or(Cleaned);

	let Text = Shown.to_string_lossy().replace('\\', "/");

	if Text.is_empty()
		|| Text.contains('\t')
		|| Text.contains('\n')
		|| Text.contains('\r')
		|| Text.contains('\0')
	{
		return None;
	}

	Some(Text)
}

/// Lexically remove `.` and `..` components without touching the filesystem.
fn Clean(At:&Path) -> PathBuf {
	let mut Out = PathBuf::new();

	for Component in At.components() {
		match Component {
			Component::CurDir => {},

			Component::ParentDir => {
				let _ = Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Out
}

/// The manifest file inside the cache directory.
fn Manifest_Path(Dir:&Path) -> PathBuf { Dir.join("manifest.tsv") }

/// Read the manifest; a missing, unreadable or malformed file reads as empty
/// (every output misses and the next commit rewrites it).
fn Read(Dir:&Path) -> BTreeMap<String, Entry> {
	let Ok(Text) = std::fs::read_to_string(Manifest_Path(Dir)) else {
		return BTreeMap::new();
	};

	Parse(&Text)
}

/// Parse manifest text, ignoring comments, blank lines and malformed rows.
fn Parse(Text:&str) -> BTreeMap<String, Entry> {
	let mut Entries = BTreeMap::new();

	for Line in Text.lines() {
		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let mut Parts = Line.splitn(3, '\t');

		let (Some(Input), Some(Output), Some(Path)) =
			(Parts.next(), Parts.next(), Parts.next())
		else {
			continue;
		};

		if !Is_Digest(Input) || !Is_Digest(Output) || !Valid_Path(Path) {
			continue;
		}

		Entries.insert(
			Path.to_string(),
			Entry { Input:Input.to_string(), Output:Output.to_string() },
		);
	}

	Entries
}

/// Render the manifest deterministically: header plus rows sorted by path.
fn Render(Entries:&BTreeMap<String, Entry>) -> String {
	let mut Text = String::from(HEADER);

	for (Path, Entry) in Entries {
		Text.push_str(&Entry.Input);

		Text.push('\t');

		Text.push_str(&Entry.Output);

		Text.push('\t');

		Text.push_str(Path);

		Text.push('\n');
	}

	Text
}

/// Write the manifest atomically, leaving identical bytes untouched.
fn Write_Manifest(
	Dir:&Path,

	Entries:&BTreeMap<String, Entry>,
) -> std::io::Result<()> {
	let At = Manifest_Path(Dir);

	let Text = Render(Entries);

	if std::fs::read_to_string(&At).ok().as_deref() == Some(Text.as_str()) {
		return Ok(());
	}

	std::fs::create_dir_all(Dir)?;

	let Temp = Dir.join(format!(
		".manifest.tsv.land-emit-tmp-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	std::fs::write(&Temp, Text.as_bytes())?;

	match std::fs::rename(&Temp, &At) {
		Ok(()) => Ok(()),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// A 64-character lower-case hex SHA-256.
fn Is_Digest(Value:&str) -> bool {
	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

/// Whether a manifest path can be stored on one TSV line.
fn Valid_Path(Value:&str) -> bool {
	!Value.is_empty()
		&& !Value.contains('\t')
		&& !Value.contains('\n')
		&& !Value.contains('\r')
		&& !Value.contains('\0')
}

/// A hit needs the recorded input digest to match this key and the existing
/// output file's digest to match the recorded output digest.
fn Fresh(Entry:Option<&Entry>, Key:&Key, Output:Option<&str>) -> bool {
	match (Entry, Output) {
		(Some(Entry), Some(Digest)) => {
			Entry.Input == Key.Input && Entry.Output == Digest
		},

		_ => false,
	}
}

/// Decide hit or miss for one emit without running the inliner or writing.
fn Begin_At(
	Context:&Context,

	At:&Path,

	Text:&str,

	Producer:&str,
) -> Option<Plan> {
	let Key = Key_Of(At, Text, Producer, Context)?;

	let Entries = Read(&Context.Dir);

	let Output = Hosted::Digest::File::Fn(At).ok();

	let Hit = Fresh(Entries.get(&Key.Path), &Key, Output.as_deref());

	Some(Plan { Key, Dir:Context.Dir.clone(), Hit })
}

/// Record `Final`'s digest for a miss; every cache I/O failure is ignored.
fn Commit(Plan:&Plan, Final:&str) {
	if Plan.Hit {
		return;
	}

	let Output = Hosted::Digest::Bytes::Fn(Final.as_bytes());

	let mut Entries = Read(&Plan.Dir);

	if Entries
		.get(&Plan.Key.Path)
		.map(|Entry| Entry.Input == Plan.Key.Input && Entry.Output == Output)
		.unwrap_or(false)
	{
		return;
	}

	Entries.insert(
		Plan.Key.Path.clone(),
		Entry { Input:Plan.Key.Input.clone(), Output },
	);

	let _ = Write_Manifest(&Plan.Dir, &Entries);
}

/// Emit `Text` through the content-addressed cache with an explicit context.
pub(super) fn Write_At(
	Context:&Context,

	At:&Path,

	Text:&str,

	Producer:&str,
) -> Result::Type<bool> {
	let Some(Plan) = Begin_At(Context, At, Text, Producer) else {
		return Direct(At, Text, Producer);
	};

	if Plan.Hit {
		return Ok(false);
	}

	let Final = super::Form::Fn(At, Text, Producer)?;

	let Changed = super::Save::Fn(At, &Final)?;

	Commit(&Plan, &Final);

	Ok(Changed)
}

/// The existing uncached path: form, then save when the bytes changed.
fn Direct(At:&Path, Text:&str, Producer:&str) -> Result::Type<bool> {
	let Final = super::Form::Fn(At, Text, Producer)?;

	super::Save::Fn(At, &Final)
}

/// Distinguishes sibling manifest temporary files written by one process.
static NEXT:AtomicU64 = AtomicU64::new(0);

use std::{
	collections::BTreeMap,
	path::{Component, Path, PathBuf},
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use crate::Contract::Result;

#[cfg(test)]
mod Tests;
