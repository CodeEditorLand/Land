//! # ConsoleViewer: live web view of the Console telemetry pipe
//!
//! ## Contract
//!
//! - `POST /v1/traces` and `POST /v1/logs`: parse OTLP JSON into a
//!   process-global `Hub` (`BBTreeMap<String, Session>` keyed by trace id, or
//!   `"no-trace"` when absent) and notify `live!` subscribers; return `"ok"`.
//! - `GET /`: `home` renders the page server-side and pushes updates through
//!   Topcoat's `live!` runtime; no hand-written client behaviour.
//! - `MUST` keep all state in memory; `MUST NOT` read from disk.
//! - Refuses a body that is not JSON by printing the reason and byte prefix to
//!   standard error and still returning `"ok"` (mechanism: `match` on
//!   `serde_json::from_slice`).
//!
//! ## Limits
//!
//! - No authentication, no persistence, and no eviction of `Hub.Sessions`.
//! - Product dependency: this crate lives under `TelemetryStack/` and is built
//!   only for the internal compose stack.
//! - Classification: `SpanRow`, `LogRow` and `Session` are external OTLP wire
//!   rows kept as body payloads; the canonical Carrier schema binds them as
//!   `SpanRecordKind`/`SpanRecordRow`, `LogRecordKind`/`LogRecordRow` and
//!   `TelemetrySessionKind`/`TelemetrySessionRow` Container rows. `Hub` is the
//!   operational process-global store and notifier, not a Container row.
//!
//! Because: the Console emits one span and one log record per command, so
//! watching them arrive shows each prompted command and its trace without a
//! terminal or an external dashboard.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "CLI/Viewer.rs"]
mod CLI;

/// One span row extracted from an OTLP trace payload.
#[derive(Clone, Default)]
pub struct SpanRow {
	/// Span name.
	Name: String,

	/// Emitting service name.
	Service: String,

	/// Trace id.
	Trace: String,

	/// Span id.
	Span: String,

	/// Parent span id, or empty for a root span.
	Parent: String,

	/// Start time in Unix nanoseconds.
	Start: u64,

	/// End time in Unix nanoseconds.
	End: u64,

	/// OTLP status code.
	Status: u64,

	/// Error attribute value, when present.
	Error: Option<String>,

	/// Key/value span attributes.
	Attributes: Vec<(String, String)>,
}

/// One log record extracted from an OTLP log payload.
#[derive(Clone, Default)]
pub struct LogRow {
	/// Emitting service name.
	Service: String,

	/// Log body text.
	Body: String,

	/// Severity text (e.g., `"ERROR"`, `"INFO"`).
	Severity: String,

	/// Record time in Unix nanoseconds.
	Time: u64,

	/// Trace id.
	Trace: String,

	/// Span id.
	Span: String,

	/// Key/value log attributes.
	Attributes: Vec<(String, String)>,
}

/// All spans and logs observed for one trace id.
#[derive(Clone, Default)]
pub struct Session {
	/// Trace id, or `"no-trace"` when the records carried none.
	Trace: String,

	/// Emitting service name.
	Service: String,

	/// Spans recorded for the trace.
	Spans: Vec<SpanRow>,

	/// Logs recorded for the trace.
	Logs: Vec<LogRow>,

	/// The `repl.session` root span, when seen.
	Root: Option<SpanRow>,

	/// Earliest observed timestamp in Unix nanoseconds.
	Start: u64,

	/// Latest observed timestamp in Unix nanoseconds.
	End: u64,
}

/// Process-global telemetry store and change notifier.
struct Hub {
	/// Sessions keyed by trace id, or `"no-trace"`.
	Sessions: BBTreeMap<String, Session>,

	/// Broadcast channel notified after each ingest.
	Notify: broadcast::Sender<()>,
}

// Kind subject for one OTLP span wire row.
Carrier::Define_Container_Kind!(
	SpanRecordKind,
	"ConsoleViewerSpanRecord",
	SpanRow,
	Columns = [
		"Name",
		"Service",
		"Trace",
		"Span",
		"Parent",
		"Start",
		"End",
		"Status",
		"Error",
		"Attributes"
	]
);

/// Canonical Container row for one OTLP span wire row.
#[allow(dead_code)]
pub type SpanRecordRow = Carrier::Container<SpanRecordKind>;

// Kind subject for one OTLP log wire row.
Carrier::Define_Container_Kind!(
	LogRecordKind,

	"ConsoleViewerLogRecord",

	LogRow,

	Columns =
		["Service", "Body", "Severity", "Time", "Trace", "Span", "Attributes"]
);

/// Canonical Container row for one OTLP log wire row.
#[allow(dead_code)]
pub type LogRecordRow = Carrier::Container<LogRecordKind>;

// Kind subject for one telemetry session wire row.
Carrier::Define_Container_Kind!(
	TelemetrySessionKind,

	"ConsoleViewerTelemetrySession",

	Session,

	Columns = ["Trace", "Service", "Spans", "Logs", "Root", "Start", "End"]
);

/// Canonical Container row for one telemetry session wire row.
#[allow(dead_code)]
pub type TelemetrySessionRow = Carrier::Container<TelemetrySessionKind>;

/// Wraps one OTLP span wire row as a canonical Container row.
#[allow(dead_code)]
fn Span_Record(Row: SpanRow) -> SpanRecordRow {

	SpanRecordRow::From_Body(Row.Trace.clone(), Row)
}

/// Wraps one OTLP log wire row as a canonical Container row.
#[allow(dead_code)]
fn Log_Record(Row: LogRow) -> LogRecordRow {

	LogRecordRow::From_Body(Row.Trace.clone(), Row)
}

/// Wraps one telemetry session wire row as a canonical Container row.
#[allow(dead_code)]
fn Telemetry_Session(Row: Session) -> TelemetrySessionRow {

	TelemetrySessionRow::From_Body(Row.Trace.clone(), Row)
}

/// Process-global telemetry hub, initialised on first use.
static HUB: OnceLock<Hub> = OnceLock::new();

/// Returns the process-global hub, creating it on first use.
fn Shared() -> &'static Hub {

	HUB.get_or_init(|| {
		let (Notify, _) = broadcast::channel(64);

		Hub { Notify, Sessions: BBTreeMap::new() }
	})
}

/// Formats one OTLP `AnyValue`, including scalar, array and key/value-list
/// variants, as display text.
fn Any_Value(Value: &Value) -> String {

	if let Some(Text) = Value["stringValue"].as_str() {
		return Text.to_string();
	}

	if let Some(Integer) = Value["intValue"].as_i64() {
		return Integer.to_string();
	}

	if let Some(Integer) = Value["intValue"].as_str() {
		return Integer.to_string();
	}

	if let Some(Number) = Value["doubleValue"].as_f64() {
		return Number.to_string();
	}

	if let Some(Boolean) = Value["boolValue"].as_bool() {
		return Boolean.to_string();
	}

	if let Some(Bytes) = Value["bytesValue"].as_str() {
		return Bytes.to_string();
	}

	if let Some(Items) = Value["arrayValue"]["values"].as_array() {
		return format!(
			"[{}]",

			Items.iter().map(Any_Value).collect::<Vec<_>>().join(", ")
		);
	}

	if let Some(Items) = Value["kvlistValue"]["values"].as_array() {
		let Pairs: Vec<String> = Items
			.iter()
			.filter_map(|Item| {
				let Key = Item["key"].as_str()?;

				Some(format!("{}={}", Key, Any_Value(&Item["value"])))
			})
			.collect();

		return format!("{{{}}}", Pairs.join(", "));
	}

	if let Some(Text) = Value.as_str() {
		return Text.to_string();
	}

	match Value.is_null() {
		true => String::new(),

		false => Value.to_string(),
	}
}

