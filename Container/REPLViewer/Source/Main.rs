//! # REPLViewer: live web view of the REPL telemetry pipe
//!
//! ## What this is
//!
//! A Topcoat + Tokio service that receives OTLP JSON over HTTP from the
//! collector (`POST /v1/traces`, `POST /v1/logs`), keeps the sessions in
//! Rust state, and renders the page server-side. Live updates are pushed by
//! Topcoat's `live!` runtime; there is no hand-written JavaScript.
//!
//! ## Why it exists
//!
//! The REPL emits one span and one log record per command. Watching them
//! arrive as they are written shows each prompted command and its trace
//! without a terminal or an external dashboard.
//!
//! ## What it refuses
//!
//! - A filesystem dependency: nothing is read from disk.
//! - Hand-written client logic: grouping, filtering and rendering are Rust.
//! - A product dependency: this crate lives under `Container/` and is built
//!   only for the internal compose stack.

use std::{
	collections::BTreeMap,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
use tokio::sync::broadcast;
use topcoat::{
	Result,
	context::Cx,
	router::{
		module_router, page, query_params, request::Bytes, route,
		RouterBuilderDiscoverExt,
	},
	runtime::{RuntimeLayer, connected},
	view::{Unescaped, View, emit, live, view},
};

#[derive(Clone, Default)]
struct SpanRow {
	Name:String,

	Service:String,

	Trace:String,

	Span:String,

	Parent:String,

	Start:u64,

	End:u64,

	Status:u64,

	Error:Option<String>,

	Attributes:Vec<(String, String)>,
}

#[derive(Clone, Default)]
struct LogRow {
	Service:String,

	Body:String,

	Severity:String,

	Time:u64,

	Trace:String,

	Span:String,

	Attributes:Vec<(String, String)>,
}

#[derive(Clone, Default)]
struct Session {
	Trace:String,

	Service:String,

	Spans:Vec<SpanRow>,

	Logs:Vec<LogRow>,

	Root:Option<SpanRow>,

	Start:u64,

	End:u64,
}

struct Hub {
	Sessions:Mutex<BTreeMap<String, Session>>,

	Notify:broadcast::Sender<()>,
}

static HUB:OnceLock<Hub> = OnceLock::new();

fn Shared() -> &'static Hub {
	HUB.get_or_init(|| {
		let (Notify, _) = broadcast::channel(64);

		Hub {
			Sessions:Mutex::new(BTreeMap::new()),

			Notify,
		}
	})
}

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

fn Attr(Row:&[(String, String)], Name:&str) -> Option<String> {
	Row.iter()
		.find(|(Key, _)| Key == Name)
		.map(|(_, Value)| Value.clone())
}

fn Service(Resource:&Value) -> String {
	Attrs(&Resource["attributes"])
		.into_iter()
		.find(|(Key, _)| Key == "service.name")
		.map(|(_, Value)| Value)
		.unwrap_or_else(|| String::from("unknown"))
}

fn Nano(Value:&Value) -> u64 {
	Value
		.as_str()
		.and_then(|Each| Each.parse::<u64>().ok())
		.or_else(|| Value.as_u64())
		.unwrap_or(0)
}

fn Ingest_Logs(Parsed:&Value) {
	let Hub = Shared();

	let mut Sessions = Hub.Sessions.lock().unwrap_or_else(|Each| Each.into_inner());

	if let Some(Resources) = Parsed["resourceLogs"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeLogs"].as_array() {
				for Scope in Scopes {
					if let Some(Records) = Scope["logRecords"].as_array() {
						for Record in Records {
							let Trace = Record["traceId"].as_str().unwrap_or("").to_string();

							let Key = match Trace.is_empty() {
								true => String::from("no-trace"),

								false => Trace.clone(),
							};

							let Entry = Sessions.entry(Key).or_default();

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
								Service:Name.clone(),

								Body:Record["body"]["stringValue"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Severity:Record["severityText"]
									.as_str()
									.unwrap_or("INFO")
									.to_string(),

								Time,

								Trace,

								Span:Record["spanId"].as_str().unwrap_or("").to_string(),

								Attributes:Attrs(&Record["attributes"]),
							});
						}
					}
				}
			}
		}
	}

	drop(Sessions);

	let _ = Hub.Notify.send(());
}

