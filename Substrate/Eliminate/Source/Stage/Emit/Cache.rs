//! # Eliminate::Stage::Emit::Cache: content-addressed skip cache for emitted files
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: true by default; disabled only when
//!   `LAND_REACTOR_BUILD` is `0`, `false`, `off`, `no` or `disabled`. When
//!   disabled a build never reads or writes the cache.
//! - `Context::Of() -> Option<Context>`: resolves the cache directory from
//!   `LAND_REACTOR_BUILD_CACHE` (absolute, or relative to the workspace root)
//!   or `<Hosted::Cache::Shared::Root(workspace)>/emit-cache`, so worktrees and
//!   agents of one checkout share emit records; the workspace root is the
//!   nearest ancestor `Cargo.toml` with a `[workspace]` table. It also reads
//!   the cache limits below.
//! - `Write_At(&Context, At, Text, Producer)`: key the output by normalized
//!   output path, exact input text bytes, producer, inliner/format version tag
//!   and the default `Options` values. On a hit, where the manifest row for
//!   that path records this exact input digest and the existing output file's
//!   SHA-256 equals the recorded output digest, return `Ok(false)` without
//!   running `Form`/`Save`; otherwise run the unchanged `Form::Fn` + `Save::Fn`
//!   path and record the output digest atomically.
//! - `Decide(At, Text, Producer, Variant, DryRun) -> Option<Decision>`: the
//!   narrow public entry for a caller-owned form/save pipeline (the codegen
//!   `Eliminated::Stage`). The key adds the caller's `Variant` tag (for example
//!   the checked validator plus the script gate). `Decision::Hit()` answers
//!   whether the recorded input digest and the existing output file's SHA-256
//!   both match, so the caller may skip its form/validate/save work and report
//!   unchanged; `Decision::Commit(Final)` records the output digest on a miss
//!   (never in a dry run, and `DryRun` also disables hit-timestamp refresh).
//!   `None` when the cache is disabled or the emit cannot be keyed.
//! - `MUST` never fail a build because cache I/O failed: an unreadable,
//!   malformed or unwritable manifest degrades to a miss and the existing path
//!   still writes the output.
//! - Records are typed `Hosted::Cache::Manager` entries under namespace
//!   `eliminate-emit` (name the normalized output path, producer `FORMAT`,
//!   source the input digest, payload `{ Input, Output }`); the manager owns
//!   atomic replacement, identity validation, leases, eviction and the temp
//!   sweep.
//! - `MUST` bound cache growth: after recording a miss, collection removes rows
//!   whose output file is gone through guarded `Manager::Evict`, collects rows
//!   older than `LAND_REACTOR_EMIT_CACHE_MAX_AGE_SECS` (default 30 days) or
//!   beyond `LAND_REACTOR_EMIT_CACHE_MAX_ENTRIES` (default 4096) or beyond
//!   `LAND_REACTOR_EMIT_CACHE_MAX_BYTES` (default 512 MiB of referenced output
//!   files) through `Manager::Collect_Keeping` / guarded `Manager::Evict`,
//!   oldest-used first, and sweeps stale `.land-cache-*` temporary files. A
//!   value of `0` disables the corresponding cap. The just-recorded row is
//!   protected and never evicted. Collection only edits manager entries and its
//!   own temp files; it never deletes an emitted output file.
//! - `MUST` serialize collection and hit-timestamp refreshes with the shared
//!   manager lock `<dir>/.land-cache.lock`, acquired around cache work only
//!   (never around `Form`/`Save`). Entry publication is an atomic temp-sibling
//!   rename, so recording never waits on the lock and a busy lock never loses
//!   the emitted output. Collection waits a bounded time
//!   (`LAND_REACTOR_EMIT_CACHE_LOCK_MS`, default 2000 ms) and then leaves
//!   collection best effort; a lock older than
//!   `LAND_REACTOR_EMIT_CACHE_LOCK_STALE_MS` (default 300000 ms) may be stolen.
//!   Hits read the atomically replaced entry without the lock and refresh their
//!   last-used time through `Manager::Refresh` at most once per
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
//! - `Stage::Emit::Write` and callers of `Decide` are cached;
//!   `Write_Checked::Fn` carries a caller-supplied validator with no stable
//!   identity, so it always runs the existing path unless the caller passes a
//!   stable `Variant` tag through `Decide`.
//! - Cache layout: manager entries under `entries/eliminate-emit/<slot>/...`
//!   (`land.cache-entry/1` envelope with producer `FORMAT`, source the input
//!   digest and typed payload `{ Input, Output }`); emitted files stay at their
//!   real output paths and are never stored as blobs or deleted by collection.
//!   The retired `manifest.tsv` and `.land-emit-cache.lock` are inert unknown
//!   files; any other file in the cache directory is left untouched.
//! - `MAX_BYTES` bounds the total size of output files referenced by manifest
//!   rows, not bytes stored inside the cache directory; evicting a row only
//!   makes the next emit at that path a miss.
//! - The source fingerprint is best effort: when the `Eliminate`, `Hosted`,
//!   `Syntactic` and `Element/Maintain/Generator` source trees are absent only
//!   the static `INLINER` tag invalidates cached outputs; a present source
//!   tree that cannot be read makes the emit unkeyable (`Key_Of_Variant`
//!   returns `None`) so the caller runs the existing path instead of keying
//!   on a partial tree. The external tsrs binary version is not part of the
//!   key.
//! - The lock is advisory (`create_new` plus mtime-based stale detection); a
//!   process paused longer than the stale threshold can lose its lock, so
//!   commits stay best effort and temp files younger than
//!   `LAND_REACTOR_EMIT_CACHE_TEMP_GRACE_SECS` (default 300 s) are never
//!   pruned.
//! - Format version 3 is part of the key tag and is the manager producer; the
//!   retired TSV manifest is never read, so the first run after migration is a
//!   one-time miss that records a manager entry. The caller `Variant` is part
//!   of the key material, so the checked codegen variant and the unchecked
//!   `Write_At` variant never share a record.

