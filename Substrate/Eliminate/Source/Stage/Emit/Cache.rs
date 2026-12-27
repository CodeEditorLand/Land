//! # Eliminate::Stage::Emit::Cache: content-addressed skip cache for emitted files
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: true by default; disabled only when
//!   `LAND_REACTOR_BUILD` is `0`, `false`, `off`, `no` or `disabled`. When
//!   disabled a build never reads or writes the cache.
//! - `Context::Of() -> Option<Context>`: resolves the cache directory from
//!   `LAND_REACTOR_BUILD_CACHE` (absolute, or relative to the workspace root)
//!   or `<workspace>/Target/build-reactor/emit-cache`; the workspace root is
//!   the nearest ancestor `Cargo.toml` with a `[workspace]` table. It also
//!   reads the cache limits below.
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
//! - `MUST` bound cache growth: after recording a miss, under the per-cache
//!   lock, collection removes rows whose output file is gone, evicts rows older
//!   than `LAND_REACTOR_EMIT_CACHE_MAX_AGE_SECS` (default 30 days) or beyond
//!   `LAND_REACTOR_EMIT_CACHE_MAX_ENTRIES` (default 4096) or beyond
//!   `LAND_REACTOR_EMIT_CACHE_MAX_BYTES` (default 512 MiB of referenced output
//!   files), oldest-used first, and removes stale temporary files. A value of
//!   `0` disables the corresponding cap. The just-recorded row is never
//!   evicted. Collection only edits the manifest and its own temp files; it
//!   never deletes an emitted output file.
//! - `MUST` serialize manifest commits, hit-timestamp refreshes and collection
//!   per cache directory with `<dir>/.land-emit-cache.lock`, acquired around
//!   cache work only (never around `Form`/`Save`). Contention waits a bounded
//!   time (`LAND_REACTOR_EMIT_CACHE_LOCK_MS`, default 2000 ms) and then skips
//!   recording while the output is still written; a lock older than
//!   `LAND_REACTOR_EMIT_CACHE_LOCK_STALE_MS` (default 300000 ms) may be stolen.
//!   Hits read the atomically replaced manifest without the lock; a hit
//!   refreshes its row's last-used timestamp at most once per
//!   `LAND_REACTOR_EMIT_CACHE_REFRESH_SECS` (default 300 s) using a
//!   non-blocking lock attempt, so a busy lock never delays a hit.
//! - Counters `Hits`, `Misses`, `Repairs` (a miss whose row matched this input
//!   digest but whose output file was missing or altered) and `Pruned`
//!   (`Evicted` rows plus `Temps` files) live in fixed-size atomics and are
//!   readable through `Counters::Snapshot`. `LAND_REACTOR_EMIT_CACHE_TRACE=1`
//!   prints one `[land-reactor-build] emit-cache ...` line per decision and per
//!   non-empty collection to stderr.
//!
//! ## Limits
//!
//! - Only `Stage::Emit::Write` is cached; `Write_Checked::Fn` carries a
//!   caller-supplied validator with no stable identity, so it always runs the
//!   existing path.
//! - Cache layout: `<dir>/manifest.tsv` maps output path to input digest,
//!   output digest and last-used Unix seconds (four TSV columns; a legacy
//!   three-column row parses with last-used `0`); emitted files stay at their
//!   real output paths and are never stored as blobs or deleted by collection.
//!   Any other file in the cache directory is left untouched.
//! - `MAX_BYTES` bounds the total size of output files referenced by manifest
//!   rows, not bytes stored inside the cache directory; evicting a row only
//!   makes the next emit at that path a miss.
//! - The source fingerprint is best effort: when the `Eliminate`, `Hosted` and
//!   `Syntactic` source trees are absent only the static `INLINER` tag
//!   invalidates cached outputs. The external tsrs binary version is not part
//!   of the key.
//! - The lock is advisory (`create_new` plus mtime-based stale detection); a
//!   process paused longer than the stale threshold can lose its lock, so
//!   commits stay best effort and temp files younger than
//!   `LAND_REACTOR_EMIT_CACHE_TEMP_GRACE_SECS` (default 300 s) are never
//!   pruned.
//! - Format version 2 adds the last-used column and is part of the key tag, so
//!   a version 1 manifest is a one-time miss that collection then prunes.

