//! # Hosted::Stage: structured per-stage build and regeneration telemetry
//!
//! ## Contract
//!
//! - `Measure<T>(Run) -> (T, Measured)`: runs `Run` once and records monotonic
//!   wall time through `Hosted::Time::System_Clock`, the wall-clock start and
//!   end milliseconds, the own-process CPU delta and peak working set through
//!   `Hosted::Platform::Process::Usage::Read()`. The closure result is returned
//!   unchanged.
//! - `Measure_Async(Run) -> (T, Measured)`: the same measurement for an async
//!   stage body; wall time spans the await and CPU/peak are the process-wide
//!   own-process values observed across it.
//! - `Measure_Child(Run) -> (T, Measured)`: runs `Run` returning the stage
//!   value plus caller-measured child `Usage` (from
//!   `Hosted::Platform::Process::Usage::{Wait_Child, Read_Children,
//!   Read_Job}`), adds the child CPU to the own-process CPU delta and reports
//!   the child peak working set when present (falling back to the own-process
//!   peak). This is how bounded Cargo child stages attribute child resources
//!   without a second telemetry schema.
//! - `Record` is the typed stage telemetry row: stage and owner identity, wall
//!   and CPU milliseconds, peak memory bytes, optional input and output SHA-256
//!   digests, cache outcome, why-rebuilt reason, changed and success flags.
//!   `Detail` carries the caller-supplied outcome fields and `Record::From`
//!   joins it with `Measured`.
//! - `Digest_Rows`, `Digest_Text`, `Digest_Parts`: SHA-256 over canonical stage
//!   input/output material through `Hosted::Digest::Bytes`. `Digest_Rows`
//!   hashes `Hosted::Certificate::DigestRow` rows in sorted order so row input
//!   order never changes the digest.
//! - `Emit(Record) -> Record`: stores the record in a bounded process-local
//!   ring (`MAXIMUM_RECENT`), forwards it to the installed sink, or to
//!   `Default_Sink` when none is installed. `Default_Sink` writes one canonical
//!   JSON line to standard error when `Hosted::Cache::Enabled::Fn()` (the
//!   existing `LAND_REACTOR_BUILD` switch) is on and stays silent otherwise.
//! - `Set_Sink`, `Current_Sink`, `Read`, `Reset`: install, read and clear the
//!   process-local sink and ring. `Render_JSON` and `Render_Text` render one
//!   record deterministically.
//! - `Render_Trace`, `Parse_Trace`, `Write_Trace`, `Read_Trace`: the one
//!   structured stage-trace format (canonical JSON lines of `Record`), read and
//!   written through `Hosted::File::WriteAtomic`/`Hosted::File::Read`.
//!   `Parse_Trace` skips blank and non-object diagnostic lines (for example
//!   cargo output captured beside stderr telemetry) and refuses malformed
//!   object lines.
//! - `Derivation(Cache, Changed)`: maps a `Hosted::Derivation::Cache` outcome
//!   and emission change flag onto `(Cache_Status, Why_Rebuilt)` so derivation
//!   callers use one mapping.
//! - `Cache`: the shared content-addressed skip-if-unchanged stage cache over
//!   `Hosted::Cache::Manager` + `Hosted::Digest`; see `Stage/Cache.rs`.
//! - `Budget`: portable relative-only performance budget policy and verdicts
//!   over paired baseline/measured values and sample medians; see
//!   `Stage/Budget.rs`.
//!
//! ## Limits
//!
//! - `Measure` and `Measure_Async` report own-process CPU and peak working set
//!   only; child usage is attributed by `Measure_Child` through the shared
//!   `Hosted::Platform::Process::Usage` owner where the platform exposes it.
//!   Unsupported fields stay `None`.
//! - Peak memory is the process high-water mark, not an isolated per-stage
//!   allocation peak; a child peak is the platform's aggregate high-water mark
//!   (Windows job accounting, Unix reaped-child maximum).
//! - `Input_Digest` and `Output_Digest` are `None` when the stage does not
//!   expose a content key or digest rows; absence is not an empty input.
//! - Records stay process-local except explicit `Write_Trace`/`Read_Trace` file
//!   calls; no transport, timers, thresholds or cache decisions. Stage owners
//!   keep their own cache and correctness logic.