/// Extracts OTLP attribute key/value pairs from a JSON attribute list,
/// dropping entries with an empty key.
fn Attrs(List: &Value) -> Vec<(String, String)> {

	let mut Out = Vec::new();

	if let Some(Items) = List.as_array() {
		for Item in Items {
			let Key = Item["key"].as_str().unwrap_or("");

			if !Key.is_empty() {
				Out.push((Key.to_string(), Any_Value(&Item["value"])));
			}
		}
	}

	Out
}

/// Looks up the first attribute value for `Name`.
fn Attr(Row: &[(String, String)], Name: &str) -> Option<String> {

	Row.iter().find(|(Key, _)| Key == Name).map(|(_, Value)| Value.clone())
}

/// Returns the first non-false error attribute, or `None` when the span
/// carries no error.
fn Error_Value(Row: &[(String, String)]) -> Option<String> {

	Attr(Row, "error")
		.or_else(|| Attr(Row, "repl.error"))
		.filter(|Value| !Value.is_empty() && Value != "false" && Value != "0")
}

/// Reads `service.name` from a resource's attributes, defaulting to
/// `"unknown"`.
fn Service(Resource: &Value) -> String {

	Attrs(&Resource["attributes"])
		.into_iter()
		.find(|(Key, _)| Key == "service.name")
		.map(|(_, Value)| Value)
		.unwrap_or_else(|| String::from("unknown"))
}

/// Parses a nanosecond timestamp given as a string or number, defaulting to
/// `0`.
fn Nano(Value: &Value) -> u64 {

	Value
		.as_str()
		.and_then(|Each| Each.parse::<u64>().ok())
		.or_else(|| Value.as_u64())
		.unwrap_or(0)
}

/// Folds OTLP log records into the shared sessions and wakes live viewers.
fn Ingest_Logs(Parsed: &Value) {

	let Hub = Shared();

	if let Some(Resources) = Parsed["resourceLogs"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeLogs"].as_array() {
				for Scope in Scopes {
					if let Some(Records) = Scope["logRecords"].as_array() {
						for Record in Records {
							let Trace = Record["traceId"]
								.as_str()
								.unwrap_or("")
								.to_string();

							let Key = match Trace.is_empty() {
								true => String::from("no-trace"),

								false => Trace.clone(),
							};

							let _ = Hub.Sessions.update_or_insert(
								Key,

								Session::default(),

								|_, Entry, _| {
									if Entry.Service.is_empty() {
										Entry.Service = Name.clone();
									}

									let Time = Nano(&Record["timeUnixNano"]);

									if Entry.Start == 0 || Time < Entry.Start {
										Entry.Start = Time;
									}

									if Time > Entry.End {
										Entry.End = Time;
									}

									Entry.Logs.push(LogRow {
										Attributes: Attrs(
											&Record["attributes"],
										),

										Body: Any_Value(&Record["body"]),

										Service: Name.clone(),

										Severity: Record["severityText"]
											.as_str()
											.unwrap_or("INFO")
											.to_string(),

										Span: Record["spanId"]
											.as_str()
											.unwrap_or("")
											.to_string(),

										Time,

										Trace,
									});
								},
							);
						}
					}
				}
			}
		}
	}

	let _ = Hub.Notify.send(());
}

/// Folds OTLP spans into the shared sessions, records `repl.session` as the
/// root, and wakes live viewers.
fn Ingest_Spans(Parsed: &Value) {

	let Hub = Shared();

	if let Some(Resources) = Parsed["resourceSpans"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeSpans"].as_array() {
				for Scope in Scopes {
					if let Some(Spans) = Scope["spans"].as_array() {
						for Span in Spans {
							let Trace = Span["traceId"]
								.as_str()
								.unwrap_or("")
								.to_string();

							let Attributes = Attrs(&Span["attributes"]);

							let Error = Error_Value(&Attributes);

							let Start = Nano(&Span["startTimeUnixNano"]);

							let End = Nano(&Span["endTimeUnixNano"]);

							let Row = SpanRow {
								Attributes: Attributes.clone(),

								End,

								Error: Error.clone(),

								Name: Span["name"]
									.as_str()
									.unwrap_or("span")
									.to_string(),

								Parent: Span["parentSpanId"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Service: Name.clone(),

								Span: Span["spanId"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Start,

								Status: Span["status"]["code"]
									.as_u64()
									.unwrap_or(0),

								Trace: Trace.clone(),
							};

							let _ = Hub.Sessions.update_or_insert(
								match Trace.is_empty() {
									true => String::from("no-trace"),

									false => Trace.clone(),
								},

								Session::default(),

								|_, Entry, _| {
									if Entry.Service.is_empty() {
										Entry.Service = Name.clone();
									}

									if Entry.Start == 0 || Start < Entry.Start {
										Entry.Start = Start;
									}

									if End > Entry.End {
										Entry.End = End;
									}

									if Row.Name == "repl.session" {
										Entry.Root = Some(Row.clone());
									}

									Entry.Spans.push(Row);
								},
							);
						}
					}
				}
			}
		}
	}

	let _ = Hub.Notify.send(());
}

/// One Console command rendered from a log record.
struct CommandRow {

	/// Record time in Unix nanoseconds.
	Time: u64,

	/// Command name.
	Command: String,

	/// Command arguments.
	Args: String,

	/// Outcome text (e.g., `"ok"`, `"error"`).
	Outcome: String,

	/// Duration in milliseconds, when reported.
	Duration: String,

	/// Error text, when reported.
	Error: String,

	/// Original log body.
	Body: String,
}

/// Extracts command rows from a session's logs, sorted by time.
fn Commands(Session: &Session) -> Vec<CommandRow> {

	let mut Out = Vec::new();

	for Log in &Session.Logs {
		let Command = Attr(&Log.Attributes, "repl.command");

		if Command.is_none() && !Log.Body.starts_with("repl ") {
			continue;
		}

		Out.push(CommandRow {
			Args: Attr(&Log.Attributes, "repl.args").unwrap_or_default(),

			Body: Log.Body.clone(),

			Command: Command.unwrap_or_else(|| {
				Log.Body.split_whitespace().nth(1).unwrap_or("repl").to_string()
			}),

			Duration: Attr(&Log.Attributes, "repl.duration_ms")
				.unwrap_or_default(),

			Error: Attr(&Log.Attributes, "repl.error").unwrap_or_default(),

			Outcome: Attr(&Log.Attributes, "repl.outcome").unwrap_or_else(
				|| {
					match Log.Severity == "ERROR" {
						true => String::from("error"),

						false => String::from("ok"),
					}
				},
			),

			Time: Log.Time,
		});
	}

	Out.sort_by_key(|Each| Each.Time);

	Out
}

