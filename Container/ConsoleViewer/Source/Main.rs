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
const TAILWIND:&str = r#"
globalThis.tailwind = globalThis.tailwind || {};

globalThis.tailwind.config = {

  darkMode: 'class',

  theme: {
    extend: {
      colors: {
        'light-primary': '#0057C2',

        'light-on-primary': '#FFFFFF',

        'light-primary-container': '#2C70E2',

        'light-on-primary-container': '#FEFCFF',

        'light-secondary': '#006C4B',

        'light-on-secondary': '#FFFFFF',

        'light-secondary-container': '#64F9BC',

        'light-on-secondary-container': '#00714E',

        'light-tertiary': '#8C4B00',

        'light-on-tertiary': '#FFFFFF',

        'light-tertiary-container': '#B06000',

        'light-on-tertiary-container': '#FFFBFF',

        'light-error': '#A83639',

        'light-on-error': '#FFFFFF',

        'light-error-container': '#FFDAD8',

        'light-on-error-container': '#881D24',

        'light-background': '#FFFFFF',

        'light-on-background': '#161C27',

        'light-surface': '#FFFFFF',

        'light-surface-dim': '#E2E8F0',

        'light-surface-bright': '#FFFFFF',

        'light-surface-container-lowest': '#FFFFFF',

        'light-surface-container-low': '#F8FAFC',

        'light-surface-container': '#F1F5F9',

        'light-surface-container-high': '#E2E8F0',

        'light-surface-container-highest': '#CBD5E1',

        'light-on-surface': '#161C27',

        'light-surface-variant': '#F1F5F9',

        'light-on-surface-variant': '#424753',

        'light-outline': '#5A5F6B',

        'light-outline-variant': '#9BA1AE',

        'light-ok': '#006C4B',

        'light-on-ok': '#FFFFFF',

        'light-ok-container': '#68FCBF',

        'light-on-ok-container': '#002114',

        'light-warning': '#795900',

        'light-on-warning': '#FFFFFF',

        'light-warning-container': '#FFDF9F',

        'light-on-warning-container': '#261A00',
      },

      borderRadius: {
        'sm': '0px',

        'DEFAULT': '0px',

        'md': '0px',

        'lg': '0px',

        'full': '9999px',
      },

      spacing: {
        'gutter-xs': '4px',

        'gutter-sm': '8px',

        'gutter-md': '12px',

        'gutter-lg': '16px',

        'gutter-xl': '24px',

        'section': '24px',

        'page-margin': '16px',
      },

      fontFamily: {
        'headline': ['"Afacad Flux"', 'sans-serif'],

        'title': ['"Instrument Sans"', 'sans-serif'],

        'body': ['"Instrument Sans"', 'sans-serif'],

        'label': ['"Instrument Sans"', 'sans-serif'],

        'mono': ['"Source Code Pro"', 'monospace'],
      },

      fontSize: {
        'headline-lg': ['24px', { lineHeight: '30px', letterSpacing: '-0.25px', fontWeight: '600' }],

        'headline-md': ['18px', { lineHeight: '24px', letterSpacing: '0px', fontWeight: '600' }],

        'title-md': ['14px', { lineHeight: '20px', letterSpacing: '0px', fontWeight: '600' }],

        'body-md': ['13px', { lineHeight: '18px', letterSpacing: '0px', fontWeight: '400' }],

        'label-md': ['12px', { lineHeight: '16px', letterSpacing: '0.1px', fontWeight: '500' }],

        'label-sm': ['11px', { lineHeight: '14px', letterSpacing: '0.2px', fontWeight: '500' }],

        'mono-md': ['13px', { lineHeight: '18px', letterSpacing: '0px', fontWeight: '400' }],

        'mono-sm': ['11px', { lineHeight: '16px', letterSpacing: '0px', fontWeight: '500' }],
      },

      transitionDuration: {
        'state-change': '100ms',

        'surface-enter': '150ms',
      },

      transitionDelay: {
        'state-change': '0ms',

        'surface-enter': '0ms',
      },

      transitionTimingFunction: {
        'state-change': 'ease-out',

        'surface-enter': 'cubic-bezier(0.2, 0, 0, 1)',
      },
    },
  },
};

