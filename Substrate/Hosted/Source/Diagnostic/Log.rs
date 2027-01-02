//! # Hosted::Diagnostic::Log: ergonomic structured logging over `Hosted::Diagnostic`
//!
//! ## Contract
//!
//! - `Event(Code, Message, Fields) -> Record` records one normalized event in
//!   the process-global `Hosted::Diagnostic` registry (severity from the code's
//!   registry row, bounded message and fields, ambient correlation, bounded
//!   counters and recent ring) and forwards the record to the installed sink.
//! - `Event_With_Correlation(Correlation, Code, Message, Fields) -> Record`
//!   records one event with explicit correlation IDs (session, run, request)
//!   merged over the ambient correlation and restores the ambient correlation
//!   before returning.
//! - `Trace(Code, Message, Fields) -> Record` composes and forwards one
//!   developer-trace record without touching registry counters or the recent
//!   ring, so verbose events never evict actionable recent records.
//! - `Set_Sink(Option<Sink>)` installs or removes the process-wide sink. The
//!   default sink writes `Render_Legacy` (or `Render_Text` for non-Mountain
//!   codes) to standard error in debug builds and stays silent in release
//!   builds. A sink panic is contained; a diagnostic call never panics.
//! - `Event_Default(Code, Fields) -> Record` and `Trace_Default(Code, Fields)`
//!   render the code's generated `MessageCatalog` default template and record
//!   it through `Event` / `Trace`.
//! - `Legacy_Tag(Code) -> Option<&'static str>` reads the generated
//!   `MessageCatalog` log projection: for a canonical `mountain.<tag>.<event>`
//!   code the tag is the second dotted segment. There is no second tag table.
//! - `Render_Legacy_Body(Record) -> String` renders `<severity>: <message>
//!   key=value...` (the body `dev_log!` prints after `[DEV:<TAG>]`);
//!   `Render_Legacy(Record) -> String` prepends `[DEV:<TAG>] `. `warn: ` and
//!   `error: ` are restored from the structured severity, so migrated messages
//!   stay clean in JSON while the legacy human line keeps its old prefix.
//! - `Diagnostic_Log!(Code, "format {}", Args...; "key" => Value, ...)` records
//!   a standard event through `Event` and returns its `Record`.
//! - `Diagnostic_Log_Correlated!(Correlation, Code, "format {}", Args...; "key"
//!   => Value, ...)` records a correlated event through
//!   `Event_With_Correlation`.
//! - `Diagnostic_Verbose!(Code, "format {}", Args...; "key" => Value, ...)`
//!   records a developer-trace event through `Trace` only when
//!   `debug_assertions` is on; otherwise it expands to `()` at compile time, so
//!   the code, format string and arguments are not compiled into a release
//!   build (the same profile gate as Mountain's `dev_log!`).
//! - `Read()` / `Reset()` delegate to the process-global registry snapshot and
//!   reset.
//!
//! ## Limits
//!
//! - Process-local only; no persistence, timers, stack capture or transport.
//! - `Trace` uses the default correlation because it deliberately does not lock
//!   the registry; use `Diagnostic_Log_Correlated!` for correlated events.
//! - `Legacy_Tag` is defined only for `mountain.*` codes; other Elements' codes
//!   return `None` and render through `Render_Text`.
//! - `Set_Sink` takes a plain function pointer; a host that needs captured
//!   state uses a `static` inside that function.
//! - The legacy renderer does not reproduce `dev_log!`'s `Trace=short` path
//!   aliasing or duplicate collapsing; Mountain's sink delegates the body to
//!   `dev_log!`, which owns that behavior.

/// Maximum characters kept in a verbose trace message.
const TRACE_MESSAGE_LIMIT: usize = super::MAXIMUM_DIAGNOSTIC_MESSAGE;

/// Process-wide sink invoked for every emitted diagnostic record.
pub type Sink = fn(&Record);

static SINK: Mutex<Option<Sink>> = Mutex::new(None);

fn Lock_Sink() -> MutexGuard<'static, Option<Sink>> {
	match SINK.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Install or remove the process-wide diagnostic sink.