/// Maximum recent stage records retained in the process-local ring.
pub const MAXIMUM_RECENT: usize = 64;

/// Cache outcome of one stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cache_Status {

	/// Reused existing outputs without running the stage body.
	Hit,

	/// Restored or rebuilt missing outputs from a verified cache entry.
	Repair,

	/// Ran the stage body because no valid cache entry or output existed.
	Miss,

	/// Ran the stage body without caching because the inputs were uncacheable
	/// or the cache was disabled.
	Skip,

	/// The stage has no content-addressed cache and always runs.
	Uncached,
}

impl Cache_Status {

	/// Canonical kebab-case word used in JSON and text renderings.
	pub fn As_Str(self) -> &'static str {
		match self {
			Cache_Status::Hit => "hit",

			Cache_Status::Repair => "repair",

			Cache_Status::Miss => "miss",

			Cache_Status::Skip => "skip",

			Cache_Status::Uncached => "uncached",
		}
	}
}

impl serde::Serialize for Cache_Status {

	fn serialize<S>(&self, Serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer, {
		Serializer.serialize_str(self.As_Str())
	}
}

impl<'de> serde::Deserialize<'de> for Cache_Status {

	fn deserialize<D>(Deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>, {
		let Text = String::deserialize(Deserializer)?;

		match Text.as_str() {
			"hit" => Ok(Cache_Status::Hit),

			"repair" => Ok(Cache_Status::Repair),

			"miss" => Ok(Cache_Status::Miss),

			"skip" => Ok(Cache_Status::Skip),

			"uncached" => Ok(Cache_Status::Uncached),

			Other => {
				Err(serde::de::Error::unknown_variant(
					Other,

					&["hit", "repair", "miss", "skip", "uncached"],
				))
			},
		}
	}
}

/// Explicit reason the stage ran or its outputs were rebuilt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why_Rebuilt {

	/// No in-memory or persistent cache entry existed for this input key.
	Cold,

	/// The input fingerprint differs from the cached key.
	Input_Changed,

	/// A declared output was missing.
	Output_Missing,

	/// An output differed from the freshly derived or recorded bytes.
	Output_Changed,

	/// The producer or generator identity or version changed.
	Generator_Changed,

	/// A relevant configuration value changed while inputs and generator stayed
	/// the same.
	Configuration_Changed,

	/// The content-addressed cache was explicitly disabled.
	Cache_Disabled,

	/// The inputs could not be fingerprinted safely.
	Uncacheable,

	/// The cache lock was contended or unavailable.
	Lock_Busy,

	/// The stage has no cache and always runs (gate, check, codegen, manual)
	/// or is a zero-artifact derivation with no verifiable output identity.
	Always_Run,

	/// The stage ran and its outputs were already current.
	Current,

	/// The stage did not expose a more specific reason.
	Unknown,
}

impl Why_Rebuilt {

	/// Canonical kebab-case word used in JSON and text renderings.
	pub fn As_Str(self) -> &'static str {
		match self {
			Why_Rebuilt::Cold => "cold",

			Why_Rebuilt::Input_Changed => "input-changed",

			Why_Rebuilt::Output_Missing => "output-missing",

			Why_Rebuilt::Output_Changed => "output-changed",

			Why_Rebuilt::Generator_Changed => "generator-changed",

			Why_Rebuilt::Configuration_Changed => "configuration-changed",

			Why_Rebuilt::Cache_Disabled => "cache-disabled",

			Why_Rebuilt::Uncacheable => "uncacheable",

			Why_Rebuilt::Lock_Busy => "lock-busy",

			Why_Rebuilt::Always_Run => "always-run",

			Why_Rebuilt::Current => "current",

			Why_Rebuilt::Unknown => "unknown",
		}
	}
}