/// Whether any span or log in the session reports an error.
fn Is_Error(Session: &Session) -> bool {

	Session.Spans.iter().any(|Each| Each.Error.is_some() || Each.Status == 2)

		|| Session.Logs.iter().any(|Each| Each.Severity == "ERROR")
}

/// Formats nanoseconds as `HH:MM:SS` within a day.
fn Clock(Nanos: u64) -> String {

	let Seconds = (Nanos / 1_000_000_000) % 86_400;

	format!(
		"{:02}:{:02}:{:02}",

		Seconds / 3600,

		(Seconds % 3600) / 60,

		Seconds % 60
	)
}

/// Formats the saturated span from `Start` to `End` in milliseconds.
fn Millis(Start: u64, End: u64) -> String {

	format!("{:.2} ms", End.saturating_sub(Start) as f64 / 1_000_000.0)
}

/// Whether a session matches a case-insensitive filter over its trace id,
/// service, span names and attributes, and log bodies and attributes.
fn Matches(Session: &Session, Filter: &str) -> bool {

	if Filter.is_empty() {
		return true;
	}

	let Needle = Filter.to_lowercase();

	let mut Haystack = format!("{} {}", Session.Trace, Session.Service);

	for Span in &Session.Spans {
		Haystack.push(' ');

		Haystack.push_str(&Span.Name);

		Haystack.push(' ');

		Haystack.push_str(&Span.Service);

		for (_, Value) in &Span.Attributes {
			Haystack.push(' ');

			Haystack.push_str(Value);
		}
	}

	for Log in &Session.Logs {
		Haystack.push(' ');

		Haystack.push_str(&Log.Body);

		Haystack.push(' ');

		Haystack.push_str(&Log.Service);

		for (_, Value) in &Log.Attributes {
			Haystack.push(' ');

			Haystack.push_str(Value);
		}
	}

	Haystack.to_lowercase().contains(&Needle)
}

/// Percent-encodes one query-string value.
fn Query_Value(Value: &str) -> String {

	let mut Out = String::new();

	for Byte in Value.bytes() {
		match Byte.is_ascii_alphanumeric()

			|| matches!(Byte, b'-' | b'_' | b'.' | b'~')

		{
			true => Out.push(char::from(Byte)),

			false => Out.push_str(&format!("%{:02X}", Byte)),
		}
	}

	Out
}

/// Builds a session link that preserves the active filter.
fn Session_Href(Trace: &str, Filter: &str) -> String {

	format!("/?session={}&filter={}", Query_Value(Trace), Query_Value(Filter))
}

/// Tailwind configuration injected into the page.
const TAILWIND: &str = include_str!("Tailwind.js");

/// Minimal page CSS for Material Symbols icons and hidden elements.
const CSS: &str = include_str!("Style.css");

/// Computes the nesting depth of a span within its session.
fn Span_Depth(Session: &Session, Row: &SpanRow) -> usize {

	let mut Depth = 0usize;

	let mut Parent = Row.Parent.clone();

	while !Parent.is_empty() && Depth < 8 {
		match Session.Spans.iter().find(|Each| Each.Span == Parent) {
			Some(Found) => {
				Depth += 1;

				Parent = Found.Parent.clone();
			},

			None => break,
		}
	}

	Depth
}

/// One row in the live command stream.
struct StreamEntry {

	/// Whether the command failed.
	Error: bool,

	/// Session link including the current filter.
	Href: String,

	/// Formatted command time.
	Time: String,

	/// Short trace id.
	Short: String,

	/// Command name.
	Command: String,

	/// Command arguments.
	Args: String,

	/// Outcome and duration label.
	Timing: String,

	/// Whether the inline error line is shown.
	ShowError: bool,

	/// Inline error text.
	ErrorText: String,
}

/// One command row inside a session plate.
struct CardCommand {

	/// Whether the command failed.
	Error: bool,

	/// Command name.
	Command: String,

	/// Command arguments.
	Args: String,

	/// Outcome and duration label.
	Timing: String,

	/// Whether the inline error line is shown.
	ShowError: bool,

	/// Inline error text.
	ErrorText: String,
}

/// One session plate in the specimen grid.
struct SessionCard {

	/// Uppercased emitting service.
	Service: String,

	/// Plate letter.
	Plate: &'static str,

	/// Zero-padded one-based plate index.
	IndexLabel: String,

	/// Session link including the current filter.
	Href: String,

	/// Whether this is the selected session.
	Active: bool,

	/// Whether the session has no commands.
	Empty: bool,

	/// Commands shown on the plate.
	Commands: Vec<CardCommand>,

	/// Uppercased short trace id.
	ShortUpper: String,

	/// Whether the session reports an error.
	Error: bool,

	/// Status text shown beside the plate number.
	StatusLabel: &'static str,

	/// Total command count.
	CommandCount: usize,

	/// Total span count.
	SpanCount: usize,

	/// Formatted session start time.
	StartLabel: String,

	/// Formatted session duration.
	DurationLabel: String,
}

/// One command row in the selected-session table.
struct CommandDetail {

	/// Whether the command failed.
	Error: bool,

	/// Formatted command time.
	Time: String,

	/// Command name.
	Command: String,

	/// Command arguments.
	Args: String,

	/// Outcome text.
	Outcome: String,

	/// Formatted duration cell.
	Duration: String,

	/// Error or body text.
	ErrorText: String,
}

/// One log row in the selected-session table.
struct LogDetail {

	/// Whether the log is an error.
	Error: bool,

	/// Formatted log time.
	Time: String,

	/// Severity text.
	Severity: String,

	/// Emitting service.
	Service: String,

	/// Log body.
	Body: String,
}

/// One span timeline row.
struct SpanBar {

	/// Whether the span failed.
	Error: bool,

	/// Span name.
	Name: String,

	/// Left padding in pixels for nesting depth.
	DepthPx: usize,

	/// Emitting service.
	Service: String,

	/// Tailwind class for the bar colour.
	BarClass: &'static str,

	/// Left offset percentage.
	Left: String,

	/// Width percentage.
	Width: String,

	/// Formatted span duration.
	Duration: String,

	/// Whether the error line is shown.
	ShowError: bool,

	/// Error text.
	ErrorText: String,
}

/// One span attribute row.
struct AttrRow {

	/// Attribute key.
	Key: String,

	/// Attribute value.
	Value: String,

	/// Whether the key names an error attribute.
	IsErrorKey: bool,
}

/// One span attribute disclosure.
struct SpanAttr {

	/// Span name.
	Name: String,

	/// Short span id.
	ShortSpan: String,

	/// Whether the span failed.
	Error: bool,

	/// Span attributes.
	Attrs: Vec<AttrRow>,
}

/// Precomputed view-model for the selected session.
struct SessionDetail {

	/// Uppercased trace id.
	TraceUpper: String,

	/// Uppercased service name.
	ServiceUpper: String,

	/// Whether a start time is shown.
	ShowStart: bool,

	/// Formatted start time.
	StartLabel: String,

	/// Whether a duration is shown.
	ShowDuration: bool,

	/// Uppercased duration label.
	DurationLabel: String,

	/// Whether a root span was seen.
	HasRoot: bool,

	/// Span count.
	SpanCount: usize,

	/// Log count.
	LogCount: usize,

