//! # REPLViewer: live web view of the REPL telemetry pipe
//!
//! ## What this is
//!
//! A Topcoat + Tokio service that receives OTLP JSON over HTTP from the
//! collector (`POST /v1/traces`, `POST /v1/logs`) and streams every record
//! to a single HTML page over SSE (`GET /events`).
//!
//! ## Why it exists
//!
//! The REPL emits one span and one log record per command. The collector
//! forwards them here over the network, so the viewer needs no filesystem
//! mount: it sees the live running processes' telemetry as it arrives.
//!
//! ## What it refuses
//!
//! - A filesystem dependency: nothing is read from disk.
//! - A product dependency: this crate lives under `Container/` and is built
//!   only for the internal compose stack.

use std::{
	collections::VecDeque,
	sync::{Arc, Mutex, OnceLock},
};

use futures_core::Stream;
use futures_util::stream;
use serde_json::{Value, json};
use tokio::sync::broadcast;
use topcoat::{
	Result,
	context::Cx,
	router::{
		content::sse::{Event, KeepAlive, Sse},
		module_router, page, request::Bytes, route, RouterBuilderDiscoverExt,
	},
	view::{Unescaped, View, view},
};

type Item = (String, String);

struct Hub {
	Sender:broadcast::Sender<Item>,

	History:Mutex<VecDeque<Item>>,
}

static HUB:OnceLock<Arc<Hub>> = OnceLock::new();

fn Shared() -> &'static Arc<Hub> {
	HUB.get_or_init(|| {
		let (Sender, _) = broadcast::channel(1024);

		Arc::new(Hub {
			Sender,

			History:Mutex::new(VecDeque::with_capacity(512)),
		})
	})
}

fn Publish(Items:Vec<Item>) {
	let Hub = Shared();

	let mut History = Hub.History.lock().unwrap_or_else(|Each| Each.into_inner());

	for Item in Items {
		History.push_back(Item.clone());

		while History.len() > 512 {
			History.pop_front();
		}

		let _ = Hub.Sender.send(Item);
	}
}