/// Manifest/key format version. Bump it when the key or manifest semantics
/// change.
const FORMAT:&str = "land-emit-cache/2";

/// Inliner/format version tag. Bump it whenever the output of `Form`/`Save`
/// changes; the source fingerprint below catches most edits automatically.
const INLINER:&str = "eliminate-inliner/1";

/// The manifest header line.
const HEADER:&str = "# land-emit-cache manifest v2\n";

/// Lock file inside the cache directory, held only around cache work.
const LOCK_FILE:&str = ".land-emit-cache.lock";

/// Prefix of sibling manifest temporary files written by `Write_Manifest`.
const TEMP_PREFIX:&str = ".manifest.tsv.land-emit-tmp-";

/// Default bounded wait for the cache lock before skipping a record.
const DEFAULT_LOCK_WAIT_MS:u64 = 2_000;

/// Default age after which a lock left by a crashed process may be stolen.
const DEFAULT_LOCK_STALE_MS:u64 = 300_000;

/// Default age after which a leftover manifest temp file may be pruned.
const DEFAULT_TEMP_GRACE_SECS:u64 = 300;

/// Default minimum interval between last-used refreshes of one hit row.
const DEFAULT_REFRESH_SECS:u64 = 300;

/// Default maximum number of manifest rows kept (`0` disables the cap).
const DEFAULT_MAX_ENTRIES:usize = 4_096;

/// Default age after which a manifest row is evicted (`0` disables the cap).
const DEFAULT_MAX_AGE_SECS:u64 = 30 * 24 * 60 * 60;

/// Default maximum total size of referenced output files (`0` disables it).
const DEFAULT_MAX_BYTES:u64 = 512 * 1024 * 1024;

/// Bounded lock wait and cache-growth limits for one cache context.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
	/// Longest wait for the cache lock before a commit is skipped.
	Lock_Wait:std::time::Duration,

	/// Age after which an existing lock file may be stolen.
	Lock_Stale:std::time::Duration,

	/// Age after which a leftover manifest temp file may be removed.
	Temp_Grace:std::time::Duration,

	/// Minimum interval between last-used refreshes of one hit row.
	Refresh:std::time::Duration,

	/// Maximum number of manifest rows kept; `0` means unbounded.
	Max_Entries:usize,

	/// Maximum row age; `None` means no age eviction.
	Max_Age:Option<std::time::Duration>,

	/// Maximum total size of referenced output files; `None` is unbounded.
	Max_Bytes:Option<u64>,

	/// Whether per-decision and collection traces print to stderr.
	Trace:bool,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			Lock_Wait:std::time::Duration::from_millis(DEFAULT_LOCK_WAIT_MS),

			Lock_Stale:std::time::Duration::from_millis(DEFAULT_LOCK_STALE_MS),

			Temp_Grace:std::time::Duration::from_secs(DEFAULT_TEMP_GRACE_SECS),

			Refresh:std::time::Duration::from_secs(DEFAULT_REFRESH_SECS),

			Max_Entries:DEFAULT_MAX_ENTRIES,

			Max_Age:Some(std::time::Duration::from_secs(DEFAULT_MAX_AGE_SECS)),

			Max_Bytes:Some(DEFAULT_MAX_BYTES),

			Trace:false,
		}
	}
}

impl Limits {
	/// Read the cache knobs from the environment; malformed values keep the
	/// default and zero disables the entry/age/size caps.
	fn From_Env() -> Self {
		let mut Out = Self::default();

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_LOCK_MS") {
			Out.Lock_Wait = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_LOCK_STALE_MS") {
			Out.Lock_Stale = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_TEMP_GRACE_SECS")
		{
			Out.Temp_Grace = std::time::Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_REFRESH_SECS") {
			Out.Refresh = std::time::Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_MAX_ENTRIES") {
			Out.Max_Entries = Value as usize;
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_MAX_AGE_SECS") {
			Out.Max_Age =
				(Value > 0).then(|| std::time::Duration::from_secs(Value));
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_EMIT_CACHE_MAX_BYTES") {
			Out.Max_Bytes = (Value > 0).then_some(Value);
		}

		Out.Trace = std::env::var("LAND_REACTOR_EMIT_CACHE_TRACE")
			.ok()
			.map(|Value| Value.trim() == "1")
			.unwrap_or(false);

		Out
	}
}