	/// Command rows.
	Commands: Vec<CommandDetail>,

	/// Log rows.
	Logs: Vec<LogDetail>,

	/// Span timeline rows.
	Spans: Vec<SpanBar>,

	/// Span attribute disclosures.
	SpanAttrs: Vec<SpanAttr>,

	/// Uppercased upper bound of the span timeline.
	SpanEndLabel: String,
}

/// Renders the full console page body for the ordered sessions, current
/// selection and filter.
#[component]
async fn Render_Main(
	cx: &Cx,

	Ordered: Vec<Session>,

	Current: Option<Session>,

	Filter: String,
) -> Result<impl View> {

	let TotalSessions = Ordered.len();

	let mut TotalCommands = 0usize;

	let mut OkCount = 0usize;

	let mut ErrCount = 0usize;

	let mut TotalSpans = 0usize;

	let mut RootCount = 0usize;

	let mut TotalDuration = 0u64;

	let mut StoreSpans = 0usize;

	let mut RestSpans = 0usize;

	for Session in &Ordered {
		let Cmds = Commands(Session);

		TotalCommands += Cmds.len();

		for Command in &Cmds {
			match Command.Outcome == "error" {
				true => ErrCount += 1,

				false => OkCount += 1,
			}
		}

		TotalSpans += Session.Spans.len();

		for SpanRow in &Session.Spans {
			match SpanRow.Service.as_str() {
				"land-editor-store" => StoreSpans += 1,

				"land-editor-rest" => RestSpans += 1,

				_ => {},
			}
		}

		if Session.Root.is_some() {
			RootCount += 1;
		}

		TotalDuration = TotalDuration
			.saturating_add(Session.End.saturating_sub(Session.Start));
	}

	let MeanMs = match TotalSessions {
		0 => 0.0,

		_ => TotalDuration as f64 / TotalSessions as f64 / 1_000_000.0,
	};

	let ClockNow = Ordered
		.iter()
		.map(|Each| Each.End)
		.max()
		.map(Clock)
		.unwrap_or_else(|| String::from("--:--:--"));

	let mut Stream: Vec<(u64, String, CommandRow)> = Vec::new();

	for Session in &Ordered {
		for Command in Commands(Session) {
			Stream.push((Command.Time, Session.Trace.clone(), Command));
		}
	}

	Stream.sort_by_key(|(Time, ..)| std::cmp::Reverse(*Time));

	Stream.truncate(12);

	let StreamRows: Vec<StreamEntry> = Stream
		.into_iter()
		.map(|(Time, Trace, Command)| {
			let CommandError = Command.Outcome == "error";

			let Short: String = Trace.chars().take(8).collect();

			let Timing = match Command.Duration.is_empty() {
				true => {
					match CommandError {
						true => String::from("ERR"),

						false => String::from("OK"),
					}
				},

				false => {
					format!(
						"{} \\ {} ms",

						match CommandError {
							true => "ERR",

							false => "OK",
						},

						Command.Duration
					)
				},
			};

			StreamEntry {
				Error: CommandError,

				Href: Session_Href(&Trace, &Filter),

				Time: Clock(Time),

				Short,

				Command: Command.Command,

				Args: Command.Args,

				Timing,

				ShowError: CommandError && !Command.Error.is_empty(),

				ErrorText: Command.Error,
			}
		})
		.collect();

	let Cards: Vec<SessionCard> = Ordered
		.iter()
		.enumerate()
		.map(|(Index, Session)| {
			let Active = Current
				.as_ref()
				.map(|Each| Each.Trace == Session.Trace)
				.unwrap_or(false);

			let Error = Is_Error(Session);

			let Cmds = Commands(Session);

			let CommandsView: Vec<CardCommand> = Cmds
				.iter()
				.take(6)
				.map(|Command| {
					let CommandError = Command.Outcome == "error";

					let Timing = match Command.Duration.is_empty() {
						true => {
							match CommandError {
								true => String::from("ERR"),

								false => String::from("OK"),
							}
						},

						false => {
							format!(
								"{} \\ {} ms",

								match CommandError {
									true => "ERR",

									false => "OK",
								},

								Command.Duration
							)
						},
					};

					CardCommand {
						Error: CommandError,

						Command: Command.Command.clone(),

						Args: Command.Args.clone(),

						Timing,

						ShowError: CommandError && !Command.Error.is_empty(),

						ErrorText: Command.Error.clone(),
					}
				})
				.collect();

			SessionCard {
				Service: Session.Service.to_uppercase(),

				Plate: match Index % 4 {
					0 => "A",

					1 => "B",

					2 => "C",

					_ => "D",
				},

				IndexLabel: format!("{:02}", Index + 1),

				Href: Session_Href(&Session.Trace, &Filter),

				Active,

				Empty: Cmds.is_empty(),

				Commands: CommandsView,

				ShortUpper: Session
					.Trace
					.chars()
					.take(8)
					.collect::<String>()
					.to_uppercase(),

				Error,

				StatusLabel: match Error {
					true => "ERR",

					false => {
						match Active {
							true => "ACTIVE",

							false => "OK",
						}
					},
				},

				CommandCount: Cmds.len(),

				SpanCount: Session.Spans.len(),

				StartLabel: match Session.Start > 0 {
					true => Clock(Session.Start),

					false => String::from("--:--:--"),
				},

				DurationLabel: match Session.End > Session.Start {
					true => Millis(Session.Start, Session.End),

					false => String::from("0.00 ms"),
				},
			}
		})
		.collect();

	let Detail: Option<SessionDetail> = Current.as_ref().map(|Session| {
		let Cmds = Commands(Session);

		let CommandsView: Vec<CommandDetail> = Cmds
			.iter()
			.map(|Command| {
				let CommandError = Command.Outcome == "error";

				CommandDetail {
					Error: CommandError,

					Time: Clock(Command.Time),

					Command: Command.Command.clone(),

					Args: Command.Args.clone(),

					Outcome: Command.Outcome.clone(),

					Duration: match Command.Duration.is_empty() {
						true => String::new(),

						false => format!("{} ms", Command.Duration),
					},

					ErrorText: match Command.Error.is_empty() {
						true => Command.Body.clone(),

						false => Command.Error.clone(),
					},
				}
			})
			.collect();

		let mut Logs: Vec<&LogRow> = Session.Logs.iter().collect();

		Logs.sort_by_key(|Each| Each.Time);

		let LogViews: Vec<LogDetail> = Logs
			.iter()
			.map(|Log| {
				let LogError = Log.Severity == "ERROR";

				LogDetail {
					Error: LogError,

					Time: Clock(Log.Time),

					Severity: Log.Severity.clone(),

					Service: Log.Service.clone(),

					Body: Log.Body.clone(),
				}
			})
			.collect();

		let SpanBase =
			std::cmp::max(1, Session.End.saturating_sub(Session.Start)) as f64;

		let SpanBars: Vec<SpanBar> = Session
			.Spans
			.iter()
			.map(|SpanRow| {
				let SpanError = SpanRow.Error.is_some() || SpanRow.Status == 2;

				let Left = ((SpanRow.Start.saturating_sub(Session.Start)
					as f64)
					/ SpanBase
					* 100.0)
					.clamp(0.0, 99.8);

				let Width = ((SpanRow.End.saturating_sub(SpanRow.Start)
					as f64)
					/ SpanBase
					* 100.0)
					.clamp(0.2, 100.0 - Left);

				let Depth = Span_Depth(Session, SpanRow);

				SpanBar {
					Error: SpanError,

					Name: SpanRow.Name.clone(),

					DepthPx: Depth * 12,

					Service: SpanRow.Service.clone(),

					BarClass: match SpanError {
						true => "bg-light-on-surface",

						false => {
							match SpanRow.Service.as_str() {
								"land-editor-maintain" => "bg-light-outline",

								"land-editor-store" => {
									"bg-light-outline-variant"
								},

								_ => "bg-light-primary-container",
							}
						},
					},

					Left: format!("{:.2}", Left),

					Width: format!("{:.2}", Width),

					Duration: Millis(SpanRow.Start, SpanRow.End),

					ShowError: SpanRow.Error.is_some(),

					ErrorText: SpanRow.Error.clone().unwrap_or_default(),
				}
			})
			.collect();

		let SpanAttrs: Vec<SpanAttr> = Session
			.Spans
			.iter()
			.map(|SpanRow| {
				let SpanError = SpanRow.Error.is_some() || SpanRow.Status == 2;

				SpanAttr {
					Name: SpanRow.Name.clone(),

					ShortSpan: SpanRow.Span.chars().take(8).collect(),

					Error: SpanError,

					Attrs: SpanRow
						.Attributes
						.iter()
						.map(|(Key, Value)| {
							AttrRow {
								Key: Key.clone(),

								Value: Value.clone(),

								IsErrorKey: Key == "repl.error"
									|| Key == "error",
							}
						})
						.collect(),
				}
			})
			.collect();

		SessionDetail {
			TraceUpper: Session.Trace.to_uppercase(),

			ServiceUpper: Session.Service.to_uppercase(),

			ShowStart: Session.Start > 0,

			StartLabel: Clock(Session.Start),

			ShowDuration: Session.End > Session.Start,

			DurationLabel: Millis(Session.Start, Session.End).to_uppercase(),

			HasRoot: Session.Root.is_some(),

			SpanCount: Session.Spans.len(),

			LogCount: Session.Logs.len(),

			Commands: CommandsView,

			Logs: LogViews,

			Spans: SpanBars,

			SpanAttrs,

			SpanEndLabel: Millis(Session.Start, Session.End).to_uppercase(),
		}
	});

	let StreamEmpty = StreamRows.is_empty();

	let OrderedEmpty = Ordered.is_empty();

	Ok(view! {
		<div class="min-h-[1024px] flex flex-col bg-light-surface max-w-7xl mx-auto px-gutter-xl py-gutter-xl gap-gutter-xl">
			<section aria-label="Telemetry overview" class="grid grid-cols-2 lg:grid-cols-4 gap-gutter-xl py-gutter-sm">
				<div class="flex flex-col gap-gutter-xs">
					<span class="font-mono text-mono-sm text-light-on-surface-variant uppercase">"ACTIVE ConsoleS"</span>
					<span class="font-headline text-headline-lg text-light-on-surface tabular-nums">(format!("{:02}", TotalSessions))</span>
					<span class="font-mono text-mono-sm text-light-on-surface-variant">"LAND-Console ··················"</span>
				</div>
				<div class="flex flex-col gap-gutter-xs">
					<span class="font-mono text-mono-sm text-light-on-surface-variant uppercase">"COMMANDS EMITTED"</span>
					<span class="font-headline text-headline-lg text-light-on-surface tabular-nums">(TotalCommands)</span>
					<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">(format!("{:02} OK / {:02} ERR ·············", OkCount, ErrCount))</span>
				</div>
				<div class="flex flex-col gap-gutter-xs">
					<span class="font-mono text-mono-sm text-light-on-surface-variant uppercase">"SPANS CAPTURED"</span>
					<span class="font-headline text-headline-lg text-light-on-surface tabular-nums">(TotalSpans)</span>
					<span class="font-mono text-mono-sm text-light-on-surface-variant">(format!("ROOT {} \\ STORE {} \\ REST {} ·········", RootCount, StoreSpans, RestSpans))</span>
				</div>
				<div class="flex flex-col gap-gutter-xs">
					<span class="font-mono text-mono-sm text-light-on-surface-variant uppercase">"MEAN DURATION"</span>
					<span class="font-headline text-headline-lg text-light-on-surface tabular-nums">(format!("{:.2} MS", MeanMs))</span>
					<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">(format!("CLOCK {} ·············", ClockNow))</span>
				</div>
			</section>
			<section aria-label="Live Console stream" class="flex flex-col gap-gutter-sm">
				<div class="flex items-center justify-between">
					<h2 class="font-headline text-headline-md text-light-on-surface uppercase">"Live Console Stream"</h2>
					<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">"TAIL -F \\ " (TotalCommands) " COMMAND(S)"</span>
				</div>
				<div class="border-2 border-light-on-surface bg-light-surface p-gutter-lg flex flex-col gap-gutter-xs font-mono text-mono-md">
					if StreamEmpty {
						<div class="font-mono text-mono-sm text-light-on-surface-variant">"waiting for commands " <span class="text-light-on-surface">"▌"</span></div>
					}

					for Row in StreamRows {
						Stream_Row_View(Row: Row)
					}

				</div>
			</section>
			<section aria-label="Live Console terminals" class="flex flex-col gap-gutter-lg">
				<div class="flex items-center justify-between">
					<h2 class="font-headline text-headline-md text-light-on-surface uppercase">"Console Specimen Plates"</h2>
					<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">"INDEX 01-" (format!("{:02}", TotalSessions)) " / OTLP STREAM"</span>
				</div>
				<ol id="sessions" class="grid grid-cols-1 lg:grid-cols-2 gap-gutter-xl">
					for Card in Cards {
						Session_Card_View(Card: Card)
					}

				</ol>
				if OrderedEmpty {
					<div class="font-mono text-mono-sm text-light-on-surface-variant">"waiting for telemetry..."</div>
				}

			</section>
			<section id="detail" aria-label="Selected session trace inspector" class="flex flex-col gap-gutter-xl pt-gutter-md">
				match Detail {
					Some(Info) => {
						Session_Detail_View(Detail: Info)
					},
					None => {
						<div class="font-mono text-mono-sm text-light-on-surface-variant">"Sessions appear when a Console emits telemetry (telemetry on) or another Element emits with ConsoleTelemetry=on."</div>
					},
				}

			</section>
		</div>
	})
}