const CSS:&str = r#"
:root { color-scheme: dark; }
body { margin: 0; padding: 1rem 1.5rem; font: 13px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace;
       background: #0e1116; color: #e6edf3; }
h1 { font-size: 1.1rem; margin: 0 0 .25rem; }
h2 { font-size: .95rem; margin: 1rem 0 .35rem; color: #9ecbff; }
#status { color: #8b949e; margin-bottom: .5rem; }
#commands { list-style: none; padding: 0; margin: 0; }
#commands li { padding: .2rem 0; border-bottom: 1px solid #21262d; }
.ok { color: #7ee787; } .err { color: #ff7b72; } .dim { color: #8b949e; }
.trace { border: 1px solid #21262d; border-radius: 6px; padding: .4rem .6rem; margin: .4rem 0; }
.span { display: flex; gap: .6rem; padding: .1rem 0; }
.name { color: #d2a8ff; min-width: 16rem; }
"#;

const JS:&str = r#"
const Commands = document.getElementById('commands');
const Traces = document.getElementById('traces');
const Status = document.getElementById('status');
const ByTrace = new Map();

function Short(Id) { return Id ? Id.slice(0, 8) : '-'; }

function RenderTraces() {
  Traces.innerHTML = '';
  for (const [TraceId, Spans] of ByTrace) {
    const Box = document.createElement('div');
    Box.className = 'trace';
    const Head = document.createElement('div');
    Head.className = 'dim';
    Head.textContent = 'trace ' + Short(TraceId) + ' · ' + Spans.length + ' span(s)';
    Box.appendChild(Head);
    Spans.sort((A, B) => Number(A.start) - Number(B.start));
    for (const Span of Spans) {
      const Row = document.createElement('div');
      Row.className = 'span';
      const Ms = (Number(Span.end) - Number(Span.start)) / 1e6;
      const Name = document.createElement('span');
      Name.className = 'name';
      Name.textContent = Span.name;
      const Meta = document.createElement('span');
      Meta.className = 'dim';
      Meta.textContent = Ms.toFixed(2) + ' ms' + (Span.error ? ' · ' + Span.error : '');
      Row.appendChild(Name);
      Row.appendChild(Meta);
      Box.appendChild(Row);
    }
    Traces.appendChild(Box);
  }
}

const Source = new EventSource('/events');
Source.onopen = () => { Status.textContent = 'connected - live'; };
Source.onerror = () => { Status.textContent = 'reconnecting...'; };

Source.addEventListener('log', (Event) => {
  const Record = JSON.parse(Event.data);
  const Line = document.createElement('li');
  const Time = new Date(Number(Record.time) / 1e6).toLocaleTimeString();
  const Level = Record.severity || 'INFO';
  const Error = Level === 'ERROR';
  Line.innerHTML = '';
  const Stamp = document.createElement('span');
  Stamp.className = 'dim';
  Stamp.textContent = Time + ' ';
  const Badge = document.createElement('span');
  Badge.className = Error ? 'err' : 'ok';
  Badge.textContent = '[' + Level + '] ';
  const Body = document.createElement('span');
  Body.textContent = Record.body + ' · trace ' + Short(Record.trace);
  Line.appendChild(Stamp); Line.appendChild(Badge); Line.appendChild(Body);
  Commands.prepend(Line);
  while (Commands.children.length > 200) { Commands.removeChild(Commands.lastChild); }
});

Source.addEventListener('span', (Event) => {
  const Span = JSON.parse(Event.data);
  if (!ByTrace.has(Span.trace)) { ByTrace.set(Span.trace, []); }
  ByTrace.get(Span.trace).push(Span);
  RenderTraces();
});
"#;

fn Attrs(List:&Value) -> Value {
	let mut Out = serde_json::Map::new();

	if let Some(Items) = List.as_array() {
		for Item in Items {
			let Key = Item["key"].as_str().unwrap_or("");

			let Value = Item["value"]["stringValue"].as_str().unwrap_or("");

			if !Key.is_empty() {
				Out.insert(Key.to_string(), Value.to_string().into());
			}
		}
	}

	Value::Object(Out)
}

fn Service(Resource:&Value) -> String {
	Attrs(&Resource["attributes"])["service.name"]
		.as_str()
		.unwrap_or("unknown")
		.to_string()
}

fn LogItems(Parsed:&Value) -> Vec<Item> {
	let mut Out = Vec::new();

	if let Some(Resources) = Parsed["resourceLogs"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeLogs"].as_array() {
				for Scope in Scopes {
					if let Some(Records) = Scope["logRecords"].as_array() {
						for Record in Records {
							let Body = Record["body"]["stringValue"]
								.as_str()
								.unwrap_or("");

							let Payload = json!({
								"service": Name,
								"body": Body,
								"severity": Record["severityText"].as_str().unwrap_or("INFO"),
								"time": Record["timeUnixNano"].as_str().unwrap_or("0"),
								"trace": Record["traceId"].as_str().unwrap_or(""),
								"span": Record["spanId"].as_str().unwrap_or(""),
								"attributes": Attrs(&Record["attributes"]),
							});

							Out.push((String::from("log"), Payload.to_string()));
						}
					}
				}
			}
		}
	}

	Out
}

fn SpanItems(Parsed:&Value) -> Vec<Item> {
	let mut Out = Vec::new();

	if let Some(Resources) = Parsed["resourceSpans"].as_array() {
		for Resource in Resources {
			let Name = Service(&Resource["resource"]);

			if let Some(Scopes) = Resource["scopeSpans"].as_array() {
				for Scope in Scopes {
					if let Some(Spans) = Scope["spans"].as_array() {
						for Span in Spans {
							let Attributes = Attrs(&Span["attributes"]);

							let Error = Attributes
								.get("error")
								.or_else(|| Attributes.get("repl.error"))
								.and_then(|Each| Each.as_str())
								.map(|Each| Each.to_string());

							let Payload = json!({
								"service": Name,
								"name": Span["name"].as_str().unwrap_or("span"),
								"trace": Span["traceId"].as_str().unwrap_or(""),
								"span": Span["spanId"].as_str().unwrap_or(""),
								"parent": Span["parentSpanId"].as_str().unwrap_or(""),
								"start": Span["startTimeUnixNano"].as_str().unwrap_or("0"),
								"end": Span["endTimeUnixNano"].as_str().unwrap_or("0"),
								"status": Span["status"]["code"].as_u64().unwrap_or(0),
								"error": Error,
								"attributes": Attributes,
							});

							Out.push((String::from("span"), Payload.to_string()));
						}
					}
				}
			}
		}
	}

	Out
}

#[tokio::main]
async fn main() {
	let Router = module_router!().discover().build();

	topcoat::start(Router).await.unwrap();
}

#[page]
async fn home(cx:&Cx) -> Result<impl View> {
	Ok(view! {
		<!DOCTYPE html>
		<html>
			<head>
				<title>"Land REPL - live telemetry"</title>
				<style>(Unescaped::new_unchecked(CSS))</style>
			</head>
			<body>
				<h1>"Land REPL - live telemetry"</h1>
				<div id="status">"connecting..."</div>
				<h2>"Commands"</h2>
				<ol id="commands"></ol>
				<h2>"Traces"</h2>
				<div id="traces"></div>
				<script>(Unescaped::new_unchecked(JS))</script>
			</body>
		</html>
	})
}

#[route(GET "/events")]
async fn events(cx:&Cx) -> Result<Sse<impl Stream<Item = Result<Event>> + use<>>> {
	let Hub = Shared();

	let Receiver = Hub.Sender.subscribe();

	let Backlog:VecDeque<Item> = {
		let History = Hub.History.lock().unwrap_or_else(|Each| Each.into_inner());

		History.clone()
	};

	let Events = stream::unfold((Backlog, Receiver), |(mut Backlog, mut Receiver)| async move {
		if let Some((Name, Data)) = Backlog.pop_front() {
			return Some((
				Ok(Event::new().event(Name).data(Data)),
				(Backlog, Receiver),
			));
		}

		loop {
			match Receiver.recv().await {
				Ok((Name, Data)) => {
					return Some((
						Ok(Event::new().event(Name).data(Data)),
						(Backlog, Receiver),
					));
				},

				Err(broadcast::error::RecvError::Lagged(_)) => continue,

				Err(broadcast::error::RecvError::Closed) => return None,
			}
		}
	});

	Ok(Sse::new(Events).keep_alive(KeepAlive::new()))
}

#[route(POST "/v1/logs")]
async fn logs(cx:&Cx, Body:Bytes) -> Result<String> {
	match serde_json::from_slice::<Value>(&Body) {
		Ok(Parsed) => Publish(LogItems(&Parsed)),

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
		Ok(Parsed) => Publish(SpanItems(&Parsed)),

		Err(Why) => eprintln!(
			"REPLViewer: /v1/traces body is not JSON ({Why}); {} bytes, prefix {:?}",
			Body.len(),
			String::from_utf8_lossy(&Body[..Body.len().min(24)])
		),
	}

	Ok(String::from("ok"))
}