/// Parse one unsigned environment knob; unset or malformed is `None`.
fn Env_U64(Name:&str) -> Option<u64> {
	std::env::var(Name).ok()?.trim().parse::<u64>().ok()
}

/// Whether the reactor build cache is enabled for this process.
pub(super) fn Enabled() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}

/// Print one emit-cache decision or collection summary when tracing is on.
fn Trace(Context:&Context, What:&str) {
	if Context.Limits.Trace {
		let _ = ::std::io::Write::write_fmt(
			&mut ::std::io::stderr(),
			::std::format_args!("[land-reactor-build] emit-cache {}\n", What),
		);
	}
}

/// Where the cache lives and how output paths are normalized.
#[derive(Clone)]
pub(super) struct Context {
	/// Cache directory holding `manifest.tsv` and the lock file.
	Dir:PathBuf,

	/// Directory relative `At` paths resolve against.
	Cwd:PathBuf,

	/// Workspace root: output paths under it are keyed repo-relative.
	Workspace:PathBuf,

	/// Lock wait and cache-growth limits for this context.
	Limits:Limits,

	/// Hit/miss/repair/prune counters shared by every emit in this context.
	Counters:Arc<Counters>,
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

		Some(Self {
			Dir,
			Cwd,
			Workspace,
			Limits:Limits::From_Env(),
			Counters:Global_Counters(),
		})
	}
}

/// Process-wide counters used by contexts resolved from the environment.
fn Global_Counters() -> Arc<Counters> {
	static GLOBAL:OnceLock<Arc<Counters>> = OnceLock::new();

	GLOBAL.get_or_init(|| Arc::new(Counters::default())).clone()
}

/// Fixed-size process counters: bounded memory regardless of cache size.
#[derive(Default)]
struct Counters {
	Hits:AtomicU64,

	Misses:AtomicU64,

	Repairs:AtomicU64,

	Evicted:AtomicU64,

	Temps:AtomicU64,
}

/// One point-in-time copy of the counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stats {
	/// Emits served from a verified manifest row without running
	/// `Form`/`Save`.
	Hits:u64,

	/// Emits that ran `Form`/`Save` because no valid row matched.
	Misses:u64,

	/// Misses whose row matched the input digest but whose output was missing
	/// or altered, so the output was restored by the unchanged path.
	Repairs:u64,

	/// Rows evicted by collection plus temporary files removed.
	Pruned:u64,

	/// Manifest rows removed by collection (dead, aged or over a cap).
	Evicted:u64,

	/// Leftover manifest temporary files removed by collection.
	Temps:u64,
}

impl Counters {
	/// Record one verified hit.
	fn Hit(&self) { self.Hits.fetch_add(1, Ordering::Relaxed); }

	/// Record one miss and whether it restored a missing or altered output.
	fn Miss(&self, Repair:bool) {
		self.Misses.fetch_add(1, Ordering::Relaxed);

		if Repair {
			self.Repairs.fetch_add(1, Ordering::Relaxed);
		}
	}

	/// Record rows and temporary files removed by collection.
	fn Pruned(&self, Evicted:u64, Temps:u64) {
		self.Evicted.fetch_add(Evicted, Ordering::Relaxed);

		self.Temps.fetch_add(Temps, Ordering::Relaxed);
	}

	/// Copy every counter without blocking on other emits.
	fn Snapshot(&self) -> Stats {
		let Evicted = self.Evicted.load(Ordering::Relaxed);

		let Temps = self.Temps.load(Ordering::Relaxed);

		Stats {
			Hits:self.Hits.load(Ordering::Relaxed),

			Misses:self.Misses.load(Ordering::Relaxed),

			Repairs:self.Repairs.load(Ordering::Relaxed),

			Pruned:Evicted.saturating_add(Temps),

			Evicted,

			Temps,
		}
	}
}

/// Seconds since the Unix epoch; `0` when the clock is before it.
fn Now_Secs() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Age| Age.as_secs())
		.unwrap_or(0)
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

/// One manifest row: the input digest that produced `Output` at this path and
/// when the row was last written or used (Unix seconds).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
	Input:String,

	Output:String,

	Used:u64,
}