impl serde::Serialize for Why_Rebuilt {

	fn serialize<S>(&self, Serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer, {
		Serializer.serialize_str(self.As_Str())
	}
}

impl<'de> serde::Deserialize<'de> for Why_Rebuilt {

	fn deserialize<D>(Deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>, {
		let Text = String::deserialize(Deserializer)?;

		match Text.as_str() {
			"cold" => Ok(Why_Rebuilt::Cold),

			"input-changed" => Ok(Why_Rebuilt::Input_Changed),

			"output-missing" => Ok(Why_Rebuilt::Output_Missing),

			"output-changed" => Ok(Why_Rebuilt::Output_Changed),

			"generator-changed" => Ok(Why_Rebuilt::Generator_Changed),

			"configuration-changed" => Ok(Why_Rebuilt::Configuration_Changed),

			"cache-disabled" => Ok(Why_Rebuilt::Cache_Disabled),

			"uncacheable" => Ok(Why_Rebuilt::Uncacheable),

			"lock-busy" => Ok(Why_Rebuilt::Lock_Busy),

			"always-run" => Ok(Why_Rebuilt::Always_Run),

			"current" => Ok(Why_Rebuilt::Current),

			"unknown" => Ok(Why_Rebuilt::Unknown),

			Other => {
				Err(serde::de::Error::unknown_variant(
					Other,

					&[
						"cold",

						"input-changed",

						"output-missing",

						"output-changed",

						"generator-changed",

						"configuration-changed",

						"cache-disabled",

						"uncacheable",

						"lock-busy",

						"always-run",

						"current",

						"unknown",
					],
				))
			},
		}
	}
}

/// Caller-supplied outcome fields of one stage run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {

	/// SHA-256 of the stage's canonical input material, when exposed.
	pub Input_Digest: Option<String>,

	/// SHA-256 of the stage's canonical output material, when exposed.
	pub Output_Digest: Option<String>,

	/// Cache outcome of the stage.
	pub Cache: Cache_Status,

	/// Explicit reason the stage ran or rebuilt outputs.
	pub Why: Why_Rebuilt,

	/// Whether the stage changed any output byte or derived row.
	pub Changed: bool,

	/// Whether the stage completed successfully.
	pub Success: bool,
}

impl Default for Detail {

	fn default() -> Self {
		Detail {
			Input_Digest: None,

			Output_Digest: None,

			Cache: Cache_Status::Uncached,

			Why: Why_Rebuilt::Always_Run,

			Changed: false,

			Success: true,
		}
	}
}

impl Detail {

	/// Build a detail with the given cache outcome and why-rebuilt reason.
	pub fn New(Cache: Cache_Status, Why: Why_Rebuilt) -> Self {
		Detail { Cache, Why, ..Detail::default() }
	}

	/// Set the input digest.
	pub fn With_Input(mut self, Digest: impl Into<String>) -> Self {
		self.Input_Digest = Some(Digest.into());

		self
	}

	/// Set the output digest.
	pub fn With_Output(mut self, Digest: impl Into<String>) -> Self {
		self.Output_Digest = Some(Digest.into());

		self
	}

	/// Set the changed flag.
	pub fn With_Changed(mut self, Changed: bool) -> Self {
		self.Changed = Changed;

		self
	}

	/// Set the success flag.
	pub fn With_Success(mut self, Success: bool) -> Self {
		self.Success = Success;

		self
	}
}

/// Wall and resource measurements captured around one stage body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Measured {

	/// Wall-clock milliseconds since the Unix epoch when the stage started.
	pub Start_Millis: u64,

	/// Wall-clock milliseconds since the Unix epoch when the stage finished.
	pub End_Millis: u64,

	/// Monotonic wall time spent in the stage body in whole milliseconds.
	pub Wall_Millis: u64,

	/// Stage CPU time spent in the stage body in whole milliseconds (own
	/// process, plus attributed child CPU for `Measure_Child`), when
	/// available.
	pub CPU_Millis: Option<u64>,