if (typeof module !== 'undefined') module.exports = globalThis.tailwind.config;

"#;

/// Minimal page CSS for Material Symbols icons and hidden elements.
const CSS:&str = r#"
.material-symbols-outlined { display: inline-block; width: 1em; height: 1em; line-height: 1 !important; box-sizing: content-box; overflow: hidden; white-space: nowrap; direction: ltr; vertical-align: middle; }

[hidden] { display: none !important; }

"#;

/// Escapes HTML special characters in text.
fn Escape(Text:&str) -> String {
	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
}

/// Percent-encodes a query value, using `+` for spaces.
fn Query_Encode(Text:&str) -> String {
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

	let Filter_Query = Query_Encode(Filter);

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
					Escape(&Command.Duration)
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
			Escape(Trace),
			Filter_Query,
			Clock(*Time),
			Escape(&Short),
			Escape(&Command.Command),
			Escape(&Command.Args),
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
				Escape(&Command.Error)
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
			Escape(&Session.Service.to_uppercase()),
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
			Escape(&Session.Trace),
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
				Escape(&Command.Command),
				Escape(&Command.Args)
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
						Escape(&Command.Duration)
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
					Escape(&Command.Error)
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
			Escape(&Session.Trace),
			Filter_Query,
			Escape(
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
				Escape(&Session.Trace.to_uppercase())
			));

			Out.push_str(&format!(
				"<div class=\"flex flex-wrap items-center gap-x-gutter-lg \
				 gap-y-gutter-xs text-light-on-surface-variant\"><span \
				 class=\"font-mono text-mono-sm text-light-on-surface \
				 uppercase\">{}</span>",
				Escape(&Session.Service.to_uppercase())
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
						Escape(&Command.Command),
						match CommandError {
							true => "",

							false => " text-light-on-surface-variant",
						},
						Escape(&Command.Args),
						match CommandError {
							true => "",

							false => " text-light-on-surface",
						},
						Escape(&Command.Outcome),
						match CommandError {
							true => "",

							false => " text-light-on-surface",
						},
						match Command.Duration.is_empty() {
							true => String::new(),

							false =>
								format!("{} ms", Escape(&Command.Duration)),
						},
						match CommandError {
							true => "",

							false => " text-light-on-surface-variant",
						},
						Escape(match Command.Error.is_empty() {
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
						Escape(&Log.Severity),
						match LogError {
							true => "",

							false => " text-light-on-surface-variant",
						},
						Escape(&Log.Service),
						Escape(&Log.Body)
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
					Escape(&SpanRow.Name),
					Depth * 12,
					Escape(&SpanRow.Name),
					match SpanError {
						true => " [ERR]",

						false => "",
					},
					Escape(&SpanRow.Service),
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
						Escape(Why)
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
					Escape(&SpanRow.Name),
					Escape(&SpanRow.Span.chars().take(8).collect::<String>()),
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
						Escape(Key),
						Escape(Value)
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

/// Query-string parameters for the home page.
#[query_params]
struct Query {
	/// Optional session filter text.
	filter:Option<String>,

	/// Optional selected trace id.
	session:Option<String>,
}

/// Starts the Topcoat server with the discovered router and asset bundle.
#[tokio::main]
async fn main() {
	let Router = module_router!()
		.discover()
		.assets(AssetBundle::load().expect("asset bundle"))
		.layer(RuntimeLayer::new())
		.build();

	topcoat::start(Router).await.unwrap();
}

/// Home page handler rendering the live console shell.
#[page]
async fn home(cx:&Cx) -> Result<impl View> {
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
							(Unescaped::new_unchecked(Render_Main(&Ordered, Current.as_ref(), &Filter)))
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
async fn logs(cx:&Cx, Body:Bytes) -> Result<String> {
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
async fn traces(cx:&Cx, Body:Bytes) -> Result<String> {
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