pub fn Set_Sink(Sink: Option<Sink>) { *Lock_Sink() = Sink; }

/// Read the currently installed sink without changing it.
pub fn Current_Sink() -> Option<Sink> { *Lock_Sink() }

/// Forward one already-composed record to the installed sink (or the default
/// sink when none is installed). A panicking sink is contained.
pub fn Emit(Record: &Record) {
	let Sink = Current_Sink();

	let Outcome =
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			match Sink {
				Some(Function) => Function(Record),

				None => Default_Sink(Record),
			}
		}));

	let _ = Outcome;
}

/// Record one structured event in the process-global registry and emit it.
pub fn Event(Code: Code, Message: &str, Fields: &[(&str, &str)]) -> Record {
	let Record = super::Record(Code, Message, Fields);

	Emit(&Record);

	Record
}

/// Record one structured event whose message is the code's generated default
/// template filled from `Fields`.
pub fn Event_Default(Code: Code, Fields: &[(&str, &str)]) -> Record {
	let Message = Code.Render_Default(Fields);

	Event(Code, &Message, Fields)
}

/// Record one correlated structured event in the process-global registry and
/// emit it.
pub fn Event_With_Correlation(
	Correlation: Correlation,

	Code: Code,

	Message: &str,

	Fields: &[(&str, &str)],
) -> Record {
	let Record = super::With_Correlation(Correlation, |Registry| {
		Registry.Record(Code, Message, Fields)
	});

	Emit(&Record);

	Record
}

/// Compose and emit one developer-trace record without touching registry
/// counters or the recent ring.
pub fn Trace(Code: Code, Message: &str, Fields: &[(&str, &str)]) -> Record {
	let Record = Record {
		TimestampMillis: crate::Time::System_Clock::System_Clock::Wall_Millis_Now(),

		Severity: Code.Default_Severity(),

		Code,

		Message: super::Bound_Text(Message, TRACE_MESSAGE_LIMIT),

		Correlation: Correlation::default(),

		Fields: super::Normalize_Fields(Fields, Limits::default()),
	};

	Emit(&Record);

	Record
}

/// Compose and emit one developer-trace record whose message is the code's
/// generated default template filled from `Fields`.
pub fn Trace_Default(Code: Code, Fields: &[(&str, &str)]) -> Record {
	let Message = Code.Render_Default(Fields);

	Trace(Code, &Message, Fields)
}

/// Read a defensive snapshot of the process-global registry.
pub fn Read() -> super::Snapshot { super::Read() }

/// Clear the process-global registry.
pub fn Reset() { super::Reset() }

/// Derive the legacy `dev_log!` tag from the canonical code registry.
///
/// `mountain.<tag>.<event>` yields `Some("<tag>")`; every other code yields
/// `None`. The code string is the only authored mapping.
pub fn Legacy_Tag(Code: Code) -> Option<&'static str> {
	let Text = Code.As_Str();

	if !Text.starts_with("mountain.") {
		return None;
	}

	let Tag = Code.Log().Tag;

	if Tag.is_empty() { None } else { Some(Tag) }
}

/// Render the body `dev_log!` prints after `[DEV:<TAG>] `: the structured
/// severity prefix for warnings and errors, the message and the sorted fields.
pub fn Render_Legacy_Body(Record: &Record) -> String {
	let mut Out = String::new();

	match Record.Severity {
		Severity::Warn => Out.push_str("warn: "),

		Severity::Error => Out.push_str("error: "),

		_ => {},
	}

	Out.push_str(&Record.Message);

	for (Key, Value) in &Record.Fields {
		let Pair = format!("{}={}", Key, Value);

		// Migrated messages keep their original human-readable text, which
		// often already spells out the same `key=value` pairs. Do not repeat
		// them in the legacy line.
		if Record.Message.contains(&Pair) {
			continue;
		}

		Out.push(' ');

		Out.push_str(&Pair);
	}

	Out
}