	/// Peak working set observed for the stage, in bytes, when available
	/// (own process, or the attributed child peak for `Measure_Child`).
	pub Peak_Memory_Bytes: Option<u64>,
}

/// One typed stage telemetry record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Record {

	/// Canonical stage identifier (for example `Maintain.Provenance`).
	pub Stage: String,

	/// Source owner that implements the stage.
	pub Owner: String,

	/// Wall-clock milliseconds since the Unix epoch when the stage finished.
	pub Timestamp_Millis: u64,

	/// Monotonic wall time spent in the stage body in whole milliseconds.
	pub Wall_Millis: u64,

	/// Stage CPU time spent in the stage body in whole milliseconds (own
	/// process, plus attributed child CPU for `Measure_Child`), when
	/// available.
	pub CPU_Millis: Option<u64>,

	/// Peak working set observed for the stage, in bytes, when available
	/// (own process, or the attributed child peak for `Measure_Child`).
	pub Peak_Memory_Bytes: Option<u64>,

	/// SHA-256 of the stage's canonical input material, when exposed.
	pub Input_Digest: Option<String>,

	/// SHA-256 of the stage's canonical output material, when exposed.
	pub Output_Digest: Option<String>,

	/// Cache outcome of the stage.
	pub Cache: Cache_Status,

	/// Explicit reason the stage ran or rebuilt outputs.
	pub Why_Rebuilt: Why_Rebuilt,

	/// Whether the stage changed any output byte or derived row.
	pub Changed: bool,

	/// Whether the stage completed successfully.
	pub Success: bool,
}

// Carrier subject Kind for one stage telemetry record row.
Carrier::Define_Container_Kind!(StageRecordKind, "StageRecord", Record);

/// Canonical Container row carrying one stage telemetry record as its Body.
pub type StageRecordContainer = Carrier::Container<StageRecordKind>;

/// Canonical Item-role alias for one stage telemetry Container row.
pub type StageRecordNotice = Carrier::Notice<StageRecordKind>;

impl Record {

