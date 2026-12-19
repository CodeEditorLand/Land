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
//! - Product dependency: this crate lives under `Container/` and is built only
//!   for the internal compose stack.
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
	view::{Unescaped, View, emit, live, view},
};

use Hosted::{
	Escape::HTML as Escape_HTML,
	HTML as H,
	Text::Builder as Text_Builder,
	URL::Query_Encode,
};

/// One span row extracted from an OTLP trace payload.
#[derive(Clone, Default)]
struct SpanRow {
	/// Span name.
	Name:String,

	/// Emitting service name.
	Service:String,

	/// Trace id.
	Trace:String,

	/// Span id.
	Span:String,

	/// Parent span id, or empty for a root span.
	Parent:String,

	/// Start time in Unix nanoseconds.
	Start:u64,

	/// End time in Unix nanoseconds.
	End:u64,

	/// OTLP status code.
	Status:u64,

	/// Error attribute value, when present.
	Error:Option<String>,

	/// Key/value span attributes.
	Attributes:Vec<(String, String)>,
}

/// One log record extracted from an OTLP log payload.
#[derive(Clone, Default)]
struct LogRow {
	/// Emitting service name.
	Service:String,

	/// Log body text.
	Body:String,

	/// Severity text (e.g., `"ERROR"`, `"INFO"`).
	Severity:String,

	/// Record time in Unix nanoseconds.
	Time:u64,

	/// Trace id.
	Trace:String,

	/// Span id.
	Span:String,

	/// Key/value log attributes.
	Attributes:Vec<(String, String)>,
}

/// All spans and logs observed for one trace id.
#[derive(Clone, Default)]
struct Session {
	/// Trace id, or `"no-trace"` when the records carried none.
	Trace:String,

	/// Emitting service name.
	Service:String,

	/// Spans recorded for the trace.
	Spans:Vec<SpanRow>,

	/// Logs recorded for the trace.
	Logs:Vec<LogRow>,

	/// The `repl.session` root span, when seen.
	Root:Option<SpanRow>,

	/// Earliest observed timestamp in Unix nanoseconds.
	Start:u64,

	/// Latest observed timestamp in Unix nanoseconds.
	End:u64,
}

/// Process-global telemetry store and change notifier.
struct Hub {
	/// Sessions keyed by trace id, or `"no-trace"`.
	Sessions:BBTreeMap<String, Session>,

	/// Broadcast channel notified after each ingest.
	Notify:broadcast::Sender<()>,
}

/// Process-global telemetry hub, initialised on first use.
static HUB:OnceLock<Hub> = OnceLock::new();

/// Returns the process-global hub, creating it on first use.
fn Shared() -> &'static Hub {
	HUB.get_or_init(|| {
		let (Notify, _) = broadcast::channel(64);

		Hub { Notify, Sessions:BBTreeMap::new() }
	})
}

/// Extracts OTLP attribute key/value pairs from a JSON attribute list,
/// dropping entries with an empty key.
fn Attrs(List:&Value) -> Vec<(String, String)> {
	let mut Out = Vec::new();

	if let Some(Items) = List.as_array() {
		for Item in Items {
			let Key = Item["key"].as_str().unwrap_or("");

			let Value = Item["value"]["stringValue"].as_str().unwrap_or("");

			if !Key.is_empty() {
				Out.push((Key.to_string(), Value.to_string()));
			}
		}
	}

	Out
}

/// Looks up the first attribute value for `Name`.
fn Attr(Row:&[(String, String)], Name:&str) -> Option<String> {
	Row.iter().find(|(Key, _)| Key == Name).map(|(_, Value)| Value.clone())
}

/// Reads `service.name` from a resource's attributes, defaulting to
/// `"unknown"`.
fn Service(Resource:&Value) -> String {
	Attrs(&Resource["attributes"])
		.into_iter()
		.find(|(Key, _)| Key == "service.name")
		.map(|(_, Value)| Value)
		.unwrap_or_else(|| String::from("unknown"))
}

/// Parses a nanosecond timestamp given as a string or number, defaulting to
/// `0`.
fn Nano(Value:&Value) -> u64 {
	Value
		.as_str()
		.and_then(|Each| Each.parse::<u64>().ok())
		.or_else(|| Value.as_u64())
		.unwrap_or(0)
}