/// Render one record in the legacy `[DEV:<TAG>] <body>` form.
pub fn Render_Legacy(Record: &Record) -> String {
	let Tag = Legacy_Tag(Record.Code).unwrap_or("diagnostic");

	format!("[DEV:{}] {}", Tag.to_uppercase(), Render_Legacy_Body(Record))
}

/// Default sink used until a host installs its own: debug builds write the
/// legacy line for Mountain codes and the text renderer for other codes;
/// release builds stay silent (the registry counters still record every event).
pub fn Default_Sink(Record: &Record) {
	if !cfg!(debug_assertions) {
		return;
	}

	let Line = match Legacy_Tag(Record.Code) {
		Some(_) => Render_Legacy(Record),

		None => super::Render_Text(Record),
	};

	let _ = crate::Stdio::Stderr::Fn(format_args!("{}\n", Line));
}

/// Sink that writes one canonical JSON record per line to standard error.
pub fn Sink_JSON(Record: &Record) {
	let _ = crate::Stdio::Stderr::Fn(format_args!(
		"{}\n",
		super::Render_JSON(Record)
	));
}

/// Sink that writes one human-readable `[SEVERITY] code "message" ...` line to
/// standard error.
pub fn Sink_Text(Record: &Record) {
	let _ = crate::Stdio::Stderr::Fn(format_args!(
		"{}\n",
		super::Render_Text(Record)
	));
}

/// Record a standard structured event.
///
/// ```ignore
/// Hosted::Diagnostic_Log!(
///     Hosted::Diagnostic::Code::MountainSkyEmitDeliveryFailed,
///     "[SkyEmit] fail channel={}",
///     Channel;
///     "channel" => Channel,
///     "error" => Error
/// );
/// ```
#[macro_export]
macro_rules! Diagnostic_Log {

	($Code:expr, $Message:literal $(, $Argument:expr)* ; $($Key:literal => $Value:expr),+ $(,)?) => {{
		let Fields = ::std::vec![
			$( ($Key, ::std::format!("{}", $Value)), )+
		];

		let Borrowed = Fields
			.iter()
			.map(|(Key, Value)| (*Key, Value.as_str()))
			.collect::<::std::vec::Vec<(&str, &str)>>();

		$crate::Diagnostic::Log::Event(
			$Code,

			&::std::format!($Message $(, $Argument)*),

			&Borrowed,
		)
	}};

	($Code:expr, $Message:literal $(, $Argument:expr)* $(,)?) => {{
		$crate::Diagnostic::Log::Event(
			$Code,

			&::std::format!($Message $(, $Argument)*),

			&[],
		)
	}};
}

/// Record a standard structured event with explicit correlation IDs.
#[macro_export]
macro_rules! Diagnostic_Log_Correlated {

	($Correlation:expr, $Code:expr, $Message:literal $(, $Argument:expr)* ; $($Key:literal => $Value:expr),+ $(,)?) => {{
		let Fields = ::std::vec![
			$( ($Key, ::std::format!("{}", $Value)), )+
		];

		let Borrowed = Fields
			.iter()
			.map(|(Key, Value)| (*Key, Value.as_str()))
			.collect::<::std::vec::Vec<(&str, &str)>>();

		$crate::Diagnostic::Log::Event_With_Correlation(
			$Correlation,

			$Code,

			&::std::format!($Message $(, $Argument)*),

			&Borrowed,
		)
	}};

	($Correlation:expr, $Code:expr, $Message:literal $(, $Argument:expr)* $(,)?) => {{
		$crate::Diagnostic::Log::Event_With_Correlation(
			$Correlation,

			$Code,

			&::std::format!($Message $(, $Argument)*),

			&[],
		)
	}};
}