fn Ingest_Spans(Parsed:&Value) {
	let Hub = Shared();

	let mut Sessions = Hub.Sessions.lock().unwrap_or_else(|Each| Each.into_inner());

	if let Some(Resources) = Parsed["resourceSpans"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeSpans"].as_array() {
				for Scope in Scopes {
					if let Some(Spans) = Scope["spans"].as_array() {
						for Span in Spans {
							let Trace = Span["traceId"].as_str().unwrap_or("").to_string();

							let Attributes = Attrs(&Span["attributes"]);

							let Error = Attr(&Attributes, "error")
								.or_else(|| Attr(&Attributes, "repl.error"));

							let Start = Nano(&Span["startTimeUnixNano"]);

							let End = Nano(&Span["endTimeUnixNano"]);

							let Row = SpanRow {
								Name:Span["name"].as_str().unwrap_or("span").to_string(),

								Service:Name.clone(),

								Trace:Trace.clone(),

								Span:Span["spanId"].as_str().unwrap_or("").to_string(),

								Parent:Span["parentSpanId"]
									.as_str()
									.unwrap_or("")
									.to_string(),

								Start,

								End,

								Status:Span["status"]["code"].as_u64().unwrap_or(0),

								Error:Error.clone(),

								Attributes:Attributes.clone(),
							};

							let Key = match Trace.is_empty() {
								true => String::from("no-trace"),

								false => Trace.clone(),
							};

							let Entry = Sessions.entry(Key).or_default();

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
						}
					}
				}
			}
		}
	}

	drop(Sessions);

	let _ = Hub.Notify.send(());
}

struct CommandRow {
	Time:u64,

	Command:String,

	Args:String,

	Outcome:String,

	Duration:String,

	Error:String,

	Body:String,
}

fn Commands(Session:&Session) -> Vec<CommandRow> {
	let mut Out = Vec::new();

	for Log in &Session.Logs {
		let Command = Attr(&Log.Attributes, "repl.command");

		if Command.is_none() && !Log.Body.starts_with("repl ") {
			continue;
		}

		Out.push(CommandRow {
			Time:Log.Time,

			Command:Command.unwrap_or_else(|| {
				Log.Body
					.split_whitespace()
					.nth(1)
					.unwrap_or("repl")
					.to_string()
			}),

			Args:Attr(&Log.Attributes, "repl.args").unwrap_or_default(),

			Outcome:Attr(&Log.Attributes, "repl.outcome").unwrap_or_else(|| {
				match Log.Severity == "ERROR" {
					true => String::from("error"),

					false => String::from("ok"),
				}
			}),

			Duration:Attr(&Log.Attributes, "repl.duration_ms").unwrap_or_default(),

			Error:Attr(&Log.Attributes, "repl.error").unwrap_or_default(),

			Body:Log.Body.clone(),
		});
	}

	Out.sort_by_key(|Each| Each.Time);

	Out
}

fn Is_Error(Session:&Session) -> bool {
	Session
		.Spans
		.iter()
		.any(|Each| Each.Error.is_some() || Each.Status == 2)
		|| Session.Logs.iter().any(|Each| Each.Severity == "ERROR")
}

fn Clock(Nanos:u64) -> String {
	let Seconds = (Nanos / 1_000_000_000) % 86_400;

	format!(
		"{:02}:{:02}:{:02}",
		Seconds / 3600,
		(Seconds % 3600) / 60,
		Seconds % 60
	)
}

fn Millis(Start:u64, End:u64) -> String {
	format!(
		"{:.2} ms",
		End.saturating_sub(Start) as f64 / 1_000_000.0
	)
}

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

	Session
		.Logs
		.iter()
		.any(|Each| Each.Body.to_lowercase().contains(&Needle))
}

const CSS:&str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; font: 13px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace;
       background: #0e1116; color: #e6edf3; display: flex; flex-direction: column; height: 100vh; }