/// Renders one row in the live command stream.
#[component]
async fn Stream_Row_View(cx: &Cx, Row: StreamEntry) -> Result<impl View> {

	Ok(view! {
		<div class=(class!("flex items-baseline justify-between gap-gutter-md", "bg-light-on-surface text-light-surface px-gutter-xs" if Row.Error))>
			<span class=(class!("font-mono text-mono-md", "text-light-on-surface" if !Row.Error))>
				<a href=(&Row.Href) class="text-light-on-surface-variant hover:underline">(&Row.Time) " \\ " (&Row.Short) " "</a>
				"land> " (&Row.Command) " " (&Row.Args)

			</span>
			<span class=(class!("font-mono text-mono-sm tabular-nums shrink-0", "text-light-on-surface-variant" if !Row.Error))>(&Row.Timing)</span>
		</div>
		if Row.ShowError {
			<div class="pl-gutter-lg font-mono text-mono-sm text-light-on-surface-variant">">>> " (&Row.ErrorText)</div>
		}
	})
}

/// Renders one command row inside a session plate.
#[component]
async fn Card_Command_View(cx: &Cx, Cmd: CardCommand) -> Result<impl View> {

	Ok(view! {
		<div class=(class!("flex items-baseline justify-between gap-gutter-md", "bg-light-on-surface text-light-surface px-gutter-xs" if Cmd.Error))>
			<span class=(class!("font-mono text-mono-md", "text-light-on-surface" if !Cmd.Error))>"land> " (&Cmd.Command) " " (&Cmd.Args)</span>
			<span class=(class!("font-mono text-mono-sm tabular-nums shrink-0", "text-light-on-surface-variant" if !Cmd.Error))>(&Cmd.Timing)</span>
		</div>
		if Cmd.ShowError {
			<div class="pl-gutter-lg font-mono text-mono-sm text-light-on-surface-variant">">>> " (&Cmd.ErrorText)</div>
		}
	})
}