	/// Wraps this stage telemetry record in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> StageRecordContainer {
		StageRecordContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl Record {

	/// Join a measurement with the caller's stage identity and outcome detail.
	pub fn From(
		Stage: impl Into<String>,

		Owner: impl Into<String>,

		Measured: Measured,

		Detail: Detail,
	) -> Self {
		Record {
			Stage: Stage.into(),

			Owner: Owner.into(),

			Timestamp_Millis: Measured.End_Millis,

			Wall_Millis: Measured.Wall_Millis,

			CPU_Millis: Measured.CPU_Millis,

			Peak_Memory_Bytes: Measured.Peak_Memory_Bytes,

			Input_Digest: Detail.Input_Digest,

			Output_Digest: Detail.Output_Digest,

			Cache: Detail.Cache,

			Why_Rebuilt: Detail.Why,

			Changed: Detail.Changed,

			Success: Detail.Success,
		}
	}
}

/// Run one stage body and capture its wall time and own-process resource use.
pub fn Measure<T>(Run: impl FnOnce() -> T) -> (T, Measured) {

	let Clock = crate::Time::System_Clock::New();

	let Start_Uptime = Clock.Uptime();

	let Start_Millis = Clock.Wall_Millis();

	let Before = Process_Usage();

	let Value = Run();

	let After = Process_Usage();

	let End_Millis = Clock.Wall_Millis();

	let Wall_Millis =
		Clock.Uptime().saturating_sub(Start_Uptime).as_millis() as u64;

	let CPU_Millis = match (Before.0, After.0) {
		(Some(First), Some(Last)) => Some(Last.saturating_sub(First)),

		_ => None,
	};

	(
		Value,

		Measured {
			Start_Millis,

			End_Millis,

			Wall_Millis,

			CPU_Millis,

			Peak_Memory_Bytes: After.1,
		},
	)
}

/// Run one async stage body and capture its wall time and own-process resource
/// use across the await.
pub async fn Measure_Async<T>(
	Run: impl std::future::Future<Output = T>,
) -> (T, Measured) {

	let Clock = crate::Time::System_Clock::New();

	let Start_Uptime = Clock.Uptime();

	let Start_Millis = Clock.Wall_Millis();

	let Before = Process_Usage();

	let Value = Run.await;

	let After = Process_Usage();

	let End_Millis = Clock.Wall_Millis();

	let Wall_Millis =
		Clock.Uptime().saturating_sub(Start_Uptime).as_millis() as u64;

	let CPU_Millis = match (Before.0, After.0) {
		(Some(First), Some(Last)) => Some(Last.saturating_sub(First)),

		_ => None,
	};

	(
		Value,

		Measured {
			Start_Millis,

			End_Millis,

			Wall_Millis,

			CPU_Millis,

			Peak_Memory_Bytes: After.1,
		},
	)
}

/// Run one stage body that spawns children and capture its wall time plus own
/// and child resource use.
///
/// `Run` returns the stage value and the child `Usage` measured by the caller
/// through the shared `Hosted::Platform::Process::Usage` owner. The returned
/// measurement adds child CPU to the own-process CPU delta and uses the child
/// peak working set when present, falling back to the own-process peak.
pub fn Measure_Child<T>(
	Run: impl FnOnce() -> (T, crate::Platform::Process::Usage::Usage),
) -> (T, Measured) {

	let Clock = crate::Time::System_Clock::New();

	let Start_Uptime = Clock.Uptime();

	let Start_Millis = Clock.Wall_Millis();

	let Before = Process_Usage();

	let (Value, Child) = Run();

	let After = Process_Usage();

	let End_Millis = Clock.Wall_Millis();

	let Wall_Millis =
		Clock.Uptime().saturating_sub(Start_Uptime).as_millis() as u64;

	let Own_CPU = match (Before.0, After.0) {
		(Some(First), Some(Last)) => Some(Last.saturating_sub(First)),

		_ => None,
	};

	let CPU_Millis = match (Own_CPU, Child.CPU_Millis) {
		(Some(Own), Some(Child_CPU)) => Some(Own.saturating_add(Child_CPU)),

		(Some(Own), None) => Some(Own),

		(None, Some(Child_CPU)) => Some(Child_CPU),

		(None, None) => None,
	};

	(
		Value,

		Measured {
			Start_Millis,

			End_Millis,

			Wall_Millis,

			CPU_Millis,

			Peak_Memory_Bytes: Child.Peak_Memory_Bytes.or(After.1),
		},
	)
}

#[cfg(not(target_family = "wasm"))]
fn Process_Usage() -> (Option<u64>, Option<u64>) {

	let Usage = crate::Platform::Process::Usage::Read();

	(Usage.CPU_Millis, Usage.Peak_Memory_Bytes)
}

#[cfg(target_family = "wasm")]
fn Process_Usage() -> (Option<u64>, Option<u64>) { (None, None) }

/// SHA-256 of UTF-8 text through the shared digest owner.
pub fn Digest_Text(Text: &str) -> String {

	crate::Digest::Bytes::Fn(Text.as_bytes())
}

/// SHA-256 of an ordered list of length-prefixed text parts.
pub fn Digest_Parts(Parts: &[&str]) -> String {

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land.stage-parts/1\0");

	for Part in Parts {
		Material.extend_from_slice(&(Part.len() as u64).to_be_bytes());

		Material.extend_from_slice(Part.as_bytes());
	}

	crate::Digest::Bytes::Fn(&Material)
}

/// SHA-256 of certificate digest rows in sorted order.
pub fn Digest_Rows(Rows: &[crate::Certificate::DigestRow]) -> String {

	let mut Sorted: Vec<&crate::Certificate::DigestRow> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| {
		(&Left.Path, &Left.Kind, &Left.SHA256, Left.Bytes, &Left.Policy).cmp(&(
			&Right.Path,

			&Right.Kind,

			&Right.SHA256,

			Right.Bytes,

			&Right.Policy,
		))
	});

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land.stage-rows/1\0");