/// Folds OTLP log records into the shared sessions and wakes live viewers.
fn Ingest_Logs(Parsed:&Value) {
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
										Attributes:Attrs(&Record["attributes"]),

										Body:Record["body"]["stringValue"]
											.as_str()
											.unwrap_or("")
											.to_string(),

										Service:Name.clone(),

										Severity:Record["severityText"]
											.as_str()
											.unwrap_or("INFO")
											.to_string(),

										Span:Record["spanId"]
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
fn Ingest_Spans(Parsed:&Value) {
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

							let Error = Attr(&Attributes, "error")
								.or_else(|| Attr(&Attributes, "repl.error"));

							let Start = Nano(&Span["startTimeUnixNano"]);

							let End = Nano(&Span["endTimeUnixNano"]);

							let Row = SpanRow {
								Attributes:Attributes.clone(),

								End,

								Error:Error.clone(),

								Name:Span["name"]
									.as_str()
									.unwrap_or("span")
									.to_string(),

								Parent:Span["parentSpanId"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Service:Name.clone(),

								Span:Span["spanId"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Start,

								Status:Span["status"]["code"]
									.as_u64()
									.unwrap_or(0),

								Trace:Trace.clone(),
							};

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
	Time:u64,

	/// Command name.
	Command:String,

	/// Command arguments.
	Args:String,

	/// Outcome text (e.g., `"ok"`, `"error"`).
	Outcome:String,

	/// Duration in milliseconds, when reported.
	Duration:String,

	/// Error text, when reported.
	Error:String,

	/// Original log body.
	Body:String,
}

/// Extracts command rows from a session's logs, sorted by time.
fn Commands(Session:&Session) -> Vec<CommandRow> {
	let mut Out = Vec::new();

	for Log in &Session.Logs {
		let Command = Attr(&Log.Attributes, "repl.command");

		if Command.is_none() && !Log.Body.starts_with("repl ") {
			continue;
		}

		Out.push(CommandRow {
			Args:Attr(&Log.Attributes, "repl.args").unwrap_or_default(),

			Body:Log.Body.clone(),

			Command:Command.unwrap_or_else(|| {
				Log.Body.split_whitespace().nth(1).unwrap_or("repl").to_string()
			}),

			Duration:Attr(&Log.Attributes, "repl.duration_ms")
				.unwrap_or_default(),

			Error:Attr(&Log.Attributes, "repl.error").unwrap_or_default(),

			Outcome:Attr(&Log.Attributes, "repl.outcome").unwrap_or_else(
				|| {
					match Log.Severity == "ERROR" {
						true => String::from("error"),

						false => String::from("ok"),
					}
				},
			),

			Time:Log.Time,
		});
	}

	Out.sort_by_key(|Each| Each.Time);

	Out
}

/// Whether any span or log in the session reports an error.
fn Is_Error(Session:&Session) -> bool {
	Session.Spans.iter().any(|Each| Each.Error.is_some() || Each.Status == 2)
		|| Session.Logs.iter().any(|Each| Each.Severity == "ERROR")
}

/// Formats nanoseconds as `HH:MM:SS` within a day.
fn Clock(Nanos:u64) -> String {
	let Seconds = (Nanos / 1_000_000_000) % 86_400;

	format!(
		"{:02}:{:02}:{:02}",
		Seconds / 3600,
		(Seconds % 3600) / 60,
		Seconds % 60
	)
}

/// Formats the saturated span from `Start` to `End` in milliseconds.
fn Millis(Start:u64, End:u64) -> String {
	format!("{:.2} ms", End.saturating_sub(Start) as f64 / 1_000_000.0)
}

/// Whether a session matches a case-insensitive filter over its trace id,
/// service, span names and log bodies.
fn Matches(Session:&Session, Filter:&str) -> bool {
	if Filter.is_empty() {
		return true;
	}

	let Needle = Filter.to_lowercase();

	let Hay = format!(
		"{} {} {}",
		Session.Trace,
		Session.Service,
		Session
			.Spans
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
			.join(" ")
	);

	if Hay.to_lowercase().contains(&Needle) {
		return true;
	}

	Session.Logs.iter().any(|Each| Each.Body.to_lowercase().contains(&Needle))
}

/// Tailwind configuration injected into the page.
const TAILWIND:&str = include_str!("Tailwind.js");

/// Minimal page CSS for Material Symbols icons and hidden elements.
const CSS:&str = include_str!("Style.css");

fn Class_Parts(Parts:&[&str]) -> H::Attribute {
	let mut Builder = Text_Builder::New();

	for Part in Parts {
		Builder.Text(Part);
	}

	H::Class(&Builder.Finish())
}

fn Raw_Attr_Parts(Name:&str, Parts:&[&str]) -> H::Attribute {
	let mut Builder = Text_Builder::New();

	for Part in Parts {
		Builder.Text(Part);
	}

	H::Raw_Attr(Name, &Builder.Finish())
}

fn Text_Parts(Parts:&[&str]) -> String {
	let mut Builder = Text_Builder::New();

	for Part in Parts {
		Builder.Text(Part);
	}

	H::Text(&Builder.Finish())
}

fn Element(Tag_Name:&str, Attrs:&[H::Attribute], Children:&[String]) -> String {
	H::Tag(Tag_Name, Attrs, &H::Fragment(Children))
}

/// Renders the full console page body for the ordered sessions, current
/// selection and filter.
fn Render_Main(
	Ordered:&[Session],

	Current:Option<&Session>,

	Filter:&str,
) -> String {
	let TotalSessions = Ordered.len();

	let mut TotalCommands = 0usize;

	let mut OkCount = 0usize;

	let mut ErrCount = 0usize;

	let mut TotalSpans = 0usize;

	let mut RootCount = 0usize;

	let mut TotalDuration = 0u64;

	let mut StoreSpans = 0usize;

	let mut RestSpans = 0usize;

	for Session in Ordered {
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

	let Filter_Query = Query_Encode(Filter);

	let mut Root:Vec<String> = Vec::new();

	let mut Overview:Vec<String> = Vec::new();

	Overview.push(Element(
		"div",
		&[Class_Parts(&["flex flex-col gap-gutter-xs"])],
		&[
			Element(
				"span",
				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant uppercase",
				])],

				&[H::Text("ACTIVE ConsoleS")],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-headline text-headline-lg text-light-on-surface tabular-nums",
				])],

				&[H::Text(&format!("{:02}", TotalSessions))],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant",
				])],

				&[H::Text("LAND-Console ··················")],
			),
		],
	));

	Overview.push(Element(
		"div",

		&[Class_Parts(&["flex flex-col gap-gutter-xs"])],

		&[
			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant uppercase",
				])],

				&[H::Text("COMMANDS EMITTED")],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-headline text-headline-lg text-light-on-surface tabular-nums",
				])],

				&[H::Text(&TotalCommands.to_string())],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
				])],

				&[Text_Parts(&[
					&format!("{:02}", OkCount),

					" OK / ",

					&format!("{:02}", ErrCount),

					" ERR ·············",
				])],
			),
		],
	));

	Overview.push(Element(
		"div",

		&[Class_Parts(&["flex flex-col gap-gutter-xs"])],

		&[
			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant uppercase",
				])],

				&[H::Text("SPANS CAPTURED")],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-headline text-headline-lg text-light-on-surface tabular-nums",
				])],

				&[H::Text(&TotalSpans.to_string())],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant",
				])],

				&[Text_Parts(&[
					"ROOT ",

					&RootCount.to_string(),

					" · STORE ",

					&StoreSpans.to_string(),

					" · REST ",

					&RestSpans.to_string(),

					" ·········",
				])],
			),
		],
	));

	Overview.push(Element(
		"div",

		&[Class_Parts(&["flex flex-col gap-gutter-xs"])],

		&[
			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant uppercase",
				])],

				&[H::Text("MEAN DURATION")],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-headline text-headline-lg text-light-on-surface tabular-nums",
				])],

				&[Text_Parts(&[&format!("{:.2}", MeanMs), " MS"])],
			),

			Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
				])],

				&[Text_Parts(&["CLOCK ", &ClockNow, " ·············"])],
			),
		],
	));

	Root.push(Element(
		"section",

		&[
			H::Attr("aria-label", "Telemetry overview"),

			Class_Parts(&[
				"grid grid-cols-2 lg:grid-cols-4 gap-gutter-xl py-gutter-sm",
			]),
		],

		&Overview,
	));

	let mut Stream:Vec<(u64, String, CommandRow)> = Vec::new();

	for Session in Ordered {
		for Command in Commands(Session) {
			Stream.push((Command.Time, Session.Trace.clone(), Command));
		}
	}

	Stream.sort_by_key(|(Time, ..)| std::cmp::Reverse(*Time));

	Stream.truncate(12);

	let mut Stream_Header:Vec<String> = Vec::new();

	Stream_Header.push(Element(
		"h2",

		&[Class_Parts(&[
			"font-headline text-headline-md text-light-on-surface uppercase",
		])],

		&[H::Text("Live Console Stream")],
	));

	Stream_Header.push(Element(
		"span",

		&[Class_Parts(&[
			"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
		])],

		&[Text_Parts(&[
			"TAIL -F · ",

			&TotalCommands.to_string(),

			" COMMAND(S)",
		])],
	));

	let mut Stream_Body:Vec<String> = Vec::new();

	if Stream.is_empty() {
		Stream_Body.push(Element(
			"div",

			&[Class_Parts(&[
				"font-mono text-mono-sm text-light-on-surface-variant",
			])],

			&[
				H::Text("waiting for commands "),

				Element(
					"span",

					&[Class_Parts(&["text-light-on-surface"])],

					&[H::Text("▌")],
				),
			],
		));
	}

	for (Time, Trace, Command) in &Stream {
		let CommandError = Command.Outcome == "error";

		let Short:String = Trace.chars().take(8).collect();

		let mut Timing_Builder = Text_Builder::New();

		Timing_Builder.Text(match CommandError {
			true => "ERR",

			false => "OK",
		});

		if !Command.Duration.is_empty() {
			Timing_Builder.Text(" · ");

			Timing_Builder.Text(&Command.Duration);

			Timing_Builder.Text(" ms");
		}

		let Timing = Timing_Builder.Finish();

		let Href = Raw_Attr_Parts(
			"href",

			&["/?session=", &Escape_HTML(Trace), "&filter=", &Filter_Query],
		);

		let Anchor = Element(
			"a",

			&[
				Href,

				Class_Parts(&[
					"text-light-on-surface-variant hover:underline",
				]),
			],

			&[Text_Parts(&[&Clock(*Time), " · ", &Short, " "])],
		);

		let mut Command_Span:Vec<String> = Vec::new();

		Command_Span.push(Anchor);

		Command_Span.push(H::Text("land> "));

		Command_Span.push(H::Text(&Command.Command));

		Command_Span.push(H::Text(" "));

		Command_Span.push(H::Text(&Command.Args));

		let mut Row:Vec<String> = Vec::new();

		Row.push(Element(
			"span",

			&[Class_Parts(&[
				"font-mono text-mono-md",

				match CommandError {
					true => "",

					false => " text-light-on-surface",
				},
			])],

			&Command_Span,
		));

		Row.push(Element(
			"span",

			&[Class_Parts(&[
				"font-mono text-mono-sm tabular-nums shrink-0",

				match CommandError {
					true => "",

					false => " text-light-on-surface-variant",
				},
			])],

			&[H::Text(&Timing)],
		));

		Stream_Body.push(Element(
			"div",

			&[Class_Parts(&[
				"flex items-baseline justify-between gap-gutter-md",

				match CommandError {
					true =>
						" bg-light-on-surface text-light-surface px-gutter-xs",

					false => "",
				},
			])],

			&Row,
		));

		if CommandError && !Command.Error.is_empty() {
			Stream_Body.push(Element(
				"div",

				&[Class_Parts(&[
					"pl-gutter-lg font-mono text-mono-sm text-light-on-surface-variant",
				])],

				&[Text_Parts(&[">>> ", &Command.Error])],
			));
		}
	}

	let mut Stream_Section:Vec<String> = Vec::new();

	Stream_Section.push(Element(
		"div",

		&[Class_Parts(&["flex items-center justify-between"])],

		&Stream_Header,
	));

	Stream_Section.push(Element(
		"div",

		&[Class_Parts(&[
			"border-2 border-light-on-surface bg-light-surface p-gutter-lg flex flex-col gap-gutter-xs font-mono text-mono-md",
		])],

		&Stream_Body,
	));

	Root.push(Element(
		"section",

		&[
			H::Attr("aria-label", "Live Console stream"),

			Class_Parts(&["flex flex-col gap-gutter-sm"]),
		],

		&Stream_Section,
	));

	let mut Terminals_Header:Vec<String> = Vec::new();

	Terminals_Header.push(Element(
		"h2",

		&[Class_Parts(&[
			"font-headline text-headline-md text-light-on-surface uppercase",
		])],

		&[H::Text("Console Specimen Plates")],
	));

	Terminals_Header.push(Element(
		"span",

		&[Class_Parts(&[
			"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
		])],

		&[Text_Parts(&[
			"INDEX 01-",

			&format!("{:02}", TotalSessions),

			" / OTLP STREAM",
		])],
	));

	let mut Sessions_List:Vec<String> = Vec::new();

	for (Index, Session) in Ordered.iter().enumerate() {
		let Active =
			Current.map(|Each| Each.Trace == Session.Trace).unwrap_or(false);

		let Error = Is_Error(Session);

		let Cmds = Commands(Session);

		let mut Li:Vec<String> = Vec::new();

		let mut Card_Header:Vec<String> = Vec::new();

		let mut Card_Header_Left:Vec<String> = Vec::new();

		let mut Svg_Children:Vec<String> = Vec::new();

		Svg_Children.push(Element(
			"circle",

			&[
				H::Attr("cx", "7"),

				H::Attr("cy", "7"),

				H::Attr("r", "5"),

				H::Attr("stroke", "currentColor"),

				H::Attr("stroke-width", "1.2"),
			],

			&[],
		));

		Svg_Children.push(Element(
			"path",

			&[
				H::Attr("d", "M7 0V14M0 7H14"),

				H::Attr("stroke", "currentColor"),

				H::Attr("stroke-width", "1.2"),
			],

			&[],
		));

		Card_Header_Left.push(Element(
			"svg",

			&[
				H::Attr("aria-hidden", "true"),

				H::Attr("width", "14"),

				H::Attr("height", "14"),

				H::Attr("viewBox", "0 0 14 14"),

				H::Attr("fill", "none"),

				Class_Parts(&["text-light-on-surface"]),
			],

			&Svg_Children,
		));

		Card_Header_Left.push(Element(
			"span",

			&[Class_Parts(&[
				"font-mono text-mono-sm text-light-on-surface uppercase",
			])],

			&[H::Text(&Session.Service.to_uppercase())],
		));

		Card_Header.push(Element(
			"div",

			&[Class_Parts(&["flex items-center gap-gutter-sm"])],

			&Card_Header_Left,
		));

		let mut Swatches:Vec<String> = Vec::new();

		for Shade in [
			"w-2 h-2.5 bg-light-surface-container-high",

			"w-2 h-2.5 bg-light-outline-variant",

			"w-2 h-2.5 bg-light-outline",

			"w-2 h-2.5 bg-light-on-surface",
		] {
			Swatches.push(Element(
				"span",

				&[Class_Parts(&[Shade])],

				&[],
			));
		}

		Card_Header.push(Element(
			"div",

			&[
				H::Attr("aria-hidden", "true"),

				Class_Parts(&["flex items-center gap-0.5"]),
			],

			&Swatches,
		));

		Card_Header.push(Element(
			"span",

			&[Class_Parts(&[
				"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
			])],

			&[Text_Parts(&[
				"PL. ",

				&format!("{:02}", Index + 1),

				" / ",

				match Index % 4 {
					0 => "A",
					1 => "B",
					2 => "C",
					_ => "D",
				},
			])],
		));

		Li.push(Element(
			"div",

			&[Class_Parts(&[
				"flex items-center justify-between gap-gutter-sm",
			])],

			&Card_Header,
		));

		let Card_Href = Raw_Attr_Parts(
			"href",

			&[
				"/?session=",

				&Escape_HTML(&Session.Trace),

				"&filter=",

				&Filter_Query,
			],
		);

		let mut Card_Body:Vec<String> = Vec::new();

		let mut Card_Lines:Vec<String> = Vec::new();

		if Cmds.is_empty() {
			Card_Lines.push(Element(
				"div",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant",
				])],

				&[H::Text("no commands")],
			));
		}

		for Command in Cmds.iter().take(6) {
			let CommandError = Command.Outcome == "error";

			let mut Timing_Builder = Text_Builder::New();

			Timing_Builder.Text(match CommandError {
				true => "ERR",

				false => "OK",
			});

			if !Command.Duration.is_empty() {
				Timing_Builder.Text(" · ");

				Timing_Builder.Text(&Command.Duration);

				Timing_Builder.Text(" ms");
			}

			let Timing = Timing_Builder.Finish();

			let mut Row:Vec<String> = Vec::new();

			let mut Line_Children:Vec<String> = Vec::new();

			Line_Children.push(H::Text("land> "));

			Line_Children.push(H::Text(&Command.Command));

			Line_Children.push(H::Text(" "));

			Line_Children.push(H::Text(&Command.Args));

			Row.push(Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-md",

					match CommandError {
						true => "",

						false => " text-light-on-surface",
					},
				])],

				&Line_Children,
			));

			Row.push(Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm tabular-nums shrink-0",

					match CommandError {
						true => "",

						false => " text-light-on-surface-variant",
					},
				])],

				&[H::Text(&Timing)],
			));

			Card_Lines.push(Element(
				"div",

				&[Class_Parts(&[
					"flex items-baseline justify-between gap-gutter-md",

					match CommandError {
						true =>
							" bg-light-on-surface text-light-surface px-gutter-xs",

						false => "",
					},
				])],

				&Row,
			));

			if CommandError && !Command.Error.is_empty() {
				Card_Lines.push(Element(
					"div",

					&[Class_Parts(&[
						"pl-gutter-lg font-mono text-mono-sm text-light-on-surface-variant",
					])],

					&[Text_Parts(&[">>> ", &Command.Error])],
				));
			}
		}

		Card_Body.push(Element(
			"div",

			&[Class_Parts(&[
				"flex flex-col gap-gutter-xs font-mono text-mono-md",
			])],

			&Card_Lines,
		));

		Li.push(Element(
			"a",

			&[
				Card_Href,

				Class_Parts(&[
					"block bg-light-surface border-2 ",

					match Active {
						true => "border-light-on-surface",

						false => "border-light-outline",
					},

					" hover:border-light-on-surface rounded-none p-gutter-lg transition-colors duration-state-change",
				]),
			],

			&Card_Body,
		));

		let mut Meta_Header:Vec<String> = Vec::new();

		let Session_Href = Raw_Attr_Parts(
			"href",

			&[
				"/?session=",

				&Escape_HTML(&Session.Trace),

				"&filter=",

				&Filter_Query,
			],
		);

		Meta_Header.push(Element(
			"a",

			&[
				Session_Href,

				Class_Parts(&[
					"font-headline text-headline-md text-light-on-surface uppercase hover:underline",
				]),
			],

			&[Text_Parts(&[
				"SESSION ",

				&Session
					.Trace
					.chars()
					.take(8)
					.collect::<String>()
					.to_uppercase(),
			])],
		));

		Meta_Header.push(Element(
			"span",

			&[Class_Parts(&[
				"font-mono text-mono-sm ",

				match Error {
					true => "text-light-on-surface",

					false => "text-light-on-surface-variant",
				},

				" tabular-nums",
			])],

			&[Text_Parts(&[
				"Nº ",

				&format!("{:02}", Index + 1),

				" · ",

				match Error {
					true => "ERR",

					false =>
						match Active {
							true => "ACTIVE",

							false => "OK",
						},
				},
			])],
		));

		let Meta_Header_Row = Element(
			"div",

			&[Class_Parts(&[
				"flex items-baseline justify-between gap-gutter-sm",
			])],

			&Meta_Header,
		);

		let Start_Clock = match Session.Start > 0 {
			true => Clock(Session.Start),

			false => String::from("--:--:--"),
		};

		let Span_Duration = match Session.End > Session.Start {
			true => Millis(Session.Start, Session.End),

			false => String::from("0.00 ms"),
		};

		let Footer = Element(
			"div",

			&[Class_Parts(&[
				"flex items-center justify-between gap-gutter-sm text-light-on-surface-variant font-mono text-mono-sm tabular-nums",
			])],

			&[
				Element(
					"span",

					&[],

					&[Text_Parts(&[
						&Cmds.len().to_string(),

						" CMD / ",

						&Session.Spans.len().to_string(),

						" SPAN ······················",
					])],
				),

				Element(
					"span",

					&[],

					&[Text_Parts(&[&Start_Clock, " · ", &Span_Duration])],
				),
			],
		);

		Li.push(Element(
			"div",

			&[Class_Parts(&["flex flex-col gap-gutter-xs"])],

			&[Meta_Header_Row, Footer],
		));

		Sessions_List.push(Element(
			"li",

			&[Class_Parts(&["flex flex-col gap-gutter-sm"])],

			&Li,
		));
	}

	let mut Terminals_Section:Vec<String> = Vec::new();

	Terminals_Section.push(Element(
		"div",

		&[Class_Parts(&["flex items-center justify-between"])],

		&Terminals_Header,
	));

	Terminals_Section.push(Element(
		"ol",

		&[
			H::Attr("id", "sessions"),

			Class_Parts(&[
				"grid grid-cols-1 lg:grid-cols-2 gap-gutter-xl",
			]),
		],

		&Sessions_List,
	));

	if Ordered.is_empty() {
		Terminals_Section.push(Element(
			"div",

			&[Class_Parts(&[
				"font-mono text-mono-sm text-light-on-surface-variant",
			])],

			&[H::Text("waiting for telemetry...")],
		));
	}

	Root.push(Element(
		"section",

		&[
			H::Attr("aria-label", "Live Console terminals"),

			Class_Parts(&["flex flex-col gap-gutter-lg"]),
		],

		&Terminals_Section,
	));

	let mut Detail:Vec<String> = Vec::new();

	match Current {
		None => {
			Detail.push(Element(
				"div",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant",
				])],

				&[H::Text(
					"Sessions appear when a Console emits telemetry (telemetry on) or another Element emits with ConsoleTelemetry=on.",
				)],
			));
		},

		Some(Session) => {
			let mut Header_Inner:Vec<String> = Vec::new();

			Header_Inner.push(Element(
				"h2",

				&[Class_Parts(&[
					"font-headline text-headline-md text-light-on-surface uppercase",
				])],

				&[
					H::Text("Selected Session · "),

					Element(
						"span",

						&[Class_Parts(&[
							"font-mono text-mono-md text-light-on-surface-variant break-all",
						])],

						&[H::Text(&Session.Trace.to_uppercase())],
					),
				],
			));

			let mut Meta:Vec<String> = Vec::new();

			Meta.push(Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface uppercase",
				])],

				&[H::Text(&Session.Service.to_uppercase())],
			));

			if Session.Start > 0 {
				Meta.push(Element(
					"span",

					&[Class_Parts(&[
						"font-mono text-mono-sm tabular-nums",
					])],

					&[Text_Parts(&["STARTED ", &Clock(Session.Start)])],
				));
			}

			if Session.End > Session.Start {
				Meta.push(Element(
					"span",

					&[Class_Parts(&[
						"font-mono text-mono-sm tabular-nums",
					])],

					&[Text_Parts(&[
						"DURATION ",

						&Millis(Session.Start, Session.End).to_uppercase(),
					])],
				));
			}

			if Session.Root.is_some() {
				Meta.push(Element(
					"span",

					&[Class_Parts(&[
						"font-mono text-mono-sm uppercase",
					])],

					&[H::Text("ROOT Console.SESSION")],
				));
			}

			Meta.push(Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm tabular-nums",
				])],

				&[Text_Parts(&[
					&Session.Spans.len().to_string(),

					" SPAN(S) · ",

					&Session.Logs.len().to_string(),

					" LOG(S)",
				])],
			));

			Header_Inner.push(Element(
				"div",

				&[Class_Parts(&[
					"flex flex-wrap items-center gap-x-gutter-lg gap-y-gutter-xs text-light-on-surface-variant",
				])],

				&Meta,
			));

			Detail.push(Element(
				"div",

				&[Class_Parts(&[
					"flex flex-wrap items-baseline justify-between gap-gutter-md",
				])],

				&[Element(
					"div",

					&[Class_Parts(&["flex flex-col gap-gutter-xs"])],

					&Header_Inner,
				)],
			));

			let Cmds = Commands(Session);

			let mut Cmd_Children:Vec<String> = Vec::new();

			Cmd_Children.push(Element(
				"h3",

				&[Class_Parts(&[
					"font-title text-title-md text-light-on-surface uppercase",
				])],

				&[H::Text("Commands")],
			));

			if Cmds.is_empty() {
				Cmd_Children.push(Element(
					"div",

					&[Class_Parts(&[
						"font-mono text-mono-sm text-light-on-surface-variant",
					])],

					&[H::Text("no command records in this trace")],
				));
			} else {
				let mut Head_Cells:Vec<String> = Vec::new();

				for (Label, Extra) in [
					("time", ""),

					("command", ""),

					("args", ""),

					("outcome", ""),

					("duration", " text-right"),

					("error", ""),
				] {
					Head_Cells.push(Element(
						"th",

						&[
							H::Attr("scope", "col"),

							Class_Parts(&[
								"px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase",

								Extra,
							]),
						],

						&[H::Text(Label)],
					));
				}

				let Head_Row = Element(
					"tr",

					&[Class_Parts(&["bg-light-surface-container-low"])],

					&Head_Cells,
				);

				let Thead = Element("thead", &[], &[Head_Row]);

				let mut Body_Rows:Vec<String> = Vec::new();

				for Command in Cmds {
					let CommandError = Command.Outcome == "error";

					let mut Cells:Vec<String> = Vec::new();

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface-variant",
							},

							" tabular-nums",
						])],

						&[H::Text(&Clock(Command.Time))],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface",
							},
						])],

						&[H::Text(&Command.Command)],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface-variant",
							},
						])],

						&[H::Text(&Command.Args)],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface",
							},
						])],

						&[H::Text(&Command.Outcome)],
					));

					let Duration_Cell = match Command.Duration.is_empty() {
						true => Vec::new(),

						false => vec![Text_Parts(&[
							&Command.Duration,

							" ms",
						])],
					};

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface",
							},

							" tabular-nums text-right",
						])],

						&Duration_Cell,
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match CommandError {
								true => "",

								false => " text-light-on-surface-variant",
							},
						])],

						&[H::Text(match Command.Error.is_empty() {
							true => &Command.Body,

							false => &Command.Error,
						})],
					));

					Body_Rows.push(Element(
						"tr",

						&[Class_Parts(&[match CommandError {
							true => "bg-light-on-surface text-light-surface",

							false =>
								"hover:bg-light-surface-container-low transition-colors duration-state-change",
						}])],

						&Cells,
					));
				}

				let Tbody = Element("tbody", &[], &Body_Rows);

				let Table = Element(
					"table",

					&[Class_Parts(&["w-full border-collapse text-left"])],

					&[Thead, Tbody],
				);

				Cmd_Children.push(Element(
					"div",

					&[Class_Parts(&[
						"w-full overflow-x-auto bg-light-surface",
					])],

					&[Table],
				));
			}

			Detail.push(Element(
				"div",

				&[Class_Parts(&["flex flex-col gap-gutter-sm"])],

				&Cmd_Children,
			));

			let mut Logs:Vec<&LogRow> = Session.Logs.iter().collect();

			Logs.sort_by_key(|Each| Each.Time);

			let mut Log_Children:Vec<String> = Vec::new();

			Log_Children.push(Element(
				"h3",

				&[Class_Parts(&[
					"font-title text-title-md text-light-on-surface uppercase",
				])],

				&[
					H::Text("Logs "),

					Element(
						"span",

						&[Class_Parts(&[
							"font-mono text-mono-sm text-light-on-surface-variant normal-case",
						])],

						&[Text_Parts(&[
							"(",

							&Logs.len().to_string(),

							" record(s) · all services)",
						])],
					),
				],
			));

			if Logs.is_empty() {
				Log_Children.push(Element(
					"div",

					&[Class_Parts(&[
						"font-mono text-mono-sm text-light-on-surface-variant",
					])],

					&[H::Text("no log records in this trace")],
				));
			} else {
				let mut Head_Cells:Vec<String> = Vec::new();

				for Label in ["time", "severity", "service", "body"] {
					Head_Cells.push(Element(
						"th",

						&[
							H::Attr("scope", "col"),

							Class_Parts(&[
								"px-gutter-md py-gutter-sm font-mono text-mono-sm text-light-on-surface-variant uppercase",
							]),
						],

						&[H::Text(Label)],
					));
				}

				let Head_Row = Element(
					"tr",

					&[Class_Parts(&["bg-light-surface-container-low"])],

					&Head_Cells,
				);

				let Thead = Element("thead", &[], &[Head_Row]);

				let mut Body_Rows:Vec<String> = Vec::new();

				for Log in Logs {
					let LogError = Log.Severity == "ERROR";

					let mut Cells:Vec<String> = Vec::new();

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match LogError {
								true => "",

								false => " text-light-on-surface-variant",
							},

							" tabular-nums",
						])],

						&[H::Text(&Clock(Log.Time))],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",
						])],

						&[H::Text(&Log.Severity)],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",

							match LogError {
								true => "",

								false => " text-light-on-surface-variant",
							},
						])],

						&[H::Text(&Log.Service)],
					));

					Cells.push(Element(
						"td",

						&[Class_Parts(&[
							"px-gutter-md py-gutter-sm font-mono text-mono-md",
						])],

						&[H::Text(&Log.Body)],
					));

					Body_Rows.push(Element(
						"tr",

						&[Class_Parts(&[match LogError {
							true => "bg-light-on-surface text-light-surface",

							false =>
								"hover:bg-light-surface-container-low transition-colors duration-state-change",
						}])],

						&Cells,
					));
				}

				let Tbody = Element("tbody", &[], &Body_Rows);

				let Table = Element(
					"table",

					&[Class_Parts(&["w-full border-collapse text-left"])],

					&[Thead, Tbody],
				);

				Log_Children.push(Element(
					"div",

					&[Class_Parts(&[
						"w-full overflow-x-auto bg-light-surface",
					])],

					&[Table],
				));
			}

			Detail.push(Element(
				"div",

				&[Class_Parts(&["flex flex-col gap-gutter-sm"])],

				&Log_Children,
			));

			let mut Span_Header:Vec<String> = Vec::new();

			Span_Header.push(Element(
				"h3",

				&[Class_Parts(&[
					"font-title text-title-md text-light-on-surface uppercase",
				])],

				&[H::Text("Spans")],
			));

			Span_Header.push(Element(
				"span",

				&[Class_Parts(&[
					"font-mono text-mono-sm text-light-on-surface-variant tabular-nums",
				])],

				&[Text_Parts(&[
					"0.00 MS - ",

					&Millis(Session.Start, Session.End).to_uppercase(),
				])],
			));

			let SpanBase =
				std::cmp::max(1, Session.End.saturating_sub(Session.Start))

					as f64;

			let mut Span_Rows:Vec<String> = Vec::new();

			for SpanRow in &Session.Spans {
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

				let mut Depth = 0usize;

				let mut Parent = SpanRow.Parent.clone();

				while !Parent.is_empty() && Depth < 8 {
					match Session.Spans.iter().find(|Each| Each.Span == Parent)

					{
						Some(Found) => {
							Depth += 1;

							Parent = Found.Parent.clone();
						},

						None => break,
					}
				}

				let mut Span_Cells:Vec<String> = Vec::new();

				let mut Name_Children:Vec<String> = Vec::new();

				Name_Children.push(H::Text(&SpanRow.Name));

				Name_Children.push(H::Text(match SpanError {
					true => " [ERR]",

					false => "",
				}));

				Name_Children.push(Element(
					"span",

					&[Class_Parts(&["text-light-on-surface-variant"])],

					&[Text_Parts(&[" ", &SpanRow.Service])],
				));

				Span_Cells.push(Element(
					"div",

					&[
						Class_Parts(&[
							"font-mono text-mono-md text-light-on-surface truncate",
						]),

						H::Attr("title", &SpanRow.Name),

						Raw_Attr_Parts(
							"style",

							&[
								"padding-left:",

								&(Depth * 12).to_string(),

								"px",
							],
						),
					],

					&Name_Children,
				));

				let Bar = Element(
					"div",

					&[Class_Parts(&[
						"absolute top-0 bottom-0 ",

						match SpanError {
							true => "bg-light-on-surface",

							false =>
								match SpanRow.Service.as_str() {
									"land-editor-maintain" =>
										"bg-light-outline",

									"land-editor-store" =>
										"bg-light-outline-variant",

									_ => "bg-light-primary-container",
								},
						},

						" rounded-none",
					])],

					&[],
				);

				let Bar_Track = Element(
					"div",

					&[Class_Parts(&[
						"h-3 bg-light-surface-container rounded-none relative overflow-hidden",
					])],

					&[Bar],
				);

				Span_Cells.push(Element(
					"div",

					&[Class_Parts(&[
						"font-mono text-mono-sm",

						match SpanError {
							true => " text-light-on-surface",

							false => " text-light-on-surface-variant",
						},

						" text-right tabular-nums",
					])],

					&[H::Text(&Millis(SpanRow.Start, SpanRow.End))],
				));

				let mut Span_Grid_Children:Vec<String> = Span_Cells;

				if let Some(Why) = &SpanRow.Error {
					Span_Grid_Children.push(Element(
						"div",

						&[Class_Parts(&[
							"sm:col-span-3 font-mono text-mono-sm text-light-on-surface-variant pl-gutter-md",
						])],

						&[Text_Parts(&[">>> error: ", Why])],
					));
				}

				Span_Rows.push(Element(
					"div",

					&[Class_Parts(&[
						"grid grid-cols-1 sm:grid-cols-[14rem_1fr_5.5rem] items-center gap-gutter-md",
					])],

					&Span_Grid_Children,
				));
			}

			let mut Span_Section_Children:Vec<String> = Vec::new();

			Span_Section_Children.push(Element(
				"div",

				&[Class_Parts(&["flex items-center justify-between"])],

				&Span_Header,
			));

			Span_Section_Children.push(Element(
				"div",

				&[Class_Parts(&[
					"bg-light-surface py-gutter-sm flex flex-col gap-gutter-sm",
				])],

				&Span_Rows,
			));

			Detail.push(Element(
				"div",

				&[Class_Parts(&["flex flex-col gap-gutter-sm"])],

				&Span_Section_Children,
			));

			let mut Attr_Header:Vec<String> = Vec::new();

			Attr_Header.push(Element(
				"h3",

				&[Class_Parts(&[
					"font-title text-title-md text-light-on-surface uppercase",
				])],

				&[H::Text("Span Attributes")],

#[cfg(test)]
mod Compare_Test {
	use super::*;

/// Escapes HTML special characters in text.
fn Old_Old_Escape(Text:&str) -> String {
	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

/// Percent-encodes a query value, using `+` for spaces.
fn Old_Old_Query_Encode(Text:&str) -> String {
	let mut Out = String::new();

	for Byte in Text.bytes() {
		match Byte {
			b'A'..=b'Z'
			| b'a'..=b'z'
			| b'0'..=b'9'
			| b'-'
			| b'_'
			| b'.'
			| b'~' => {
				Out.push(Byte as char);
			},

			b' ' => Out.push('+'),

			_ => Out.push_str(&format!("%{:02X}", Byte)),
		}
	}

	Out
}

/// Renders the full console page body for the ordered sessions, current
/// selection and filter.
fn Old_Render_Main(
	Ordered:&[Session],

	Current:Option<&Session>,

	Filter:&str,
) -> String {
	let TotalSessions = Ordered.len();

	let mut TotalCommands = 0usize;

	let mut OkCount = 0usize;

	let mut ErrCount = 0usize;

	let mut TotalSpans = 0usize;

	let mut RootCount = 0usize;

	let mut TotalDuration = 0u64;

	let mut StoreSpans = 0usize;

	let mut RestSpans = 0usize;

	for Session in Ordered {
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

	let mut Out = String::from(
		"<div class=\"min-h-[1024px] flex flex-col bg-light-surface max-w-7xl \
		 mx-auto px-gutter-xl py-gutter-xl gap-gutter-xl\">",
	);

	Out.push_str(&format!(
		"<section aria-label=\"Telemetry overview\" class=\"grid grid-cols-2 \
		 lg:grid-cols-4 gap-gutter-xl py-gutter-sm\"><div class=\"flex \
		 flex-col gap-gutter-xs\"><span class=\"font-mono text-mono-sm \
		 text-light-on-surface-variant uppercase\">ACTIVE \
		 ConsoleS</span><span class=\"font-headline text-headline-lg \
		 text-light-on-surface tabular-nums\">{:02}</span><span \
		 class=\"font-mono text-mono-sm \
		 text-light-on-surface-variant\">LAND-Console \
		 ··················</span></div>",
		TotalSessions
	));

	Out.push_str(&format!(
		"<div class=\"flex flex-col gap-gutter-xs\"><span class=\"font-mono \
		 text-mono-sm text-light-on-surface-variant uppercase\">COMMANDS \
		 EMITTED</span><span class=\"font-headline text-headline-lg \
		 text-light-on-surface tabular-nums\">{}</span><span \
		 class=\"font-mono text-mono-sm text-light-on-surface-variant \
		 tabular-nums\">{:02} OK / {:02} ERR ·············</span></div>",
		TotalCommands, OkCount, ErrCount
	));

	Out.push_str(&format!(
		"<div class=\"flex flex-col gap-gutter-xs\"><span class=\"font-mono \
		 text-mono-sm text-light-on-surface-variant uppercase\">SPANS \
		 CAPTURED</span><span class=\"font-headline text-headline-lg \
		 text-light-on-surface tabular-nums\">{}</span><span \
		 class=\"font-mono text-mono-sm text-light-on-surface-variant\">ROOT \
		 {} · STORE {} · REST {} ·········</span></div>",
		TotalSpans, RootCount, StoreSpans, RestSpans
	));

	Out.push_str(&format!(
		"<div class=\"flex flex-col gap-gutter-xs\"><span class=\"font-mono \
		 text-mono-sm text-light-on-surface-variant uppercase\">MEAN \
		 DURATION</span><span class=\"font-headline text-headline-lg \
		 text-light-on-surface tabular-nums\">{:.2} MS</span><span \
		 class=\"font-mono text-mono-sm text-light-on-surface-variant \
		 tabular-nums\">CLOCK {} ·············</span></div></section>",
		MeanMs, ClockNow
	));

	let Filter_Query = Old_Query_Encode(Filter);

	let mut Stream:Vec<(u64, String, CommandRow)> = Vec::new();

	for Session in Ordered {
		for Command in Commands(Session) {
			Stream.push((Command.Time, Session.Trace.clone(), Command));
		}
	}

	Stream.sort_by_key(|(Time, ..)| std::cmp::Reverse(*Time));

	Stream.truncate(12);

	Out.push_str(
		"<section aria-label=\"Live Console stream\" class=\"flex flex-col \
		 gap-gutter-sm\">",
	);

	Out.push_str(&format!(
		"<div class=\"flex items-center justify-between\"><h2 \
		 class=\"font-headline text-headline-md text-light-on-surface \
		 uppercase\">Live Console Stream</h2><span class=\"font-mono \
		 text-mono-sm text-light-on-surface-variant tabular-nums\">TAIL -F · \
		 {} COMMAND(S)</span></div><div class=\"border-2 \
		 border-light-on-surface bg-light-surface p-gutter-lg flex flex-col \
		 gap-gutter-xs font-mono text-mono-md\">",
		TotalCommands
	));

	if Stream.is_empty() {
		Out.push_str(
			"<div class=\"font-mono text-mono-sm \
			 text-light-on-surface-variant\">waiting for commands <span \
			 class=\"text-light-on-surface\">▌</span></div>",
		);
	}

	for (Time, Trace, Command) in &Stream {
		let CommandError = Command.Outcome == "error";

		let Short:String = Trace.chars().take(8).collect();

		let Timing = match Command.Duration.is_empty() {
			true => {
				match CommandError {
					true => String::from("ERR"),

					false => String::from("OK"),
				}
			},

			false => {
				format!(
					"{} · {} ms",

					match CommandError {
						true => "ERR",

						false => "OK",
					},

					Old_Escape(&Command.Duration)
				)
			},
		};

		Out.push_str(&format!(
			"<div class=\"flex items-baseline justify-between \
			 gap-gutter-md{}\"><span class=\"font-mono text-mono-md{}\"><a \
			 href=\"/?session={}&filter={}\" \
			 class=\"text-light-on-surface-variant hover:underline\">{} · {} \
			 </a>land&gt; {} {}</span><span class=\"font-mono text-mono-sm \
			 tabular-nums shrink-0{}\">{}</span></div>",
			match CommandError {
				true => " bg-light-on-surface text-light-surface px-gutter-xs",

				false => "",
			},

			match CommandError {
				true => "",

				false => " text-light-on-surface",
			},

			Old_Escape(Trace),

			Filter_Query,

			Clock(*Time),

			Old_Escape(&Short),

			Old_Escape(&Command.Command),

			Old_Escape(&Command.Args),

			match CommandError {
				true => "",

				false => " text-light-on-surface-variant",
			},

			Timing
		));

		if CommandError && !Command.Error.is_empty() {
			Out.push_str(&format!(
				"<div class=\"pl-gutter-lg font-mono text-mono-sm \
				 text-light-on-surface-variant\">&gt;&gt;&gt; {}</div>",
				Old_Escape(&Command.Error)
			));
		}
	}

	Out.push_str("</div></section>");

	Out.push_str(
		"<section aria-label=\"Live Console terminals\" class=\"flex flex-col \
		 gap-gutter-lg\"><div class=\"flex items-center justify-between\"><h2 \
		 class=\"font-headline text-headline-md text-light-on-surface \
		 uppercase\">Console Specimen Plates</h2><span class=\"font-mono \
		 text-mono-sm text-light-on-surface-variant tabular-nums\">INDEX 01-",
	);

	Out.push_str(&format!(
		"{:02} / OTLP STREAM</span></div><ol id=\"sessions\" class=\"grid \
		 grid-cols-1 lg:grid-cols-2 gap-gutter-xl\">",
		TotalSessions
	));

	for (Index, Session) in Ordered.iter().enumerate() {
		let Active =
			Current.map(|Each| Each.Trace == Session.Trace).unwrap_or(false);

		let Error = Is_Error(Session);

		let Cmds = Commands(Session);

		Out.push_str("<li class=\"flex flex-col gap-gutter-sm\">");

		Out.push_str(&format!(
			"<div class=\"flex items-center justify-between \
			 gap-gutter-sm\"><div class=\"flex items-center \
			 gap-gutter-sm\"><svg aria-hidden=\"true\" width=\"14\" \
			 height=\"14\" viewBox=\"0 0 14 14\" fill=\"none\" \
			 class=\"text-light-on-surface\"><circle cx=\"7\" cy=\"7\" \
			 r=\"5\" stroke=\"currentColor\" \
			 stroke-width=\"1.2\"></circle><path d=\"M7 0V14M0 7H14\" \
			 stroke=\"currentColor\" stroke-width=\"1.2\"></path></svg><span \
			 class=\"font-mono text-mono-sm text-light-on-surface \
			 uppercase\">{}</span></div><div aria-hidden=\"true\" \
			 class=\"flex items-center gap-0.5\"><span class=\"w-2 h-2.5 \
			 bg-light-surface-container-high\"></span><span class=\"w-2 h-2.5 \
			 bg-light-outline-variant\"></span><span class=\"w-2 h-2.5 \
			 bg-light-outline\"></span><span class=\"w-2 h-2.5 \
			 bg-light-on-surface\"></span></div><span class=\"font-mono \
			 text-mono-sm text-light-on-surface-variant tabular-nums\">PL. \
			 {:02} / {}</span></div>",
			Old_Escape(&Session.Service.to_uppercase()),

			Index + 1,

			match Index % 4 {
				0 => "A",
				1 => "B",
				2 => "C",
				_ => "D",
			}
		));

		Out.push_str(&format!(
			"<a href=\"/?session={}&filter={}\" class=\"block \
			 bg-light-surface border-2 {} hover:border-light-on-surface \
			 rounded-none p-gutter-lg transition-colors \
			 duration-state-change\">",
			Old_Escape(&Session.Trace),

			Filter_Query,

			match Active {
				true => "border-light-on-surface",

				false => "border-light-outline",
			}
		));

		Out.push_str(
			"<div class=\"flex flex-col gap-gutter-xs font-mono \
			 text-mono-md\">",
		);

		if Cmds.is_empty() {
			Out.push_str(
				"<div class=\"font-mono text-mono-sm \
				 text-light-on-surface-variant\">no commands</div>",
			);
		}

		for Command in Cmds.iter().take(6) {
			let CommandError = Command.Outcome == "error";

			let Line = format!(
				"land&gt; {} {}",

				Old_Escape(&Command.Command),

				Old_Escape(&Command.Args)
			);

			let Timing = match Command.Duration.is_empty() {
				true => {
					match CommandError {
						true => String::from("ERR"),

						false => String::from("OK"),
					}
				},

				false => {
					format!(
						"{} · {} ms",

						match CommandError {
							true => "ERR",

							false => "OK",
						},

						Old_Escape(&Command.Duration)
					)
				},
			};

			Out.push_str(&format!(
				"<div class=\"flex items-baseline justify-between \
				 gap-gutter-md{}\"><span class=\"font-mono \
				 text-mono-md{}\">{}</span><span class=\"font-mono \
				 text-mono-sm tabular-nums shrink-0{}\">{}</span></div>",
				match CommandError {
					true =>
						" bg-light-on-surface text-light-surface px-gutter-xs",

					false => "",
				},

				match CommandError {
					true => "",

					false => " text-light-on-surface",
				},

				Line,

				match CommandError {
					true => "",

					false => " text-light-on-surface-variant",
				},

				Timing
			));

			if CommandError && !Command.Error.is_empty() {
				Out.push_str(&format!(
					"<div class=\"pl-gutter-lg font-mono text-mono-sm \
					 text-light-on-surface-variant\">&gt;&gt;&gt; {}</div>",
					Old_Escape(&Command.Error)
				));
			}
		}

		Out.push_str("</div></a>");

		Out.push_str(
			"<div class=\"flex flex-col gap-gutter-xs\"><div class=\"flex \
			 items-baseline justify-between gap-gutter-sm\">",
		);

		Out.push_str(&format!(
			"<a href=\"/?session={}&filter={}\" class=\"font-headline \
			 text-headline-md text-light-on-surface uppercase \
			 hover:underline\">SESSION {}</a><span class=\"font-mono \
			 text-mono-sm {} tabular-nums\">Nº {:02} · {}</span></div>",
			Old_Escape(&Session.Trace),

			Filter_Query,

			Old_Escape(
				&Session
					.Trace
					.chars()
					.take(8)
					.collect::<String>()
					.to_uppercase()
			),

			match Error {
				true => "text-light-on-surface",

				false => "text-light-on-surface-variant",
			},

			Index + 1,

			match Error {
				true => "ERR",

				false =>
					match Active {
						true => "ACTIVE",

						false => "OK",
					},
			}
		));

		Out.push_str(&format!(
			"<div class=\"flex items-center justify-between gap-gutter-sm \
			 text-light-on-surface-variant font-mono text-mono-sm \
			 tabular-nums\"><span>{} CMD / {} SPAN \
			 ······················</span><span>{} · \
			 {}</span></div></div></li>",
			Cmds.len(),

			Session.Spans.len(),

			match Session.Start > 0 {
				true => Clock(Session.Start),

				false => String::from("--:--:--"),
			},

			match Session.End > Session.Start {
				true => Millis(Session.Start, Session.End),

				false => String::from("0.00 ms"),
			}
		));
	}

	Out.push_str("</ol>");

	if Ordered.is_empty() {
		Out.push_str(
			"<div class=\"font-mono text-mono-sm \
			 text-light-on-surface-variant\">waiting for telemetry...</div>",
		);
	}

	Out.push_str("</section>");

	Out.push_str(
		"<section id=\"detail\" aria-label=\"Selected session trace \
		 inspector\" class=\"flex flex-col gap-gutter-xl pt-gutter-md\">",
	);

	match Current {
		None => {
			Out.push_str(
				"<div class=\"font-mono text-mono-sm \
				 text-light-on-surface-variant\">Sessions appear when a \
				 Console emits telemetry (telemetry on) or another Element \
				 emits with ConsoleTelemetry=on.</div>",
			)
		},

		Some(Session) => {
			Out.push_str(
				"<div class=\"flex flex-wrap items-baseline justify-between \
				 gap-gutter-md\"><div class=\"flex flex-col gap-gutter-xs\">",
			);

			Out.push_str(&format!(
				"<h2 class=\"font-headline text-headline-md \
				 text-light-on-surface uppercase\">Selected Session · <span \
				 class=\"font-mono text-mono-md text-light-on-surface-variant \
				 break-all\">{}</span></h2>",
				Old_Escape(&Session.Trace.to_uppercase())
			));

			Out.push_str(&format!(
				"<div class=\"flex flex-wrap items-center gap-x-gutter-lg \
				 gap-y-gutter-xs text-light-on-surface-variant\"><span \
				 class=\"font-mono text-mono-sm text-light-on-surface \
				 uppercase\">{}</span>",
				Old_Escape(&Session.Service.to_uppercase())
			));

			if Session.Start > 0 {
				Out.push_str(&format!(
					"<span class=\"font-mono text-mono-sm \
					 tabular-nums\">STARTED {}</span>",
					Clock(Session.Start)
				));
			}

			if Session.End > Session.Start {
				Out.push_str(&format!(
					"<span class=\"font-mono text-mono-sm \
					 tabular-nums\">DURATION {}</span>",
					Millis(Session.Start, Session.End).to_uppercase()
				));
			}

			if Session.Root.is_some() {
				Out.push_str(
					"<span class=\"font-mono text-mono-sm uppercase\">ROOT \
					 Console.SESSION</span>",
				);
			}

			Out.push_str(&format!(
				"<span class=\"font-mono text-mono-sm tabular-nums\">{} \
				 SPAN(S) · {} LOG(S)</span></div></div></div>",
				Session.Spans.len(),

				Session.Logs.len()
			));

			Out.push_str(
				"<div class=\"flex flex-col gap-gutter-sm\"><h3 \
				 class=\"font-title text-title-md text-light-on-surface \
				 uppercase\">Commands</h3>",
			);

			let Cmds = Commands(Session);

			if Cmds.is_empty() {
				Out.push_str(
					"<div class=\"font-mono text-mono-sm \
					 text-light-on-surface-variant\">no command records in \
					 this trace</div>",
				);
			} else {
				Out.push_str(
					"<div class=\"w-full overflow-x-auto \
					 bg-light-surface\"><table class=\"w-full border-collapse \
					 text-left\"><thead><tr \
					 class=\"bg-light-surface-container-low\"><th \
					 scope=\"col\" class=\"px-gutter-md py-gutter-sm \
					 font-mono text-mono-sm text-light-on-surface-variant \
					 uppercase\">time</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant \
					 uppercase\">command</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant uppercase\">args</th><th \
					 scope=\"col\" class=\"px-gutter-md py-gutter-sm \
					 font-mono text-mono-sm text-light-on-surface-variant \
					 uppercase\">outcome</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant uppercase \
					 text-right\">duration</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant \
					 uppercase\">error</th></tr></thead><tbody>",
				);

				for Command in Cmds {
					let CommandError = Command.Outcome == "error";

					Out.push_str(&format!(
						"<tr class=\"{}\"><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md{} \
						 tabular-nums\">{}</td><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md{}\">{}</td><td \
						 class=\"px-gutter-md py-gutter-sm font-mono \
						 text-mono-md{}\">{}</td><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md{}\">{}</td><td \
						 class=\"px-gutter-md py-gutter-sm font-mono \
						 text-mono-md{} tabular-nums text-right\">{}</td><td \
						 class=\"px-gutter-md py-gutter-sm font-mono \
						 text-mono-md{}\">{}</td></tr>",
						match CommandError {
							true => "bg-light-on-surface text-light-surface",

							false =>
								"hover:bg-light-surface-container-low \
								 transition-colors duration-state-change",
						},

						match CommandError {
							true => "",

							false => " text-light-on-surface-variant",
						},

						Clock(Command.Time),

						match CommandError {
							true => "",

							false => " text-light-on-surface",
						},

						Old_Escape(&Command.Command),

						match CommandError {
							true => "",

							false => " text-light-on-surface-variant",
						},

						Old_Escape(&Command.Args),

						match CommandError {
							true => "",

							false => " text-light-on-surface",
						},

						Old_Escape(&Command.Outcome),

						match CommandError {
							true => "",

							false => " text-light-on-surface",
						},

						match Command.Duration.is_empty() {
							true => String::new(),

							false =>
								format!("{} ms", Old_Escape(&Command.Duration)),
						},

						match CommandError {
							true => "",

							false => " text-light-on-surface-variant",
						},

						Old_Escape(match Command.Error.is_empty() {
							true => &Command.Body,

							false => &Command.Error,
						})
					));
				}

				Out.push_str("</tbody></table></div>");
			}

			Out.push_str("</div>");

			let mut Logs:Vec<&LogRow> = Session.Logs.iter().collect();

			Logs.sort_by_key(|Each| Each.Time);

			Out.push_str(&format!(
				"<div class=\"flex flex-col gap-gutter-sm\"><h3 \
				 class=\"font-title text-title-md text-light-on-surface \
				 uppercase\">Logs <span class=\"font-mono text-mono-sm \
				 text-light-on-surface-variant normal-case\">({} record(s) · \
				 all services)</span></h3>",
				Logs.len()
			));

			if Logs.is_empty() {
				Out.push_str(
					"<div class=\"font-mono text-mono-sm \
					 text-light-on-surface-variant\">no log records in this \
					 trace</div>",
				);
			} else {
				Out.push_str(
					"<div class=\"w-full overflow-x-auto \
					 bg-light-surface\"><table class=\"w-full border-collapse \
					 text-left\"><thead><tr \
					 class=\"bg-light-surface-container-low\"><th \
					 scope=\"col\" class=\"px-gutter-md py-gutter-sm \
					 font-mono text-mono-sm text-light-on-surface-variant \
					 uppercase\">time</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant \
					 uppercase\">severity</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant \
					 uppercase\">service</th><th scope=\"col\" \
					 class=\"px-gutter-md py-gutter-sm font-mono text-mono-sm \
					 text-light-on-surface-variant \
					 uppercase\">body</th></tr></thead><tbody>",
				);

				for Log in Logs {
					let LogError = Log.Severity == "ERROR";

					Out.push_str(&format!(
						"<tr class=\"{}\"><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md{} \
						 tabular-nums\">{}</td><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md\">{}</td><td \
						 class=\"px-gutter-md py-gutter-sm font-mono \
						 text-mono-md{}\">{}</td><td class=\"px-gutter-md \
						 py-gutter-sm font-mono text-mono-md\">{}</td></tr>",
						match LogError {
							true => "bg-light-on-surface text-light-surface",

							false =>
								"hover:bg-light-surface-container-low \
								 transition-colors duration-state-change",
						},

						match LogError {
							true => "",

							false => " text-light-on-surface-variant",
						},

						Clock(Log.Time),

						Old_Escape(&Log.Severity),

						match LogError {
							true => "",

							false => " text-light-on-surface-variant",
						},

						Old_Escape(&Log.Service),

						Old_Escape(&Log.Body)
					));
				}

				Out.push_str("</tbody></table></div>");
			}

			Out.push_str("</div>");

			Out.push_str(&format!(
				"<div class=\"flex flex-col gap-gutter-sm\"><div class=\"flex \
				 items-center justify-between\"><h3 class=\"font-title \
				 text-title-md text-light-on-surface \
				 uppercase\">Spans</h3><span class=\"font-mono text-mono-sm \
				 text-light-on-surface-variant tabular-nums\">0.00 MS - \
				 {}</span></div><div class=\"bg-light-surface py-gutter-sm \
				 flex flex-col gap-gutter-sm\">",
				Millis(Session.Start, Session.End).to_uppercase()
			));

			let SpanBase =
				std::cmp::max(1, Session.End.saturating_sub(Session.Start))

					as f64;

			for SpanRow in &Session.Spans {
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

				let mut Depth = 0usize;

				let mut Parent = SpanRow.Parent.clone();

				while !Parent.is_empty() && Depth < 8 {
					match Session.Spans.iter().find(|Each| Each.Span == Parent)

					{
						Some(Found) => {
							Depth += 1;

							Parent = Found.Parent.clone();
						},

						None => break,
					}
				}

				Out.push_str(&format!(
					"<div class=\"grid grid-cols-1 \
					 sm:grid-cols-[14rem_1fr_5.5rem] items-center \
					 gap-gutter-md\"><div class=\"font-mono text-mono-md \
					 text-light-on-surface truncate\" title=\"{}\" \
					 style=\"padding-left:{}px\">{}{}<span \
					 class=\"text-light-on-surface-variant\"> \
					 {}</span></div><div class=\"h-3 \
					 bg-light-surface-container rounded-none relative \
					 overflow-hidden\"><div class=\"absolute top-0 bottom-0 \
					 {} rounded-none\" style=\"left: {:.2}%; width: \
					 {:.2}%;\"></div></div><div class=\"font-mono \
					 text-mono-sm{} text-right tabular-nums\">{}</div>",
					Old_Escape(&SpanRow.Name),

					Depth * 12,

					Old_Escape(&SpanRow.Name),

					match SpanError {
						true => " [ERR]",

						false => "",
					},

					Old_Escape(&SpanRow.Service),

					match SpanError {
						true => "bg-light-on-surface",

						false =>
							match SpanRow.Service.as_str() {
								"land-editor-maintain" => "bg-light-outline",

								"land-editor-store" =>
									"bg-light-outline-variant",

								_ => "bg-light-primary-container",
							},
					},

					Left,

					Width,

					match SpanError {
						true => " text-light-on-surface",

						false => " text-light-on-surface-variant",
					},

					Millis(SpanRow.Start, SpanRow.End)
				));

				if let Some(Why) = &SpanRow.Error {
					Out.push_str(&format!(
						"<div class=\"sm:col-span-3 font-mono text-mono-sm \
						 text-light-on-surface-variant \
						 pl-gutter-md\">&gt;&gt;&gt; error: {}</div>",
						Old_Escape(Why)
					));
				}

				Out.push_str("</div>");
			}

			Out.push_str("</div></div>");

			Out.push_str(
				"<div class=\"flex flex-col gap-gutter-sm\"><div class=\"flex \
				 items-center justify-between\"><h3 class=\"font-title \
				 text-title-md text-light-on-surface uppercase\">Span \
				 Attributes</h3><span class=\"font-mono text-mono-sm \
				 text-light-on-surface-variant\">NATIVE &lt;DETAILS&gt; · \
				 ZERO JS</span></div><div class=\"flex flex-col \
				 gap-gutter-xs\">",
			);

			for SpanRow in &Session.Spans {
				let SpanError = SpanRow.Error.is_some() || SpanRow.Status == 2;

				Out.push_str(&format!(
					"<details class=\"group bg-light-surface-container-low \
					 rounded-none px-gutter-md py-gutter-sm\"><summary \
					 class=\"flex items-center justify-between cursor-pointer \
					 list-none select-none text-light-on-surface\"><span \
					 class=\"font-mono text-mono-md\">{} · {}{}</span><span \
					 aria-hidden=\"true\" class=\"material-symbols-outlined \
					 text-light-on-surface-variant text-title-md \
					 group-open:rotate-180 transition-transform \
					 duration-surface-enter\">expand_more</span></\
					 summary><div class=\"mt-gutter-sm pt-gutter-sm flex \
					 flex-col gap-gutter-xs\">",
					Old_Escape(&SpanRow.Name),

					Old_Escape(&SpanRow.Span.chars().take(8).collect::<String>()),

					match SpanError {
						true => " [ERR]",

						false => "",
					}
				));

				for (Key, Value) in &SpanRow.Attributes {
					Out.push_str(&format!(
						"<div class=\"font-mono text-mono-sm {}\">{}: {}</div>",

						match Key == "repl.error" || Key == "error" {
							true => "text-light-on-surface",

							false => "text-light-on-surface-variant",
						},

						Old_Escape(Key),

						Old_Escape(Value)
					));
				}

				Out.push_str("</div></details>");
			}

			Out.push_str("</div></div>");
		},
	}

	Out.push_str("</section></div>");

	Out
}



	fn Sample() -> Vec<Session> {
		let mut First = Session {
			Trace: String::from("abc123&def<4"),
			Service: String::from("land-editor-maintain"),
			Start: 1_000_000_000,
			End: 5_500_000_000,
			..Session::default()
		};

		First.Spans.push(SpanRow {
			Name: String::from("repl.session"),
			Service: String::from("land-editor-maintain"),
			Trace: First.Trace.clone(),
			Span: String::from("spanroot123456"),
			Parent: String::new(),
			Start: 1_000_000_000,
			End: 5_500_000_000,
			Status: 0,
			Error: None,
			Attributes: vec![(String::from("repl.command"), String::from("open"))],
		});

		First.Spans.push(SpanRow {
			Name: String::from("bad <span> & err"),
			Service: String::from("land-editor-store"),
			Trace: First.Trace.clone(),
			Span: String::from("spanchild123456"),
			Parent: String::from("spanroot123456"),
			Start: 2_000_000_000,
			End: 3_000_000_000,
			Status: 2,
			Error: Some(String::from("boom & <bad>")),
			Attributes: vec![
				(String::from("error"), String::from("boom & <bad>")),
				(String::from("other"), String::from("value")),
			],
		});

		First.Root = Some(First.Spans[0].clone());

		First.Logs.push(LogRow {
			Service: String::from("land-editor-maintain"),
			Body: String::from("repl open foo.rs"),
			Severity: String::from("INFO"),
			Time: 2_100_000_000,
			Trace: First.Trace.clone(),
			Span: String::from("spanroot123456"),
			Attributes: vec![
				(String::from("repl.command"), String::from("open")),
				(String::from("repl.args"), String::from("foo<&>.rs")),
				(String::from("repl.outcome"), String::from("ok")),
				(String::from("repl.duration_ms"), String::from("12")),
			],
		});

		First.Logs.push(LogRow {
			Service: String::from("land-editor-store"),
			Body: String::from("repl fail"),
			Severity: String::from("ERROR"),
			Time: 2_200_000_000,
			Trace: First.Trace.clone(),
			Span: String::from("spanchild123456"),
			Attributes: vec![
				(String::from("repl.command"), String::from("fail")),
				(String::from("repl.args"), String::from("--x")),
				(String::from("repl.outcome"), String::from("error")),
				(String::from("repl.error"), String::from("bad & <thing>")),
			],
		});

		let mut Second = Session {
			Trace: String::from("trace2"),
			Service: String::from("land-editor-rest"),
			Start: 0,
			End: 0,
			..Session::default()
		};

		Second.Logs.push(LogRow {
			Service: String::from("land-editor-rest"),
			Body: String::from("repl status"),
			Severity: String::from("INFO"),
			Time: 3_000_000_000,
			Trace: String::from("trace2"),
			Span: String::new(),
			Attributes: vec![],
		});

		vec![First, Second]
	}

	#[test]
	fn Render_Matches_Original() {
		let Ordered = Sample();

		for Current in [None, Some(&Ordered[0]), Some(&Ordered[1])] {
			for Filter in ["", "open", "a&b <c>", "zzz"] {
				let New = Render_Main(&Ordered, Current, Filter);

				let Old = Old_Render_Main(&Ordered, Current, Filter);

				if New != Old {
					let At = New.bytes().zip(Old.bytes()).position(|(A, B)| A != B).unwrap_or(New.len().min(Old.len()));

					panic!("mismatch at {At}:\nNEW {:?}\nOLD {:?}", &New[At.saturating_sub(100)..(At+200).min(New.len())], &Old[At.saturating_sub(100)..(At+200).min(Old.len())]);
				}
			}
		}

		let Empty: Vec<Session> = Vec::new();

		assert_eq!(Render_Main(&Empty, None, ""), Old_Render_Main(&Empty, None, ""));
	}
}