/// What one `Write_At` call decided before doing any inlining.
struct Plan {
	Key:Key,

	Context:Context,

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

/// Resolve a manifest key path to the emitted file it describes.
fn Output_Path(Workspace:&Path, Path:&str) -> PathBuf {
	let Given = PathBuf::from(Path);

	if Given.is_absolute() { Given } else { Workspace.join(Given) }
}

/// Read the manifest; a missing, unreadable or malformed file reads as empty
/// (every output misses and the next commit rewrites it).
fn Read(Dir:&Path) -> BBTreeMap<String, Entry> {
	let Ok(Text) = std::fs::read_to_string(Manifest_Path(Dir)) else {
		return BBTreeMap::new();
	};

	Parse(&Text)
}

/// Parse manifest text, ignoring comments, blank lines and malformed rows.
/// Rows are `input`, `output`, `path` and optional `used`; a three-column row
/// (version 1) keeps `used = 0` so it is the first eviction candidate, while a
/// fourth column that is not an unsigned integer rejects the row.
fn Parse(Text:&str) -> BBTreeMap<String, Entry> {
	let mut Entries = BBTreeMap::new();

	for Line in Text.lines() {
		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let Parts:Vec<&str> = Line.split('\t').collect();

		let (Input, Output, Path, Used) = match Parts.as_slice() {
			[Input, Output, Path] => (*Input, *Output, *Path, 0),

			[Input, Output, Path, Used] => {
				let Ok(Used) = Used.parse::<u64>() else {
					continue;
				};

				(*Input, *Output, *Path, Used)
			},

			_ => continue,
		};

		if !Is_Digest(Input) || !Is_Digest(Output) || !Valid_Path(Path) {
			continue;
		}

		Entries.insert(
			Path.to_string(),
			Entry { Input:Input.to_string(), Output:Output.to_string(), Used },
		);
	}

	Entries
}

/// Render the manifest deterministically: header plus rows sorted by path.
fn Render(Entries:&BBTreeMap<String, Entry>) -> String {
	let mut Text = String::from(HEADER);

	for (Path, Entry) in Entries {
		Text.push_str(&Entry.Input);

		Text.push('\t');

		Text.push_str(&Entry.Output);

		Text.push('\t');

		Text.push_str(Path);

		Text.push('\t');

		Text.push_str(&Entry.Used.to_string());

		Text.push('\n');
	}

	Text
}

/// Write the manifest atomically, leaving identical bytes untouched.
fn Write_Manifest(
	Dir:&Path,

	Entries:&BBTreeMap<String, Entry>,
) -> std::io::Result<()> {
	let At = Manifest_Path(Dir);

	let Text = Render(Entries);

	if std::fs::read_to_string(&At).ok().as_deref() == Some(Text.as_str()) {
		return Ok(());
	}

	std::fs::create_dir_all(Dir)?;

	let Temp = Dir.join(format!(
		"{TEMP_PREFIX}{}-{}",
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

/// The held cache lock; removes its file on drop only while it still carries
/// this acquisition's token, so a lock stolen after the stale threshold is
/// never removed by its original owner.
struct Lock {
	At:PathBuf,

	Token:String,
}

impl Drop for Lock {
	fn drop(&mut self) {
		if std::fs::read_to_string(&self.At).ok().as_deref()
			== Some(self.Token.as_str())
		{
			let _ = std::fs::remove_file(&self.At);
		}
	}
}

/// Acquire the per-directory cache lock, waiting at most `Wait`. Returns
/// `None` on contention or when the cache directory cannot be written;
/// callers then skip the cache write and keep the emitted output.
fn Acquire(Context:&Context, Wait:std::time::Duration) -> Option<Lock> {
	std::fs::create_dir_all(&Context.Dir).ok()?;

	let At = Context.Dir.join(LOCK_FILE);

	let Deadline = std::time::Instant::now() + Wait;

	loop {
		match std::fs::OpenOptions::new().write(true).create_new(true).open(&At)
		{
			Ok(mut File) => {
				let Token = format!(
					"{}\t{}\n",
					std::process::id(),
					NEXT.fetch_add(1, Ordering::Relaxed)
				);

				if std::io::Write::write_all(&mut File, Token.as_bytes())
					.is_err()
				{
					let _ = std::fs::remove_file(&At);

					return None;
				}

				return Some(Lock { At, Token });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				if std::fs::metadata(&At)
					.ok()
					.and_then(|Meta| Meta.modified().ok())
					.and_then(|Time| Time.elapsed().ok())
					.map(|Age| Age >= Context.Limits.Lock_Stale)
					.unwrap_or(false)
				{
					let _ = std::fs::remove_file(&At);

					continue;
				}

				if std::time::Instant::now() >= Deadline {
					return None;
				}

				std::thread::sleep(std::time::Duration::from_millis(20));
			},

			Err(_) => return None,
		}
	}
}

/// Refresh one hit row's last-used timestamp at most once per `Refresh`, under
/// a non-blocking lock attempt. Best effort: a busy lock or failed write only
/// leaves the row older, never delays or fails the hit.
fn Refresh(Context:&Context, Key:&Key, Seen:&Entry) {
	let Now = Now_Secs();

	if std::time::Duration::from_secs(Now.saturating_sub(Seen.Used))
		< Context.Limits.Refresh
	{
		return;
	}

	let Some(_Lock) = Acquire(Context, std::time::Duration::ZERO) else {
		return;
	};

	let mut Entries = Read(&Context.Dir);

	let Some(Current) = Entries.get_mut(&Key.Path) else {
		return;
	};

	if Current.Input != Key.Input || Current.Output != Seen.Output {
		return;
	}

	if Now <= Current.Used {
		return;
	}

	Current.Used = Now;

	let _ = Write_Manifest(&Context.Dir, &Entries);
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

	let Existing = Entries.get(&Key.Path);

	let Hit = Fresh(Existing, &Key, Output.as_deref());

	let Repair =
		!Hit && Existing.map(|Entry| Entry.Input == Key.Input).unwrap_or(false);

	if Hit {
		Context.Counters.Hit();

		if let Some(Entry) = Existing {
			Refresh(Context, &Key, Entry);
		}

		Trace(Context, &format!("hit: {}", Key.Path));
	} else {
		Context.Counters.Miss(Repair);

		if Repair {
			Trace(Context, &format!("repair: {}", Key.Path));
		} else {
			Trace(Context, &format!("miss: {}", Key.Path));
		}
	}

	Some(Plan { Key, Context:Context.clone(), Hit })
}

/// What one collection pass removed.
struct Collected {
	Evicted:u64,

	Temps:u64,
}

/// The oldest-used row other than `Keep`, ties broken by path so eviction is
/// deterministic.
fn Oldest(Entries:&BBTreeMap<String, Entry>, Keep:&str) -> Option<String> {
	Entries
		.iter()
		.filter(|(Path, _)| Path.as_str() != Keep)
		.min_by(|(Path_A, A), (Path_B, B)| {
			A.Used.cmp(&B.Used).then_with(|| Path_A.cmp(Path_B))
		})
		.map(|(Path, _)| Path.clone())
}

/// Remove leftover manifest temp files older than `Temp_Grace`. Must be called
/// with the cache lock held; a temp file younger than the grace period may
/// belong to a writer whose lock was stolen and is left alone.
fn Sweep_Temps(Context:&Context) -> u64 {
	let Ok(Entries) = std::fs::read_dir(&Context.Dir) else {
		return 0;
	};

	let Now = std::time::SystemTime::now();

	let mut Removed = 0u64;

	for Entry in Entries.flatten() {
		if !Entry.file_name().to_string_lossy().starts_with(TEMP_PREFIX) {
			continue;
		}

		if Entry
			.metadata()
			.ok()
			.and_then(|Meta| Meta.modified().ok())
			.and_then(|Time| Now.duration_since(Time).ok())
			.map(|Age| Age >= Context.Limits.Temp_Grace)
			.unwrap_or(false)
			&& std::fs::remove_file(Entry.path()).is_ok()
		{
			Removed += 1;
		}
	}

	Removed
}

/// Enforce the entry/age/size limits on `Entries`, drop rows whose output file
/// is gone, and prune stale manifest temp files. Must be called with the cache
/// lock held. Only manifest rows and this cache's own temp files are removed:
/// emitted output files are never deleted, and unknown files in the cache
/// directory are left untouched. `Keep` (the row just recorded) is never
/// evicted, even when it alone exceeds a cap.
fn Collect(
	Context:&Context,

	Entries:&mut BBTreeMap<String, Entry>,

	Keep:&str,
) -> Collected {
	let Limits = Context.Limits;

	let Now = Now_Secs();

	let mut Evicted = 0u64;

	let mut Sizes:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Dead:Vec<String> = Vec::new();

	for (Path, _) in Entries.iter() {
		if let Some(Size) =
			std::fs::metadata(Output_Path(&Context.Workspace, Path))
				.ok()
				.filter(|Meta| Meta.is_file())
				.map(|Meta| Meta.len())
		{
			Sizes.insert(Path.clone(), Size);
		} else if Path.as_str() != Keep {
			Dead.push(Path.clone());
		} else {
			Sizes.insert(Path.clone(), 0);
		}
	}

	for Path in Dead {
		Entries.remove(&Path);

		Evicted += 1;
	}

	if let Some(Max_Age) = Limits.Max_Age {
		let Stale:Vec<String> = Entries
			.iter()
			.filter(|(Path, Entry)| {
				Path.as_str() != Keep
					&& std::time::Duration::from_secs(
						Now.saturating_sub(Entry.Used),
					) >= Max_Age
			})
			.map(|(Path, _)| Path.clone())
			.collect();

		for Path in Stale {
			Entries.remove(&Path);

			Sizes.remove(&Path);

			Evicted += 1;
		}
	}

	if Limits.Max_Entries > 0 {
		while Entries.len() > Limits.Max_Entries {
			let Some(Victim) = Oldest(Entries, Keep) else {
				break;
			};

			Entries.remove(&Victim);

			Sizes.remove(&Victim);

			Evicted += 1;
		}
	}

	if let Some(Max_Bytes) = Limits.Max_Bytes {
		let mut Total = Sizes
			.values()
			.copied()
			.fold(0u64, |Sum, Size| Sum.saturating_add(Size));

		while Total > Max_Bytes {
			let Some(Victim) = Oldest(Entries, Keep) else {
				break;
			};

			Entries.remove(&Victim);

			Total = Total.saturating_sub(Sizes.remove(&Victim).unwrap_or(0));

			Evicted += 1;
		}
	}

	Collected { Evicted, Temps:Sweep_Temps(Context) }
}

/// Record `Final`'s digest for a miss under the cache lock, then collect. Every
/// cache I/O failure is ignored; the emitted output is already written.
fn Commit(Plan:&Plan, Final:&str) {
	if Plan.Hit {
		return;
	}

	let Context = &Plan.Context;

	let Output = Hosted::Digest::Bytes::Fn(Final.as_bytes());

	let Some(_Lock) = Acquire(Context, Context.Limits.Lock_Wait) else {
		Trace(
			Context,
			&format!("miss (lock busy; not recorded): {}", Plan.Key.Path),
		);

		return;
	};

	let mut Entries = Read(&Context.Dir);

	Entries.insert(
		Plan.Key.Path.clone(),
		Entry { Input:Plan.Key.Input.clone(), Output, Used:Now_Secs() },
	);

	let Report = Collect(Context, &mut Entries, &Plan.Key.Path);

	let Written = Write_Manifest(&Context.Dir, &Entries).is_ok();

	Context
		.Counters
		.Pruned(if Written { Report.Evicted } else { 0 }, Report.Temps);

	if Report.Evicted > 0 || Report.Temps > 0 {
		let Totals = Context.Counters.Snapshot();

		Trace(
			Context,
			&format!(
				"gc: pruned {} row(s) and {} temp file(s); totals hits={} misses={} repairs={} pruned={}",
				Report.Evicted,
				Report.Temps,
				Totals.Hits,
				Totals.Misses,
				Totals.Repairs,
				Totals.Pruned,
			),
		);
	}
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

/// Distinguishes sibling manifest temporary files and lock tokens written by
/// one process.
static NEXT:AtomicU64 = AtomicU64::new(0);

use std::{
	path::{Component, Path, PathBuf},
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::unsync::BBTreeMap;

use crate::Contract::Result;

#[cfg(test)]
mod Tests;