	for Row in Sorted {
		Material.extend_from_slice(Row.Path.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.Kind.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.SHA256.as_bytes());

		Material.push(0);

		Material.extend_from_slice(&Row.Bytes.to_be_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.Policy.as_bytes());

		Material.push(0);
	}

	crate::Digest::Bytes::Fn(&Material)
}

/// Map a shared derivation cache outcome and emission change flag onto the
/// stage cache status and why-rebuilt reason.
pub fn Derivation(
	Cache: crate::Derivation::Cache,

	Changed: bool,
) -> (Cache_Status, Why_Rebuilt) {

	let Status = match Cache {
		crate::Derivation::Cache::Computed => Cache_Status::Miss,

		crate::Derivation::Cache::Memory
		| crate::Derivation::Cache::Persistent => Cache_Status::Hit,
	};

	let Why = match (Cache, Changed) {
		(_, true) => Why_Rebuilt::Output_Changed,

		(crate::Derivation::Cache::Computed, false) => Why_Rebuilt::Cold,

		(_, false) => Why_Rebuilt::Current,
	};

	(Status, Why)
}

/// Process-wide sink invoked for every emitted stage record.
pub type Sink = fn(&Record);

static SINK: Mutex<Option<Sink>> = Mutex::new(None);

static RECENT: Mutex<VecDeque<Record>> = Mutex::new(VecDeque::new());

fn Lock_Sink() -> MutexGuard<'static, Option<Sink>> {

	match SINK.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

fn Lock_Recent() -> MutexGuard<'static, VecDeque<Record>> {

	match RECENT.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Install or remove the process-wide stage telemetry sink.
pub fn Set_Sink(Sink: Option<fn(&Record)>) { *Lock_Sink() = Sink; }

/// Read the currently installed sink without changing it.
pub fn Current_Sink() -> Option<Sink> { *Lock_Sink() }

/// Record one stage in the bounded ring and forward it to the sink.
pub fn Emit(Record: Record) -> Record {

	{
		let mut Recent = Lock_Recent();

		Recent.push_back(Record.clone());

		while Recent.len() > MAXIMUM_RECENT {
			Recent.pop_front();
		}
	}

	let Sink = Current_Sink();

	let Outcome =
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			match Sink {
				Some(Function) => Function(&Record),

				None => Default_Sink(&Record),
			}
		}));

	let _ = Outcome;

	Record
}

/// Read a defensive snapshot of the bounded stage ring.
pub fn Read() -> Vec<Record> { Lock_Recent().iter().cloned().collect() }

/// Clear the bounded stage ring.
pub fn Reset() { Lock_Recent().clear(); }

/// Default sink: one canonical JSON line to standard error when the reactor
/// build switch is enabled; silent otherwise.
pub fn Default_Sink(Record: &Record) {

	if !crate::Cache::Enabled::Fn() {
		return;
	}

	// swallow-policy: justified: best-effort stderr stage-record write; a
	// broken stderr is safe to ignore
	let _ = crate::Stdio::Stderr::Fn(format_args!("{}\n", Render_JSON(Record)));
}

/// Render one record as a single-line canonical JSON object.
pub fn Render_JSON(Record: &Record) -> String {

	serde_json::to_string(Record)
		.unwrap_or_else(|_| String::from("{\"Stage\":\"unknown\"}"))
}

/// Render one record as a human-readable line.
pub fn Render_Text(Record: &Record) -> String {

	let CPU = match Record.CPU_Millis {
		Some(Value) => format!("{Value}ms"),

		None => String::from("-"),
	};

	let Memory = match Record.Peak_Memory_Bytes {
		Some(Value) => format!("{Value}B"),

		None => String::from("-"),
	};

	let Input = Record.Input_Digest.as_deref().unwrap_or("-");

	let Output = Record.Output_Digest.as_deref().unwrap_or("-");

	format!(
		"[stage] {} wall={}ms cpu={} peak={} cache={} why={} changed={} success={} input={} output={} owner={}",

		Record.Stage,

		Record.Wall_Millis,

		CPU,

		Memory,

		Record.Cache.As_Str(),

		Record.Why_Rebuilt.As_Str(),

		Record.Changed,

		Record.Success,

		Input,

		Output,

		Record.Owner,
	)
}