header { padding: .6rem 1rem; border-bottom: 1px solid #21262d; display: flex; align-items: center; gap: 1rem; }
h1 { font-size: 1rem; margin: 0; }
input[name=filter] { background: #161b22; color: #e6edf3; border: 1px solid #30363d; border-radius: 6px;
          padding: .3rem .6rem; font: inherit; flex: 1; max-width: 28rem; }
main { display: grid; grid-template-columns: 22rem 1fr; flex: 1; min-height: 0; }
aside { border-right: 1px solid #21262d; overflow: auto; }
#sessions { list-style: none; margin: 0; padding: 0; }
.session { padding: .5rem .7rem; border-bottom: 1px solid #21262d; }
.session a { color: inherit; text-decoration: none; display: block; }
.session.active { background: #1f2d3d; border-left: 3px solid #58a6ff; }
.session .id { color: #9ecbff; }
.meta { color: #8b949e; font-size: 11px; margin-top: .15rem; display: flex; gap: .6rem; flex-wrap: wrap; }
.badge { display: inline-block; padding: 0 .35rem; border-radius: 8px; background: #21262d; color: #8b949e; font-size: 11px; }
.badge.err { background: #3d1d1d; color: #ff7b72; }
.badge.ok { background: #12351f; color: #7ee787; }
section { overflow: auto; padding: .8rem 1rem; }
h2 { font-size: .9rem; margin: 1rem 0 .4rem; color: #9ecbff; }
h2:first-child { margin-top: 0; }
table { width: 100%; border-collapse: collapse; }
th { text-align: left; color: #8b949e; font-weight: normal; padding: .2rem .5rem; border-bottom: 1px solid #21262d; }
td { padding: .2rem .5rem; border-bottom: 1px solid #161b22; vertical-align: top; }
.ok { color: #7ee787; } .err { color: #ff7b72; } .dim { color: #8b949e; }
.spans { display: grid; grid-template-columns: 18rem 1fr 5rem; gap: .35rem .6rem; align-items: center; }
.span-name { color: #d2a8ff; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.bar-track { background: #161b22; height: 12px; border-radius: 3px; position: relative; overflow: hidden; }
.bar { position: absolute; top: 0; bottom: 0; background: #1f6feb; border-radius: 3px; min-width: 1px; }
.bar.err { background: #da3633; }
.ms { text-align: right; color: #8b949e; }
.attrs { color: #8b949e; font-size: 11px; }
details summary { cursor: pointer; color: #8b949e; }
.empty { color: #8b949e; padding: 1rem 0; }
"#;

#[query_params]
struct Query {
	filter:Option<String>,

	session:Option<String>,
}

#[tokio::main]
async fn main() {
	let Router = module_router!()
		.discover()
		.layer(RuntimeLayer::new())
		.build();

	topcoat::start(Router).await.unwrap();
}

#[page]
async fn home(cx:&Cx) -> Result<impl View> {
	let Query = query_params::<Query>(cx).ok();

	let Filter = Query
		.as_ref()
		.and_then(|Each| Each.filter.clone())
		.unwrap_or_default();

	let Selected = Query
		.as_ref()
		.and_then(|Each| Each.session.clone())
		.unwrap_or_default();

	Ok(view! {
		<!DOCTYPE html>
		<html>
			<head>
				<title>"Land REPL - live telemetry"</title>
				topcoat::runtime::script()
				<style>(Unescaped::new_unchecked(CSS))</style>
			</head>
			<body>
				<header>
					<h1>"Land REPL - live telemetry"</h1>
					<form method="get" action="/">
						<input name="filter" value=(Filter) placeholder="filter sessions, commands, spans..." />
					</form>
				</header>
				(live! {
					let Hub = Shared();

					let mut Changed = Hub.Notify.subscribe();

					loop {
						let Snapshot:Vec<Session> = {
							let Sessions = Hub.Sessions.lock().unwrap_or_else(|Each| Each.into_inner());

							Sessions.values().cloned().collect()
						};

						let mut Ordered:Vec<Session> = Snapshot
							.iter()
							.filter(|Each| Matches(Each, &Filter))
							.cloned()
							.collect();

						Ordered.sort_by_key(|Each| std::cmp::Reverse(Each.End));

						let Current = Ordered
							.iter()
							.find(|Each| Each.Trace == Selected)
							.or_else(|| Ordered.first())
							.cloned();

						let token = emit! {
							<main>
								<aside>
									<ol id="sessions">
										for Session in &Ordered {
											let Active = Current.as_ref().map(|Each| Each.Trace == Session.Trace).unwrap_or(false);
											let CmdCount = Commands(Session).len();
											let RootCount = Session.Root.as_ref().and_then(|Each| Attr(&Each.Attributes, "repl.commands"));
											<li class=match Active { true => "session active", false => "session" }>
												<a href=(format!("/?session={}", Session.Trace))>
													<div class="id">"session " (Session.Trace.chars().take(8).collect::<String>())</div>
													<div class="meta">
														<span>(Session.Service.clone())</span>
														<span>(CmdCount) " cmd"</span>
														<span>(Session.Spans.len()) " span"</span>
														if Session.Start > 0 { <span>(Clock(Session.Start))</span> }
														if let Some(Count) = RootCount {
															<span class="badge ok">(Count) " emitted"</span>
														}
														if Is_Error(Session) {
															<span class="badge err">"error"</span>
														}
													</div>
												</a>
											</li>
										}
									</ol>
									if Ordered.is_empty() {
										<div class="empty">"waiting for telemetry..."</div>
									}
								</aside>
								<section id="detail">
									match Current {
										None => {
											<div class="empty">"Sessions appear when a REPL emits telemetry (telemetry on) or another Element emits with REPLTelemetry=on."</div>
										},

										Some(Session) => {
											<h2>"Session " (Session.Trace)</h2>
											<div class="meta">
												<span>(Session.Service.clone())</span>
												if Session.Start > 0 { <span>"started " (Clock(Session.Start))</span> }
												if Session.End > Session.Start { <span>"duration " (Millis(Session.Start, Session.End))</span> }
												if Session.Root.is_some() { <span>"root span repl.session"</span> }
												<span>(Session.Spans.len()) " span(s)"</span>
												<span>(Session.Logs.len()) " log record(s)"</span>
											</div>

											<h2>"Commands"</h2>
											if Commands(&Session).is_empty() {
												<div class="empty">"no command records in this trace"</div>
											} else {
												<table>
													<tr><th>"time"</th><th>"command"</th><th>"args"</th><th>"outcome"</th><th>"duration"</th><th>"error"</th></tr>
													for Command in Commands(&Session) {
														<tr>
															<td>(Clock(Command.Time))</td>
															<td>(Command.Command)</td>
															<td>(Command.Args)</td>
															<td class=match Command.Outcome.as_str() { "error" => "err", _ => "ok" }>(Command.Outcome)</td>
															<td>if Command.Duration.is_empty() {} else { (Command.Duration) " ms" }</td>
															<td class=match Command.Error.is_empty() { true => "dim", false => "err" }>
																if Command.Error.is_empty() { (Command.Body) } else { (Command.Error) }
															</td>
														</tr>
													}
												</table>
											}

											<h2>"Spans"</h2>
											{
												let Base = Session.Start;
												let Span = std::cmp::max(1, Session.End.saturating_sub(Base)) as f64;
												let mut Spans = Session.Spans.clone();
												Spans.sort_by_key(|Each| Each.Start);
												view! {
													<div class="spans">
														for SpanRow in Spans {
															let Error = SpanRow.Error.is_some() || SpanRow.Status == 2;
															let Left = ((SpanRow.Start.saturating_sub(Base) as f64) / Span * 100.0).clamp(0.0, 99.8);
															let Width = ((SpanRow.End.saturating_sub(SpanRow.Start) as f64) / Span * 100.0).clamp(0.2, 100.0 - Left);
															<div class="span-name" title=(SpanRow.Name.clone())>(SpanRow.Name)</div>
															<div class="bar-track">
																<div class=match Error { true => "bar err", false => "bar" }
																	style=(format!("left:{:.2}%;width:{:.2}%", Left, Width))>
																</div>
															</div>
															<div class=match Error { true => "ms err", false => "ms" }>(Millis(SpanRow.Start, SpanRow.End))</div>
															if let Some(Why) = SpanRow.Error {
																<div class="attrs err" style="grid-column: 1 / -1">"error: " (Why)</div>
															}
														}
													</div>
												}
											}

											<h2>"Span attributes"</h2>
											{
												let mut Spans = Session.Spans.clone();
												Spans.sort_by_key(|Each| Each.Start);
												view! {
													for SpanRow in Spans {
														<details>
															<summary>(SpanRow.Name) " · " (SpanRow.Span.chars().take(8).collect::<String>())</summary>
															<div class="attrs">
																for (Key, Value) in SpanRow.Attributes {
																	<div>(Key) ": " (Value)</div>
																}
															</div>
														</details>
													}
												}
											}
										},
									}
								</section>
							</main>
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

#[route(POST "/v1/logs")]
async fn logs(cx:&Cx, Body:Bytes) -> Result<String> {
	match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => Ingest_Logs(&Parsed),

		Err(Why) => eprintln!(
			"REPLViewer: /v1/logs body is not JSON ({Why}); {} bytes, prefix {:?}",
			Body.len(),
			String::from_utf8_lossy(&Body[..Body.len().min(24)])
		),
	}

	Ok(String::from("ok"))
}

#[route(POST "/v1/traces")]
async fn traces(cx:&Cx, Body:Bytes) -> Result<String> {
	match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => Ingest_Spans(&Parsed),

		Err(Why) => eprintln!(
			"REPLViewer: /v1/traces body is not JSON ({Why}); {} bytes, prefix {:?}",
			Body.len(),
			String::from_utf8_lossy(&Body[..Body.len().min(24)])
		),
	}

	Ok(String::from("ok"))
}