/// Record a developer-trace event only when `debug_assertions` is on; in a
/// release build the whole invocation expands to `()`.
#[cfg(debug_assertions)]
#[macro_export]
macro_rules! Diagnostic_Verbose {

	($Code:expr, $Message:literal $(, $Argument:expr)* ; $($Key:literal => $Value:expr),+ $(,)?) => {{
		let Fields = ::std::vec![
			$( ($Key, ::std::format!("{}", $Value)), )+
		];

		let Borrowed = Fields
			.iter()
			.map(|(Key, Value)| (*Key, Value.as_str()))
			.collect::<::std::vec::Vec<(&str, &str)>>();

		$crate::Diagnostic::Log::Trace(
			$Code,

			&::std::format!($Message $(, $Argument)*),

			&Borrowed,
		)
	}};

	($Code:expr, $Message:literal $(, $Argument:expr)* $(,)?) => {{
		$crate::Diagnostic::Log::Trace(
			$Code,

			&::std::format!($Message $(, $Argument)*),

			&[],
		)
	}};
}

/// Release-build expansion of `Diagnostic_Verbose!`: no code, format string or
/// argument evaluation survives compilation.
#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! Diagnostic_Verbose {
	($($Argument:tt)*) => {
		()
	};
}

#[cfg(test)]
mod Test {
	use std::sync::Mutex as TestMutex;

	use super::*;

	static TEST_LOCK: TestMutex<()> = TestMutex::new(());

	static CAPTURED: TestMutex<Vec<Record>> = TestMutex::new(Vec::new());

	fn Capture(Record: &Record) {
		match CAPTURED.lock() {
			Ok(mut Guard) => Guard.push(Record.clone()),

			Err(Poisoned) => Poisoned.into_inner().push(Record.clone()),
		}
	}

	fn Panicking_Sink(_Record: &Record) {
		panic!("sink must be contained");
	}

	fn Take_Captured() -> Vec<Record> {
		match CAPTURED.lock() {
			Ok(mut Guard) => std::mem::take(&mut *Guard),

			Err(Poisoned) => std::mem::take(&mut *Poisoned.into_inner()),
		}
	}

	fn Begin() -> MutexGuard<'static, ()> {
		let Guard = match TEST_LOCK.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		Reset();

		Set_Sink(Some(Capture));

		let _ = Take_Captured();