/// Record/key format version and manager producer identity. Bump it when the
/// key or record semantics change.
const FORMAT:&str = "land-emit-cache/3";

/// Inliner/format version tag. Bump it whenever the output of `Form`/`Save`
/// changes; the source fingerprint below catches most edits automatically.
const INLINER:&str = "eliminate-inliner/1";

/// Key variant of the unchecked `Write_At` pipeline.
const VARIANT_FORM:&str = "form/1";

/// Cache namespace of emit records in the shared manager.
const NAMESPACE:&str = "eliminate-emit";

/// Prefix of sibling temp files swept by the shared manager (test seam).
#[cfg(test)]
const TEMP_PREFIX:&str = Hosted::Cache::Manager::Temp_Prefix;

use Hosted::Cache::Limits;

/// Whether the reactor build cache is enabled for this process.
pub(super) fn Enabled() -> bool { Hosted::Cache::Enabled::Fn() }

/// Print one emit-cache decision or collection summary when tracing is on.
fn Trace(Context:&Context, What:&str) {

	if Context.Limits.Trace {
		Hosted::BestEffort_Stderr!(
			"[land-reactor-build] emit-cache {}\n",

			What
		);
	}
}

/// Where the cache lives and how output paths are normalized.
#[derive(Clone)]
pub(super) struct Context {

	/// Cache directory holding manager `entries/` and the lock file.
	Dir:PathBuf,

	/// Directory relative `At` paths resolve against.
	CWD:PathBuf,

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
		let CWD = std::env::current_dir().ok()?;

		let Workspace = Hosted::File::Workspace_Root::Fn(&CWD)
			.unwrap_or_else(|| CWD.clone());

		let Dir = match Hosted::Environment::Typed::ReadLandReactorBuildCache()