/// Render records as canonical JSON lines (the structured stage-trace format).
pub fn Render_Trace(Records: &[Record]) -> String {

	let mut Out = String::new();

	for Each in Records {
		Out.push_str(&Render_JSON(Each));

		Out.push('\n');
	}

	Out
}

/// Parse canonical JSON lines produced by `Render_Trace`.
pub fn Parse_Trace(Text: &str) -> Result<Vec<Record>, String> {

	let mut Out: Vec<Record> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() || !Trimmed.starts_with('{') {
			continue;
		}

		let Record: Record =
			serde_json::from_str(Trimmed).map_err(|Cause| {
				format!("stage trace line {}: {Cause}", Index + 1)
			})?;

		Out.push(Record);
	}

	Ok(Out)
}

/// Write one structured stage trace atomically through the shared file owner.
pub fn Write_Trace(
	At: &std::path::Path,

	Records: &[Record],
) -> Result<(), String> {

	crate::File::WriteAtomic::Fn(At, &Render_Trace(Records))
}

/// Read one structured stage trace through the shared file owner.
pub fn Read_Trace(At: &std::path::Path) -> Result<Vec<Record>, String> {

	let Text = crate::File::Read::Fn(At)?;

	Parse_Trace(&Text)
}

#[cfg(test)]
mod Test {
	use std::sync::Mutex as Test_Mutex;

	use super::*;

	static TEST_LOCK: Test_Mutex<()> = Test_Mutex::new(());

	static CAPTURED: Test_Mutex<Vec<Record>> = Test_Mutex::new(Vec::new());

	fn Capture(Record: &Record) {
		match CAPTURED.lock() {
			Ok(mut Guard) => Guard.push(Record.clone()),

			Err(Poisoned) => Poisoned.into_inner().push(Record.clone()),
		}
	}

	fn Take_Captured() -> Vec<Record> {
		match CAPTURED.lock() {
			Ok(mut Guard) => std::mem::take(&mut *Guard),

			Err(Poisoned) => std::mem::take(&mut *Poisoned.into_inner()),
		}
	}

	#[test]
	fn Measure_Returns_Value_And_Monotonic_Wall() {
		let (Value, Measured) = Measure(|| 42usize);

		assert_eq!(Value, 42);

		assert!(Measured.End_Millis >= Measured.Start_Millis);
	}

	#[test]
	fn Measure_Child_Adds_Child_CPU_And_Prefers_Child_Peak() {
		let Child = crate::Platform::Process::Usage::Usage {
			CPU_Millis: Some(7),

			Peak_Memory_Bytes: Some(4096),
		};

		let (Value, Measured) = Measure_Child(|| (42usize, Child));

		assert_eq!(Value, 42);

		assert!(Measured.CPU_Millis.is_some_and(|Value| Value >= 7));

		assert_eq!(Measured.Peak_Memory_Bytes, Some(4096));

		let Unknown = crate::Platform::Process::Usage::Usage::default();

		let (Value, Measured) = Measure_Child(|| (7usize, Unknown));

		assert_eq!(Value, 7);

		assert_eq!(Measured.Peak_Memory_Bytes, Process_Usage().1);
	}

	#[test]
	fn Digest_Rows_Are_Order_Independent_And_Sensitive_To_Bytes() {
		let Left = crate::Certificate::DigestRow::From_Bytes(
			"a.txt", "File", b"alpha",
		);

		let Right =
			crate::Certificate::DigestRow::From_Bytes("b.txt", "File", b"beta");

		let First = Digest_Rows(&[Left.clone(), Right.clone()]);

		let Second = Digest_Rows(&[Right.clone(), Left.clone()]);

		assert_eq!(First, Second);

		let Changed = crate::Certificate::DigestRow::From_Bytes(
			"b.txt", "File", b"gamma",
		);

		assert_ne!(First, Digest_Rows(&[Left, Changed]));
	}