/// Renders one session plate.
#[component]
async fn Session_Card_View(cx: &Cx, Card: SessionCard) -> Result<impl View> {

	Ok(view! {
		<li class="flex flex-col gap-gutter-sm">
			<div class="flex items-center justify-between gap-gutter-sm">
				<div class="flex items-center gap-gutter-sm">
					<svg aria-hidden="true" width="14" height="14" viewBox="0 0 14 14" fill="none" class="text-light-on-surface">
						<circle cx="7" cy="7" r="5" stroke="currentColor" stroke-width="1.2"></circle>
						<path d="M7 0V14M0 7H14" stroke="currentColor" stroke-width="1.2"></path>
					</svg>
					<span class="font-mono text-mono-sm text-light-on-surface uppercase">(&Card.Service)</span>
				</div>
				<div aria-hidden="true" class="flex items-center gap-0.5">
					<span class="w-2 h-2.5 bg-light-surface-container-high"></span>
					<span class="w-2 h-2.5 bg-light-outline-variant"></span>
					<span class="w-2 h-2.5 bg-light-outline"></span>
					<span class="w-2 h-2.5 bg-light-on-surface"></span>
				</div>
				<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">"PL. " (&Card.IndexLabel) " / " (Card.Plate)</span>
			</div>
			<a href=(&Card.Href) class=(class!("block bg-light-surface border-2 hover:border-light-on-surface rounded-none p-gutter-lg transition-colors duration-state-change", if Card.Active { "border-light-on-surface" } else { "border-light-outline" }))>
				<div class="flex flex-col gap-gutter-xs font-mono text-mono-md">
					if Card.Empty {
						<div class="font-mono text-mono-sm text-light-on-surface-variant">"no commands"</div>
					}

					for Cmd in Card.Commands {
						Card_Command_View(Cmd: Cmd)
					}

				</div>
			</a>
			<div class="flex flex-col gap-gutter-xs">
				<div class="flex items-baseline justify-between gap-gutter-sm">
					<a href=(&Card.Href) class="font-headline text-headline-md text-light-on-surface uppercase hover:underline">"SESSION " (&Card.ShortUpper)</a>
					<span class=(class!("font-mono text-mono-sm tabular-nums", if Card.Error { "text-light-on-surface" } else { "text-light-on-surface-variant" }))>"Nº " (&Card.IndexLabel) " \\ " (Card.StatusLabel)</span>
				</div>
				<div class="flex items-center justify-between gap-gutter-sm text-light-on-surface-variant font-mono text-mono-sm tabular-nums">
					<span>(Card.CommandCount) " CMD / " (Card.SpanCount) " SPAN ······················"</span>
					<span>(&Card.StartLabel) " \\ " (&Card.DurationLabel)</span>
				</div>
			</div>
		</li>
	})
}

/// Renders the selected session inspector.
#[component]
async fn Session_Detail_View(
	cx: &Cx,

	Detail: SessionDetail,
) -> Result<impl View> {

	Ok(view! {
		<div class="flex flex-wrap items-baseline justify-between gap-gutter-md">
			<div class="flex flex-col gap-gutter-xs">
				<h2 class="font-headline text-headline-md text-light-on-surface uppercase">"Selected Session \\ " <span class="font-mono text-mono-md text-light-on-surface-variant break-all">(&Detail.TraceUpper)</span></h2>
				<div class="flex flex-wrap items-center gap-x-gutter-lg gap-y-gutter-xs text-light-on-surface-variant">
					<span class="font-mono text-mono-sm text-light-on-surface uppercase">(&Detail.ServiceUpper)</span>
					if Detail.ShowStart {
						<span class="font-mono text-mono-sm tabular-nums">"STARTED " (&Detail.StartLabel)</span>
					}

					if Detail.ShowDuration {
						<span class="font-mono text-mono-sm tabular-nums">"DURATION " (&Detail.DurationLabel)</span>
					}

					if Detail.HasRoot {
						<span class="font-mono text-mono-sm uppercase">"ROOT Console.SESSION"</span>
					}

					<span class="font-mono text-mono-sm tabular-nums">(Detail.SpanCount) " SPAN(S) \\ " (Detail.LogCount) " LOG(S)"</span>
				</div>
			</div>
		</div>
		<div class="flex flex-col gap-gutter-sm">
			<h3 class="font-title text-title-md text-light-on-surface uppercase">"Commands"</h3>
			if Detail.Commands.is_empty() {
				<div class="font-mono text-mono-sm text-light-on-surface-variant">"no command records in this trace"</div>
			} else {
				<div class="w-full overflow-x-auto bg-light-surface">
					<table class="w-full border-collapse text-left">
						<thead>
							<tr class="bg-light-surface-container-low">
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"time"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"command"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"args"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"outcome"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase text-right">"duration"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"error"</th>
							</tr>
						</thead>
						<tbody>
							for Cmd in Detail.Commands {
								Command_Detail_Row(Cmd: Cmd)
							}

						</tbody>
					</table>
				</div>
			}

		</div>
		<div class="flex flex-col gap-gutter-sm">
			<h3 class="font-title text-title-md text-light-on-surface uppercase">"Logs " <span class="font-mono text-mono-sm text-light-on-surface-variant normal-case">"(" (Detail.LogCount) " record(s) \\ all services)"</span></h3>
			if Detail.Logs.is_empty() {
				<div class="font-mono text-mono-sm text-light-on-surface-variant">"no log records in this trace"</div>
			} else {
				<div class="w-full overflow-x-auto bg-light-surface">
					<table class="w-full border-collapse text-left">
						<thead>
							<tr class="bg-light-surface-container-low">
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"time"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"severity"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"service"</th>
								<th scope="col" class="px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase">"body"</th>
							</tr>
						</thead>
						<tbody>
							for Log in Detail.Logs {
								Log_Detail_Row(Log: Log)
							}

						</tbody>
					</table>
				</div>
			}

		</div>
		<div class="flex flex-col gap-gutter-sm">
			<div class="flex items-center justify-between">
				<h3 class="font-title text-title-md text-light-on-surface uppercase">"Spans"</h3>
				<span class="font-mono text-mono-sm text-light-on-surface-variant tabular-nums">"0.00 MS - " (&Detail.SpanEndLabel)</span>
			</div>
			<div class="bg-light-surface py-gutter-sm flex flex-col gap-gutter-sm">
				for Span in Detail.Spans {
					Span_Bar_View(Span: Span)
				}

			</div>
		</div>
		<div class="flex flex-col gap-gutter-sm">
			<div class="flex items-center justify-between">
				<h3 class="font-title text-title-md text-light-on-surface uppercase">"Span Attributes"</h3>
				<span class="font-mono text-mono-sm text-light-on-surface-variant">"NATIVE <DETAILS> \\ ZERO JS"</span>
			</div>
			<div class="flex flex-col gap-gutter-xs">
				for Span in Detail.SpanAttrs {
					Span_Attr_View(Span: Span)
				}

			</div>
		</div>
	})
}