		{
			Some(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => Hosted::Cache::Shared::Root(&Workspace).join("emit-cache"),
		};

		Some(Self {
			Dir,
			CWD,
			Workspace,
			Limits:Limits::From_Env("LAND_REACTOR_EMIT_CACHE"),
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

/// One output's key: normalized path plus the digest of every input factor.
struct Key {

	Path:String,

	Input:String,
}

/// Typed manager payload of one record: the input digest that produced
/// `Output` at this path.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Payload {

	Input:String,

	Output:String,
}

/// One record view: the input digest that produced `Output` at this path and
/// when the entry was last written or used (Unix milliseconds, the manager's
/// `Updated` stamp).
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
fn Version_Tag(Workspace:&Path) -> std::result::Result<String, String> {

	let Options = crate::Contract::Options::Struct::Default();

	Ok(format!(
		"{FORMAT}\0{INLINER}\0{}\0MaxSize={}\0InlineComments={}\0{}",

		env!("CARGO_PKG_VERSION"),

		Options.MaxSize,

		Options.InlineComments,

		Source_Tag(Workspace)?,
	))
}

/// Fingerprint of the `Eliminate`, `Hosted`, `Syntactic` and Generator
/// source trees, cached per process; empty when those trees are not beside
/// the workspace, `Err` when a present source tree cannot be read.
fn Source_Tag(Workspace:&Path) -> std::result::Result<String, String> {

	static Cached:OnceLock<(PathBuf, std::result::Result<String, String>)> =
		OnceLock::new();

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
/// every non-test `.rs` file under the inliner, formatting, validation and
/// codegen stage source trees. An absent source tree contributes no material;
/// a present tree that cannot be collected or read returns `Err`.
fn Source_Fingerprint(Workspace:&Path) -> std::result::Result<String, String> {

	let mut Material = Vec::new();

	for (Crate, Root) in [
		(
			"Eliminate",

			Workspace.join("Substrate").join("Eliminate").join("Source"),
		),

		("Hosted", Workspace.join("Substrate").join("Hosted").join("Source")),

		(
			"Syntactic",

			Workspace.join("Substrate").join("Syntactic").join("Source"),
		),

		(
			"Generator",

			Workspace
				.join("Element")
				.join("Maintain")
				.join("Generator")
				.join("Source"),
		),
	] {
		let mut Files = Vec::new();

		if let Err(Why) =
			Hosted::Cache::Collect_Sources::Fn(&Root, &Root, &mut Files)

		{
			let Absent = std::fs::metadata(&Root).err().is_some_and(|Error| {
				Error.kind() == std::io::ErrorKind::NotFound
			});

			if !Absent {
				return Err(Why);
			}

			Files.clear();
		}

		Files.sort();

		for Rel in &Files {
			let At = Root.join(Rel);

			let Bytes = std::fs::read(&At)
				.map_err(|Why| format!("{}: {Why}", At.display()))?;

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
		return Ok(String::new());
	}

	Ok(Hosted::Digest::Bytes::Fn(&Material))
}

/// The key of one emit: `At` normalized against the workspace, and the digest
/// of path, producer, variant tag, version tag and the exact input text bytes.
fn Key_Of(At:&Path, Text:&str, Producer:&str, Context:&Context) -> Option<Key> {

	Key_Of_Variant(At, Text, Producer, VARIANT_FORM, Context)
}

/// The key of one emit under a caller variant tag.
fn Key_Of_Variant(
	At:&Path,

	Text:&str,

	Producer:&str,

	Variant:&str,

	Context:&Context,
) -> Option<Key> {

	let Path = Key_Path(At, &Context.CWD, &Context.Workspace)?;

	let Tag = Version_Tag(&Context.Workspace).ok()?;

	let mut Stream = Hosted::Digest::Stream::Struct::New();

	Stream.Update(b"land-emit-cache-key/1\0");

	Stream.Update(Tag.as_bytes());

	Stream.Update(&[0u8]);

	Stream.Update(Producer.as_bytes());

	Stream.Update(&[0u8]);

	Stream.Update(&(Variant.len() as u64).to_be_bytes());

	Stream.Update(Variant.as_bytes());

	Stream.Update(&[0u8]);

	Stream.Update(Path.as_bytes());

	Stream.Update(&[0u8]);

	Stream.Update(&(Text.len() as u64).to_be_bytes());

	Stream.Update(Text.as_bytes());

	Some(Key { Path, Input:Stream.Finish() })
}

/// Normalize `At` to a stable workspace-relative, forward-slash key path.
fn Key_Path(At:&Path, CWD:&Path, Workspace:&Path) -> Option<String> {

	let Absolute =
		if At.is_absolute() { At.to_path_buf() } else { CWD.join(At) };

	let Cleaned = Hosted::Cache::Clean::Fn(&Absolute);

	let Shown = Cleaned
		.strip_prefix(Workspace)
		.map(Path::to_path_buf)
		.unwrap_or(Cleaned);

	let Text = Hosted::Path::Slash::Fn(&Shown.to_string_lossy());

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

/// Resolve a record key path to the emitted file it describes.
fn Output_Path(Workspace:&Path, Path:&str) -> PathBuf {

	let Given = PathBuf::from(Path);

	if Given.is_absolute() { Given } else { Workspace.join(Given) }
}

/// The shared manager over this context's cache directory and limits.
fn Manager_For(Context:&Context) -> Hosted::Cache::Manager::Manager {

	Manager_With_Limits(Context, Context.Limits)
}

/// The shared manager over this context's cache directory with `Limits`.
fn Manager_With_Limits(
	Context:&Context,

	Limits:Limits,
) -> Hosted::Cache::Manager::Manager {

	Hosted::Cache::Manager::Manager::New(
		&Context.Dir,

		Hosted::Cache::Policy::Struct::Persistent().With_Limits(Limits),
	)
}

/// The manager key of one emit record.
fn Manager_Key(Key:&Key) -> Option<Hosted::Cache::Key::Key> {

	Hosted::Cache::Key::Key::Of(NAMESPACE, &Key.Path, FORMAT, &Key.Input).ok()
}

/// The manager key naming an existing envelope.
fn Manager_Key_Of_Envelope(
	Envelope:&Hosted::Cache::Entry::Entry,
) -> Option<Hosted::Cache::Key::Key> {

	Hosted::Cache::Key::Key::Of(
		&Envelope.Namespace,

		&Envelope.Name,

		&Envelope.Producer,

		&Envelope.Source,
	)
	.ok()
}

/// Decode one envelope's typed record; malformed payloads, non-canonical
/// digests or a payload whose input differs from the envelope source are
/// ignored.
fn Decode_Envelope(Envelope:&Hosted::Cache::Entry::Entry) -> Option<Entry> {

	if Envelope.Producer != FORMAT || Envelope.Namespace != NAMESPACE {
		return None;
	}

	let Payload:Payload =
		serde_json::from_value(Envelope.Payload.clone()).ok()?;

	if !Is_Digest(&Payload.Input)

		|| !Is_Digest(&Payload.Output)

		|| Payload.Input != Envelope.Source
	{
		return None;
	}

	Some(Entry {
		Input:Payload.Input,

		Output:Payload.Output,

		Used:Envelope.Updated,
	})
}

/// Read every valid record as a path map (tests and inspection).
#[cfg(test)]
fn Read(Dir:&Path) -> BBTreeMap<String, Entry> {

	let Manager = Hosted::Cache::Manager::Manager::New(
		Dir,

		Hosted::Cache::Policy::Struct::Persistent()
			.With_Limits(Limits::default()),
	);

	let mut Entries = BBTreeMap::new();

	for Envelope in Manager.Entries() {
		if let Some(Entry) = Decode_Envelope(&Envelope) {
			Entries.insert(Envelope.Name, Entry);
		}
	}

	Entries
}

/// A 64-character lower-case hex SHA-256.
fn Is_Digest(Value:&str) -> bool {

	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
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

/// Refresh one hit row's last-used timestamp at most once per `Refresh`, under
/// the manager's non-blocking refresh. Best effort: a busy lock or failed
/// write only leaves the row older, never delays or fails the hit.
fn Refresh(
	Context:&Context,

	Manager_Key:&Hosted::Cache::Key::Key,

	Seen:&Entry,
) {

	let Now = Hosted::Time::Now_Millis::Fn();

	let Interval =
		u64::try_from(Context.Limits.Refresh.as_millis()).unwrap_or(u64::MAX);

	if Now.saturating_sub(Seen.Used) < Interval {
		return;
	}

	let _ = Manager_For(Context).Refresh(Manager_Key);
}

/// Decide hit or miss for one unchecked emit without running the inliner or
/// writing.
fn Begin_At(
	Context:&Context,

	At:&Path,

	Text:&str,

	Producer:&str,
) -> Option<Plan> {

	Begin_At_Variant(Context, At, Text, Producer, VARIANT_FORM, true)
}

/// Decide hit or miss for one emit under a caller variant tag; `Refresh_Hit`
/// is false on read-only check paths so a hit never writes a timestamp.
fn Begin_At_Variant(
	Context:&Context,

	At:&Path,

	Text:&str,

	Producer:&str,

	Variant:&str,

	Refresh_Hit:bool,
) -> Option<Plan> {

	let Key = Key_Of_Variant(At, Text, Producer, Variant, Context)?;

	let Manager_Key = Manager_Key(&Key)?;

	let Manager = Manager_For(Context);

	let Existing = match Manager.Read_Entry(&Manager_Key) {
		Hosted::Cache::Manager::Read::Hit(Envelope) => {
			Decode_Envelope(&Envelope).filter(|Entry| Entry.Input == Key.Input)
		},

		_ => None,
	};

	let Output = Hosted::Digest::File::Fn(At).ok();

	let Hit = Fresh(Existing.as_ref(), &Key, Output.as_deref());

	let Repair = !Hit
		&& Existing
			.as_ref()
			.map(|Entry| Entry.Input == Key.Input)
			.unwrap_or(false);

	if Hit {
		Context.Counters.Hit();

		if Refresh_Hit {
			if let Some(Entry) = &Existing {
				Refresh(Context, &Manager_Key, Entry);
			}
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

/// Enforce dead-row, age, entry-count and referenced-output-byte limits through
/// the shared manager's guarded collection/eviction, and sweep stale
/// `.land-cache-*` temp files. Only records and this cache's own temp files
/// are removed: emitted output files are never deleted, and unknown files in
/// the cache directory are left untouched. `Keep` (the record just written) is
/// protected and never evicted, even when it alone exceeds a cap.
fn Collect(
	Context:&Context,

	Manager:&Hosted::Cache::Manager::Manager,

	Keep:&Key,
) -> Collected {

	let Limits = Context.Limits;

	let mut Evicted = 0u64;

	// Dead rows: the referenced output file is gone.
	let mut Dead:Vec<Hosted::Cache::Key::Key> = Vec::new();

	for Envelope in Manager.Entries() {
		if Decode_Envelope(&Envelope).is_none() {
			continue;
		}

		if Envelope.Name == Keep.Path {
			continue;
		}

		let Present =
			std::fs::metadata(Output_Path(&Context.Workspace, &Envelope.Name))
				.ok()
				.filter(|Meta| Meta.is_file())
				.is_some();

		if !Present {
			if let Some(Dead_Key) = Manager_Key_Of_Envelope(&Envelope) {
				Dead.push(Dead_Key);
			}
		}
	}

	for Dead_Key in Dead {
		if matches!(
			Manager.Evict(&Dead_Key),

			Hosted::Cache::Manager::Evict::Removed
				| Hosted::Cache::Manager::Evict::Absent
		) {
			Evicted = Evicted.saturating_add(1);
		}
	}

	// Age and entry-count collection plus stale temp sweep; the manager's
	// entry-byte cap is disabled because `Max_Bytes` bounds the referenced
	// emitted output files enforced below.
	let Count_Limits = Hosted::Cache::Limits { Max_Bytes:None, ..Limits };

	let Count_Manager = Manager_With_Limits(Context, Count_Limits);

	let Snapshot = match Manager_Key(Keep) {
		Some(Keep_Key) => Count_Manager.Collect_Keeping(&Keep_Key),

		None => Count_Manager.Collect(),
	};

	Evicted = Evicted
		.saturating_add(Snapshot.Expired)
		.saturating_add(Snapshot.Evicted)
		.saturating_add(Snapshot.Corrupt_Removed);

	let Temps = Snapshot.Temps_Removed;

	// Referenced-output byte cap, oldest-used first, ties by logical path.
	if let Some(Max_Bytes) = Limits.Max_Bytes {
		let mut Survivors:Vec<(String, u64, u64, Hosted::Cache::Key::Key)> =
			Vec::new();

		for Envelope in Manager.Entries() {
			if Decode_Envelope(&Envelope).is_none() {
				continue;
			}

			let Some(Record_Key) = Manager_Key_Of_Envelope(&Envelope) else {
				continue;
			};

			let Size = std::fs::metadata(Output_Path(
				&Context.Workspace,

				&Envelope.Name,
			))
			.ok()
			.filter(|Meta| Meta.is_file())
			.map(|Meta| Meta.len())
			.unwrap_or(0);

			Survivors.push((
				Envelope.Name.clone(),

				Envelope.Updated,

				Size,

				Record_Key,
			));
		}

		let mut Total =
			Survivors.iter().map(|Each| Each.2).fold(0u64, u64::saturating_add);

		if Total > Max_Bytes {
			Survivors.sort_by(|Left, Right| {
				Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
			});

			for Each in Survivors {
				if Total <= Max_Bytes {
					break;
				}

				if Each.0 == Keep.Path {
					continue;
				}

				if matches!(
					Manager.Evict(&Each.3),

					Hosted::Cache::Manager::Evict::Removed
						| Hosted::Cache::Manager::Evict::Absent
				) {
					Evicted = Evicted.saturating_add(1);

					Total = Total.saturating_sub(Each.2);
				}
			}
		}
	}

	Collected { Evicted, Temps }
}

/// Record `Final`'s digest for a miss through the shared manager, then collect.
/// Every cache I/O failure is ignored; the emitted output is already written.
fn Commit(Plan:&Plan, Final:&str) {

	if Plan.Hit {
		return;
	}

	let Context = &Plan.Context;

	let Output = Hosted::Digest::Bytes::Fn(Final.as_bytes());

	let Some(Manager_Key) = Manager_Key(&Plan.Key) else {
		return;
	};

	let Manager = Manager_For(Context);

	let Row = Payload { Input:Plan.Key.Input.clone(), Output };

	if Manager.Write(&Manager_Key, &Row).is_err() {
		Trace(
			Context,

			&format!(
				"miss (cache write failed; not recorded): {}",

				Plan.Key.Path
			),
		);

		return;
	}

	let Report = Collect(Context, &Manager, &Plan.Key);

	Context.Counters.Pruned(Report.Evicted, Report.Temps);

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

/// One caller-owned emit decision: `Hit` skips the caller's form/validate/save
/// work; a miss runs it and records the final output digest through `Commit`.
pub struct Decision {

	Plan:Option<Plan>,

	DryRun:bool,
}

impl Decision {

	/// Whether the recorded input digest and the existing output digest both
	/// match, so the caller may report unchanged without forming or saving.
	pub fn Hit(&self) -> bool { matches!(&self.Plan, Some(Plan) if Plan.Hit) }

	/// Record `Final` as the output digest of a miss. A no-op on a dry run or
	/// when the emit could not be keyed.
	pub fn Commit(&self, Final:&str) {
		if self.DryRun {
			return;
		}

		if let Some(Plan) = &self.Plan {
			Commit(Plan, Final);
		}
	}
}

/// Decide hit or miss for one caller-owned emit pipeline under `Variant`.
///
/// Returns `None` when the cache is disabled, the context cannot be resolved
/// or the emit cannot be keyed; the caller then runs its uncached path.
pub fn Decide(
	At:&Path,

	Text:&str,

	Producer:&str,

	Variant:&str,

	DryRun:bool,
) -> Option<Decision> {

	if !Enabled() {
		return None;
	}

	let Context = Context::Of()?;

	let Plan =
		Begin_At_Variant(&Context, At, Text, Producer, Variant, !DryRun)?;

	Some(Decision { Plan:Some(Plan), DryRun })
}

/// The existing uncached path: form, then save when the bytes changed.
fn Direct(At:&Path, Text:&str, Producer:&str) -> Result::Type<bool> {

	let Final = super::Form::Fn(At, Text, Producer)?;

	super::Save::Fn(At, &Final)
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

#[cfg(test)]
use bbtree::unsync::BBTreeMap;

use crate::Contract::Result;

#[cfg(test)]
mod Tests;