	#[test]
	fn Emit_Stores_Bounded_Ring_And_Forwards_To_Sink() {
		let _Guard = TEST_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

		Reset();

		Set_Sink(Some(Capture));

		let _ = Take_Captured();

		let Measured = Measured {
			Start_Millis: 10,

			End_Millis: 20,

			Wall_Millis: 10,

			CPU_Millis: Some(3),

			Peak_Memory_Bytes: Some(1024),
		};

		let Detail =
			Detail::New(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
				.With_Input(Digest_Text("input"))
				.With_Output(Digest_Text("output"))
				.With_Changed(true);

		let Emitted =
			Emit(Record::From("Test.Stage", "Test.Owner", Measured, Detail));

		assert_eq!(Emitted.Wall_Millis, 10);

		assert_eq!(Emitted.Cache, Cache_Status::Miss);

		assert_eq!(Emitted.Why_Rebuilt, Why_Rebuilt::Input_Changed);

		let Row = Emitted.Into_Container("stage/test");

		assert_eq!(Row.NoticeID, "stage/test");

		assert_eq!(Row.Body, Emitted);

		assert!(Row.Validate().is_ok());

		let Captured = Take_Captured();

		assert_eq!(Captured, vec![Emitted.clone()]);

		assert_eq!(Read(), vec![Emitted.clone()]);

		let JSON = Render_JSON(&Emitted);

		let Parsed: serde_json::Value =
			serde_json::from_str(&JSON).expect("stage JSON parses");

		assert_eq!(Parsed["Stage"].as_str(), Some(Emitted.Stage.as_str()));

		assert_eq!(Parsed["Cache"].as_str(), Some(Emitted.Cache.As_Str()));

		assert_eq!(
			Parsed["Why_Rebuilt"].as_str(),

			Some(Emitted.Why_Rebuilt.As_Str())
		);

		Set_Sink(None);

		Reset();
	}

	#[test]
	fn Map_Shared_Cache_Outcome_To_Stage_Status() {
		assert_eq!(
			Derivation(crate::Derivation::Cache::Computed, true),

			(Cache_Status::Miss, Why_Rebuilt::Output_Changed)
		);

		assert_eq!(
			Derivation(crate::Derivation::Cache::Memory, false),

			(Cache_Status::Hit, Why_Rebuilt::Current)
		);

		assert_eq!(
			Derivation(crate::Derivation::Cache::Persistent, true),

			(Cache_Status::Hit, Why_Rebuilt::Output_Changed)
		);
	}

	/// Contract law rows: digest-row order independence, stage row identity
	/// presence and closed status family.
	#[test]
	fn Emit_Held_Law_Rows_For_Stage_Row_And_Digest_Round_Trip() {
		let Left = crate::Certificate::DigestRow::From_Bytes(
			"a.txt", "File", b"alpha",
		);

		let Right =
			crate::Certificate::DigestRow::From_Bytes("b.txt", "File", b"beta");

		let Row = Record::From(
			"Test.Stage",

			"Test.Owner",

			Measured::default(),

			Detail::default(),
		)
		.Into_Container("stage/law");

		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Round_Trip(
			Digest_Rows(&[Left.clone(), Right.clone()]),

			Digest_Rows(&[Right, Left]),

			"digest rows are order independent",
		));

		Rows.push(Carrier::Verify_Present(
			Some(Row.NoticeID.clone()),

			String::from("stage/law"),

			"stage row keeps its canonical identity",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use std::{
	collections::VecDeque,
	sync::{Mutex, MutexGuard},
};

use serde::{Deserialize, Serialize};

#[path = "Stage/Cache.rs"]
pub mod Cache;

#[path = "Stage/Budget.rs"]
pub mod Budget;