/// Renders one command row in the selected-session table.
#[component]
async fn Command_Detail_Row(cx: &Cx, Cmd: CommandDetail) -> Result<impl View> {

	Ok(view! {
		<tr class=(class!(if Cmd.Error { "bg-light-on-surface text-light-surface" } else { "hover:bg-light-surface-container-low transition-colors duration-state-change" }))>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface-variant" if !Cmd.Error, "tabular-nums"))>(&Cmd.Time)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface" if !Cmd.Error))>(&Cmd.Command)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface-variant" if !Cmd.Error))>(&Cmd.Args)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface" if !Cmd.Error))>(&Cmd.Outcome)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface" if !Cmd.Error, "tabular-nums text-right"))>(&Cmd.Duration)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface-variant" if !Cmd.Error))>(&Cmd.ErrorText)</td>
		</tr>
	})
}

/// Renders one log row in the selected-session table.
#[component]
async fn Log_Detail_Row(cx: &Cx, Log: LogDetail) -> Result<impl View> {

	Ok(view! {
		<tr class=(class!(if Log.Error { "bg-light-on-surface text-light-surface" } else { "hover:bg-light-surface-container-low transition-colors duration-state-change" }))>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface-variant" if !Log.Error, "tabular-nums"))>(&Log.Time)</td>
			<td class="px-gutter-md py-gutter-sm font-mono text-mono-md">(&Log.Severity)</td>
			<td class=(class!("px-gutter-md py-gutter-sm font-mono text-mono-md", "text-light-on-surface-variant" if !Log.Error))>(&Log.Service)</td>
			<td class="px-gutter-md py-gutter-sm font-mono text-mono-md">(&Log.Body)</td>
		</tr>
	})
}

/// Renders one span timeline row.
#[component]
async fn Span_Bar_View(cx: &Cx, Span: SpanBar) -> Result<impl View> {

	Ok(view! {
		<div class="grid grid-cols-1 sm:grid-cols-[14rem_1fr_5.5rem] items-center gap-gutter-md">
			<div class="font-mono text-mono-md text-light-on-surface truncate" title=(&Span.Name) style=(format!("padding-left:{}px", Span.DepthPx))>
				(&Span.Name)(if Span.Error { " [ERR]" } else { "" })

				<span class="text-light-on-surface-variant">" " (&Span.Service)</span>
			</div>
			<div class="h-3 bg-light-surface-container rounded-none relative overflow-hidden">
				<div class=(class!("absolute top-0 bottom-0 rounded-none", Span.BarClass)) style=(format!("left: {}%; width: {}%;", Span.Left, Span.Width))></div>
			</div>
			<div class=(class!("font-mono text-mono-sm text-right tabular-nums", if Span.Error { "text-light-on-surface" } else { "text-light-on-surface-variant" }))>(&Span.Duration)</div>
			if Span.ShowError {
				<div class="sm:col-span-3 font-mono text-mono-sm text-light-on-surface-variant pl-gutter-md">">>> error: " (&Span.ErrorText)</div>
			}

		</div>
	})
}

/// Renders one span attribute disclosure.
#[component]
async fn Span_Attr_View(cx: &Cx, Span: SpanAttr) -> Result<impl View> {

	Ok(view! {
		<details class="group bg-light-surface-container-low rounded-none px-gutter-md py-gutter-sm">
			<summary class="flex items-center justify-between cursor-pointer list-none select-none text-light-on-surface">
				<span class="font-mono text-mono-md">(&Span.Name) " \\ " (&Span.ShortSpan)(if Span.Error { " [ERR]" } else { "" })</span>
				<span aria-hidden="true" class="material-symbols-outlined text-light-on-surface-variant text-title-md group-open:rotate-180 transition-transform duration-surface-enter">"expand_more"</span>
			</summary>
			<div class="mt-gutter-sm pt-gutter-sm flex flex-col gap-gutter-xs">
				for attr in Span.Attrs {
					<div class=(class!("font-mono text-mono-sm", "text-light-on-surface" if attr.IsErrorKey, "text-light-on-surface-variant" if !attr.IsErrorKey))>(attr.Key) ": " (attr.Value)</div>
				}

			</div>
		</details>
	})
}

/// Query-string parameters for the home page.
#[query_params]
struct Query {

	/// Optional session filter text.
	filter: Option<String>,

	/// Optional selected trace id.
	session: Option<String>,
}

/// Starts the Topcoat server with the discovered router and asset bundle.
#[tokio::main]
async fn main() {

	if let Err(Cause) =
		CLI::Run::Fn(<CLI::Root::Struct as clap::Parser>::parse().Verb)

	{
		eprintln!("Error: {}", Cause);

		std::process::exit(1);
	}

	topcoat::start(
		module_router!()
			.discover()
			.assets(AssetBundle::load().expect("asset bundle"))
			.layer(RuntimeLayer::new())
			.build(),
	)
	.await
	.unwrap();
}