		Guard
	}

	fn End() {
		Set_Sink(None);

		Reset();

		let _ = Take_Captured();
	}

	#[test]
	fn Derive_Legacy_Tag_From_Canonical_Code_Registry() {
		let _Guard = Begin();

		assert_eq!(Legacy_Tag(Code::MountainIPCDispatchFailed), Some("ipc"));

		assert_eq!(
			Legacy_Tag(Code::MountainLifecycleStartupFailed),
			Some("lifecycle")
		);

		assert_eq!(
			Legacy_Tag(Code::MountainLifecycleShutdownFailed),
			Some("lifecycle")
		);

		assert_eq!(
			Legacy_Tag(Code::MountainSkyEmitDeliveryFailed),
			Some("sky-emit")
		);

		assert_eq!(
			Legacy_Tag(Code::MountainCommandSaveDocumentWillSaveFailed),
			Some("commands")
		);

		assert_eq!(
			Legacy_Tag(Code::MountainLifecycleStartupTrace),
			Some("lifecycle")
		);

		assert_eq!(Legacy_Tag(Code::BridgeHandlerFailed), None);

		assert_eq!(Legacy_Tag(Code::MistRequestTimeout), None);

		let mut Seen: Vec<&'static str> = Vec::new();

		for &Entry in Code::All {
			if let Some(Tag) = Legacy_Tag(Entry) {
				assert!(Entry.As_Str().starts_with("mountain."));

				assert!(!Tag.is_empty());

				assert!(!Tag.contains('.'));

				if !Seen.contains(&Tag) {
					Seen.push(Tag);
				}
			} else {
				assert!(!Entry.As_Str().starts_with("mountain."));
			}
		}

		assert!(Seen.contains(&"sky-emit"));

		assert!(Seen.contains(&"commands"));

		assert!(Seen.contains(&"lifecycle"));

		End();
	}

	#[test]
	fn Record_Standard_Event_Fields_Counters_And_Sink() {
		let _Guard = Begin();

		let Record = Diagnostic_Log!(
			Code::MountainSkyEmitDeliveryFailed,

			"[SkyEmit] fail channel={}",

			"sky://statusbar/update";
			"channel" => "sky://statusbar/update",

			"bytes" => 42usize,

			"error" => "closed"
		);

		assert_eq!(Record.Code, Code::MountainSkyEmitDeliveryFailed);

		assert_eq!(Record.Severity, Severity::Warn);

		assert_eq!(
			Record.Message,
			"[SkyEmit] fail channel=sky://statusbar/update"
		);

		assert_eq!(
			Record.Fields,
			vec![
				("bytes".to_string(), "42".to_string()),
				("channel".to_string(), "sky://statusbar/update".to_string()),
				("error".to_string(), "closed".to_string()),
			]
		);

		let Snapshot = Read();

		assert_eq!(Snapshot.Total, 1);

		assert_eq!(
			Snapshot.Counters,
			vec![(Code::MountainSkyEmitDeliveryFailed, 1)]
		);

		assert_eq!(Snapshot.Recent.len(), 1);

		let Captured = Take_Captured();

		assert_eq!(Captured.len(), 1);

		assert_eq!(Captured[0], Record);

		let JSON = super::super::Render_JSON(&Record);

		let Parsed: serde_json::Value =
			serde_json::from_str(&JSON).expect("diagnostic JSON parses");

		assert_eq!(Parsed["severity"].as_str(), Some(Record.Severity.As_Str()));

		assert_eq!(Parsed["code"].as_str(), Some(Record.Code.As_Str()));

		assert_eq!(Parsed["fields"]["bytes"].as_str(), Some("42"));

		assert_eq!(
			Parsed["fields"]["channel"].as_str(),
			Some("sky://statusbar/update")
		);

		assert_eq!(Parsed["fields"]["error"].as_str(), Some("closed"));

		let Text = super::super::Render_Text(&Record);

		assert!(Text.starts_with(&format!(
			"[{}] {} ",
			Record.Severity.As_Str().to_ascii_uppercase(),
			Record.Code.As_Str()
		)));

		assert!(Text.contains("channel=\"sky://statusbar/update\""));

		Sink_JSON(&Record);

		Sink_Text(&Record);

		End();
	}

	#[test]
	fn Keep_Message_Only_When_Standard_Event_Has_No_Fields() {
		let _Guard = Begin();

		let Record = Diagnostic_Log!(
			Code::MountainIPCRequestFallback,
			"Mountain IPC request fell back after a renderer failure"
		);

		assert_eq!(Record.Severity, Severity::Warn);

		assert!(Record.Fields.is_empty());

		assert_eq!(Read().Total, 1);

		assert_eq!(Take_Captured().len(), 1);

		End();
	}

	#[test]
	fn Carry_Identifiers_And_Restore_Ambient_State() {
		let _Guard = Begin();

		let Record = Diagnostic_Log_Correlated!(
			Correlation {
				SessionID: Some("session-1".into()),
				RunID: Some("run-2".into()),
				RequestID: Some("request-3".into()),
			},

			Code::MountainNotebookCloseEffectFailed,

			"sky:notebook:closed effect failed: {}",

			"boom";
			"error" => "boom"
		);

		assert_eq!(Record.Correlation.SessionID.as_deref(), Some("session-1"));

		assert_eq!(Record.Correlation.RunID.as_deref(), Some("run-2"));

		assert_eq!(Record.Correlation.RequestID.as_deref(), Some("request-3"));

		assert_eq!(Record.Severity, Severity::Warn);

		let Uncorrelated =
			Diagnostic_Log!(Code::MountainNotebookCloseEffectFailed, "after");

		assert_eq!(Uncorrelated.Correlation, Correlation::default());

		let Snapshot = Read();

		assert_eq!(Snapshot.Total, 2);

		assert_eq!(
			Snapshot.Counters,
			vec![(Code::MountainNotebookCloseEffectFailed, 2)]
		);

		let Captured = Take_Captured();

		assert_eq!(Captured.len(), 2);

		assert_eq!(
			Captured[0].Correlation.RequestID.as_deref(),
			Some("request-3")
		);

		assert_eq!(Captured[1].Correlation.RequestID, None);

		End();
	}

	#[test]
	fn Render_Legacy_With_Prefix_Tag_And_Sorted_Fields() {
		let _Guard = Begin();

		let Record = Diagnostic_Log!(
			Code::MountainCommandSaveDocumentWillSaveFailed,

			"[Save Document] document.willSave timed out after 1500 ms";
			"command" => "workspace.save",

			"stage" => "document.willSave",

			"timeoutMs" => 1500usize
		);

		let Prefix = format!(
			"[DEV:{}] warn:",
			Legacy_Tag(Code::MountainCommandSaveDocumentWillSaveFailed)
				.expect("commands tag")
				.to_ascii_uppercase()
		);

		let Rendered = Render_Legacy(&Record);

		assert!(
			Rendered.starts_with(&Prefix),
			"legacy prefix derives from the canonical tag: {Rendered}"
		);

		assert!(Rendered.contains(
			"command=workspace.save stage=document.willSave timeoutMs=1500"
		));

		assert!(!super::super::Render_JSON(&Record).contains("warn: "));

		let Error = super::super::Record(
			Code::MountainCommandTreeViewRevealFailed,
			"Failed to reveal tree item in view 'x': boom",
			&[],
		);

		assert!(Render_Legacy(&Error).contains("error:"));

		assert!(Render_Legacy(&Error).contains(&Error.Message));

		let Info = super::super::Record(
			Code::MountainLifecycleWindShimsSkipped,
			"[Route] Wind shims SKIPPED",
			&[],
		);

		assert!(Render_Legacy(&Info).starts_with("[DEV:"));

		assert!(Render_Legacy(&Info).contains(&Info.Message));

		assert_eq!(Render_Legacy_Body(&Info), "[Route] Wind shims SKIPPED");

		let Contained = super::super::Record(
			Code::MountainSkyEmitDeliveryFailed,
			"[SkyEmit] fail target=main channel=sky://output/create error=closed",
			&[
				("channel", "sky://output/create"),
				("error", "closed"),
				("target", "main"),
			],
		);

		assert!(Render_Legacy(&Contained).starts_with("[DEV:SKY-EMIT] warn:"));

		assert!(Render_Legacy(&Contained).contains(&Contained.Message));

		End();
	}

	#[cfg(debug_assertions)]
	#[test]
	fn Keep_Verbose_Trace_Out_Of_Counters_And_Recent_Ring() {
		let _Guard = Begin();

		Diagnostic_Log!(
			Code::MountainSkyEmitDeliveryFailed,
			"actionable failure"
		);

		let Trace = Diagnostic_Verbose!(
			Code::MountainSkyEmitDelivered,

			"[SkyEmit] ok channel={} bytes={}",

			"sky://output/append",

			7usize;
			"bytes" => 7usize,

			"channel" => "sky://output/append"
		);

		assert_eq!(Trace.Severity, Severity::Debug);

		assert_eq!(Trace.Code, Code::MountainSkyEmitDelivered);

		assert_eq!(
			Trace.Message,
			"[SkyEmit] ok channel=sky://output/append bytes=7"
		);

		assert_eq!(Trace.Fields.len(), 2);

		let Snapshot = Read();

		assert_eq!(Snapshot.Total, 1);

		assert_eq!(Snapshot.Recent.len(), 1);

		assert_eq!(
			Snapshot.Recent[0].Code,
			Code::MountainSkyEmitDeliveryFailed
		);

		let Captured = Take_Captured();

		assert_eq!(Captured.len(), 2);

		assert_eq!(Captured[0].Code, Code::MountainSkyEmitDeliveryFailed);

		assert_eq!(Captured[1].Code, Code::MountainSkyEmitDelivered);

		assert!(Render_Legacy(&Trace).starts_with("[DEV:SKY-EMIT]"));

		assert!(Render_Legacy(&Trace).contains(&Trace.Message));

		End();
	}

	#[test]
	fn Contain_Panicking_Sink_And_Replace_Sink() {
		let _Guard = Begin();

		Set_Sink(Some(Panicking_Sink));

		let Record = Diagnostic_Log!(
			Code::MountainChannelFrameEmitFailed,
			"frame failed"
		);

		assert_eq!(Record.Code, Code::MountainChannelFrameEmitFailed);

		assert_eq!(Read().Total, 1);

		assert_eq!(Take_Captured().len(), 0);

		Set_Sink(Some(Capture));

		Diagnostic_Log!(
			Code::MountainChannelFrameEmitFailed,
			"frame failed again"
		);

		assert_eq!(Take_Captured().len(), 1);

		Set_Sink(None);

		assert!(Current_Sink().is_none());

		End();
	}

	#[test]
	fn Bound_Long_Field_Values_And_Message() {
		let _Guard = Begin();

		let Long = "x".repeat(600);

		let Many: Vec<(String, String)> = (0..24)
			.map(|Index| {
				(format!("key{:02}", Index), format!("value{}", Index))
			})
			.collect();

		let Borrowed: Vec<(&str, &str)> = Many
			.iter()
			.map(|(Key, Value)| (Key.as_ref(), Value.as_ref()))
			.collect();

		let Record =
			Event(Code::MountainSkyEmitDeliveryFailed, &Long, &Borrowed);

		assert_eq!(
			Record.Message.chars().count(),
			super::super::MAXIMUM_DIAGNOSTIC_MESSAGE
		);

		assert_eq!(Record.Fields.len(), super::super::MAXIMUM_DIAGNOSTIC_FIELD);

		let LongField = Event(
			Code::MountainSkyEmitDeliveryFailed,
			"short",
			&[("error", Long.as_str())],
		);

		assert_eq!(
			LongField.Fields[0].1.chars().count(),
			super::super::MAXIMUM_DIAGNOSTIC_FIELD_TEXT
		);

		End();
	}

	#[cfg(debug_assertions)]
	#[test]
	fn Record_Verbose_Macro_When_Debug_Assertions_Are_On() {
		let _Guard = Begin();

		let Record = Diagnostic_Verbose!(Code::MountainLifecycleStartupTrace, "step {}", "one"; "step" => "one");

		assert_eq!(Record.Message, "step one");

		assert_eq!(Take_Captured().len(), 1);

		assert_eq!(Read().Total, 0);

		End();
	}

	#[cfg(not(debug_assertions))]
	#[test]
	fn Remove_Verbose_Macro_Without_Debug_Assertions() {
		let _Guard = Begin();

		let Outcome = Diagnostic_Verbose!(
			Code::MountainLifecycleStartupTrace,

			"step {}",

			"must not be evaluated";
			"step" => "must not be evaluated"
		);

		assert_eq!(Outcome, ());

		assert_eq!(Take_Captured().len(), 0);

		assert_eq!(Read().Total, 0);

		Diagnostic_Log!(
			Code::MountainChannelFrameEmitFailed,
			"standard still records"
		);

		assert_eq!(Read().Total, 1);

		assert_eq!(Take_Captured().len(), 1);

		End();
	}

	#[test]
	fn Derive_Default_Event_And_Trace_Messages_From_Message_Catalog() {
		let _Guard = Begin();

		let Event = Event_Default(
			Code::MistMalformedReplySuppressed,
			&[("Suppressed", "3")],
		);

		assert_eq!(
			Event.Message,
			super::super::MessageCatalog::Render(
				Code::MistMalformedReplySuppressed.As_Str(),
				&[("Suppressed", "3")]
			)
		);

		assert_eq!(Event.Code, Code::MistMalformedReplySuppressed);

		let Trace = Trace_Default(
			Code::MountainLifecycleStartupTrace,
			&[("step", "one")],
		);

		assert_eq!(
			Trace.Message,
			super::super::MessageCatalog::Render(
				Code::MountainLifecycleStartupTrace.As_Str(),
				&[("step", "one")]
			)
		);

		assert_eq!(Read().Total, 1);

		End();
	}
}

use std::sync::{Mutex, MutexGuard};

use super::{Code, Correlation, Limits, Record, Severity};