/// Home page handler rendering the live console shell.
#[page]
async fn home(cx: &Cx) -> Result<impl View> {

	let Query = query_params::<Query>(cx).ok();

	let Filter =
		Query.as_ref().and_then(|Each| Each.filter.clone()).unwrap_or_default();

	let Selected = Query
		.as_ref()
		.and_then(|Each| Each.session.clone())
		.unwrap_or_default();

	Ok(view! {
		<!DOCTYPE html>
		<html lang="en">
			<head>
				<meta charset="UTF-8" />
				<meta name="viewport" content="width=device-width, initial-scale=1.0" />
				<title>"Land Console - live telemetry"</title>
				topcoat::runtime::script()

				<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
				<script id="tailwind-config">(Unescaped::new_unchecked(TAILWIND))</script>
				<link href="https://fonts.googleapis.com/css2?family=Afacad+Flux:wght@500;600;700&family=Instrument+Sans:wght@400;500;600&family=Source+Code+Pro:wght@400;500;600&display=swap" rel="stylesheet" />
				<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&display=block" rel="stylesheet" />
				<style>(Unescaped::new_unchecked(CSS))</style>
			</head>
			<body class="bg-light-surface text-light-on-surface font-body antialiased">
				<header class="flex flex-wrap items-center justify-between gap-gutter-lg py-gutter-sm max-w-7xl mx-auto px-gutter-xl pt-gutter-xl">
					<div class="flex items-center gap-gutter-md">
						<svg aria-hidden="true" width="20" height="20" viewBox="0 0 20 20" fill="none" class="shrink-0 text-light-on-surface">
							<circle cx="10" cy="10" r="8" stroke="currentColor" stroke-width="1.5"></circle>
							<path d="M10 2V18M2 10H18" stroke="currentColor" stroke-width="1.5"></path>
							<path d="M10 2A8 8 0 0 1 18 10H10V2Z" fill="currentColor"></path>
						</svg>
						<h1 class="font-headline text-headline-lg text-light-on-surface tracking-tight uppercase">"Land Console - Live Telemetry"</h1>
						<div aria-hidden="true" class="hidden md:flex items-center gap-0.5 ml-gutter-sm">
							<span class="w-2.5 h-3.5 bg-light-surface-container"></span>
							<span class="w-2.5 h-3.5 bg-light-surface-container-high"></span>
							<span class="w-2.5 h-3.5 bg-light-surface-container-highest"></span>
							<span class="w-2.5 h-3.5 bg-light-outline-variant"></span>
							<span class="w-2.5 h-3.5 bg-light-outline"></span>
							<span class="w-2.5 h-3.5 bg-light-on-surface-variant"></span>
							<span class="w-2.5 h-3.5 bg-light-on-surface"></span>
						</div>
					</div>
					<div class="flex items-center gap-gutter-lg flex-1 justify-end max-w-xl">
						<form method="get" action="/" class="flex-1 max-w-sm">
							<label class="relative flex items-center w-full">
								<span class="sr-only">"Filter sessions, commands, spans"</span>
								<span aria-hidden="true" class="material-symbols-outlined absolute left-gutter-md text-light-on-surface-variant text-title-md pointer-events-none">"search"</span>
								<input type="search" name="filter" value=(Filter.clone()) placeholder="FILTER SESSIONS, COMMANDS, SPANS..." class="w-full bg-light-surface-container-low text-light-on-surface placeholder-light-outline font-mono text-mono-sm border-0 rounded-none pl-9 pr-gutter-md py-gutter-sm focus:outline-none focus-visible:ring-2 focus-visible:ring-light-on-surface transition-colors duration-state-change" />
							</label>
						</form>
						<span class="hidden sm:inline font-mono text-mono-sm text-light-on-surface-variant tabular-nums">"PL. 00 / LIVE"</span>
					</div>
				</header>
				(live! {
					let Hub = Shared();

					let mut Changed = Hub.Notify.subscribe();

					loop {
						let Snapshot:Vec<Session> = Hub
							.Sessions
							.range_cloned::<String, _>(..)
							.map(|(_, Session)| Session)
							.collect();

						let mut Ordered:Vec<Session> = Snapshot
							.iter()
							.filter(|Each| Matches(Each, &Filter))
							.cloned()
							.collect();

						Ordered.sort_by_key(|Each| std::cmp::Reverse(Each.End));

						let mut Current = Ordered
							.iter()
							.find(|Each| Each.Trace == Selected)
							.or_else(|| Ordered.first())
							.cloned();

						if let Some(Session) = Current.as_mut() {
							Session.Spans.sort_by_key(|Each| Each.Start);
						}

						let token = emit! {
							Render_Main(
								Ordered: Ordered,

								Current: Current,

								Filter: Filter.clone(),
							)
						}?;

						if !connected(cx) {
							break Ok(token);
						}

						Changed.recv().await.ok();
					}
				})

			</body>
		</html>
	})
}

/// OTLP log ingest endpoint; always returns `ok`.
#[route(POST "/v1/logs")]
async fn logs(cx: &Cx, Body: Bytes) -> Result<String> {

	match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => Ingest_Logs(&Parsed),

		Err(Why) => {
			eprintln!(
				"ConsoleViewer: /v1/logs body is not JSON ({Why}); {} bytes, \
				 prefix {:?}",
				Body.len(),

				String::from_utf8_lossy(&Body[..Body.len().min(24)])
			)
		},
	}

	Ok(String::from("ok"))
}

/// OTLP trace ingest endpoint; always returns `ok`.
#[route(POST "/v1/traces")]
async fn traces(cx: &Cx, Body: Bytes) -> Result<String> {

	match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => Ingest_Spans(&Parsed),

		Err(Why) => {
			eprintln!(
				"ConsoleViewer: /v1/traces body is not JSON ({Why}); {} \
				 bytes, prefix {:?}",
				Body.len(),

				String::from_utf8_lossy(&Body[..Body.len().min(24)])
			)
		},
	}

	Ok(String::from("ok"))
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use serde_json::Value;

use tokio::sync::broadcast;

use topcoat::{
	Result,
	asset::{AssetBundle, RouterBuilderAssetExt},
	context::Cx,
	router::{
		RouterBuilderDiscoverExt,
		module_router,
		page,
		query_params,
		request::Bytes,
		route,
	},
	runtime::{RuntimeLayer, connected},
	view::{Unescaped, View, class, component, emit, live, view},
};

#[cfg(test)]
mod Tests {
	use serde_json::json;

	use super::*;

	#[test]
	fn otlp_any_value_formats_scalars_and_nested_values() {
		assert_eq!(Any_Value(&json!({"stringValue":"hello"})), "hello");

		assert_eq!(Any_Value(&json!({"intValue":"42"})), "42");

		assert_eq!(Any_Value(&json!({"doubleValue":1.5})), "1.5");

		assert_eq!(Any_Value(&json!({"boolValue":true})), "true");

		assert_eq!(
			Any_Value(&json!({
				"arrayValue":{"values":[{"stringValue":"a"},{"intValue":2}]}
			})),

			"[a, 2]"
		);

		assert_eq!(
			Any_Value(&json!({
				"kvlistValue":{"values":[{"key":"k","value":{"boolValue":false}}]}
			})),

			"{k=false}"
		);
	}

	#[test]
	fn filter_searches_command_and_span_attributes() {
		let Session = Session {
			Logs: vec![LogRow {
				Attributes: vec![
					(String::from("repl.command"), String::from("build")),

					(String::from("repl.args"), String::from("target=Land")),
				],

				Body: String::from("done"),
				..LogRow::default()
			}],

			Spans: vec![SpanRow {
				Attributes: vec![(
					String::from("repl.phase"),

					String::from("compile"),
				)],

				Name: String::from("repl.phase"),
				..SpanRow::default()
			}],
			..Session::default()
		};

		assert!(Matches(&Session, "BUILD"));

		assert!(Matches(&Session, "target=land"));

		assert!(Matches(&Session, "compile"));

		assert!(!Matches(&Session, "command"));

		assert!(!Matches(&Session, "deploy"));
	}

	#[test]
	fn false_error_attributes_do_not_mark_spans_failed() {
		let Attributes = vec![(String::from("error"), String::from("false"))];

		assert_eq!(Error_Value(&Attributes), None);

		assert_eq!(
			Error_Value(&[(
				String::from("error"),

				String::from("connection refused")
			)]),

			Some(String::from("connection refused"))
		);
	}

	#[test]
	fn session_href_encodes_filter_metacharacters() {
		assert_eq!(
			Session_Href("abc123", "build & test#1"),

			"/?session=abc123&filter=build%20%26%20test%231"
		);
	}
}
