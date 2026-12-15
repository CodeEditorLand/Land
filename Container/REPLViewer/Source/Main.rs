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

			History:Mutex::new(VecDeque::with_capacity(2048)),
		})
	})
}

fn Publish(Items:Vec<Item>) {
	let Hub = Shared();

	let mut History = Hub.History.lock().unwrap_or_else(|Each| Each.into_inner());

	for Item in Items {
		History.push_back(Item.clone());

		while History.len() > 2048 {
			History.pop_front();
		}

		let _ = Hub.Sender.send(Item);
	}
}

const CSS:&str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; font: 13px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace;
       background: #0e1116; color: #e6edf3; display: flex; flex-direction: column; height: 100vh; }
header { padding: .6rem 1rem; border-bottom: 1px solid #21262d; display: flex; align-items: center; gap: 1rem; }
h1 { font-size: 1rem; margin: 0; }
#status { color: #8b949e; }
#filter { background: #161b22; color: #e6edf3; border: 1px solid #30363d; border-radius: 6px;
          padding: .3rem .6rem; font: inherit; flex: 1; max-width: 28rem; }
main { display: grid; grid-template-columns: 22rem 1fr; flex: 1; min-height: 0; }
aside { border-right: 1px solid #21262d; overflow: auto; }
#sessions { list-style: none; margin: 0; padding: 0; }
.session { padding: .5rem .7rem; border-bottom: 1px solid #21262d; cursor: pointer; }
.session:hover { background: #161b22; }
.session.active { background: #1f2d3d; border-left: 3px solid #58a6ff; }
.session .id { color: #9ecbff; }
.session .meta { color: #8b949e; font-size: 11px; margin-top: .15rem; display: flex; gap: .6rem; flex-wrap: wrap; }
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

const JS:&str = r#"
const Sessions = new Map();
let Selected = null;
let FilterText = '';

const List = document.getElementById('sessions');
const Detail = document.getElementById('detail');
const Status = document.getElementById('status');
const FilterInput = document.getElementById('filter');

function Short(Id) { return Id ? Id.slice(0, 8) : '-'; }
function Time(Nanos) { return new Date(Number(Nanos) / 1e6).toLocaleTimeString(); }
function Ms(Start, End) { return ((Number(End) - Number(Start)) / 1e6).toFixed(2) + ' ms'; }

function Ensure(Trace, Service) {
  if (!Trace) { Trace = 'no-trace'; }
  let S = Sessions.get(Trace);
  if (!S) {
    S = { trace: Trace, service: Service || 'unknown', spans: [], logs: [], root: null, start: null, end: null };
    Sessions.set(Trace, S);
  }
  if (Service && S.service === 'unknown') { S.service = Service; }
  return S;
}

function UpdateBounds(S, Start, End) {
  const A = Number(Start), B = Number(End);
  if (!S.start || A < Number(S.start)) { S.start = String(Start); }
  if (!S.end || B > Number(S.end)) { S.end = String(End); }
}

function OnSpan(Span) {
  const S = Ensure(Span.trace, Span.service);
  S.spans.push(Span);
  if (Span.name === 'repl.session') { S.root = Span; }
  UpdateBounds(S, Span.start, Span.end);
  if (!Selected) { Selected = S.trace; }
  Render();
}

function OnLog(Record) {
  const S = Ensure(Record.trace, Record.service);
  S.logs.push(Record);
  UpdateBounds(S, Record.time, Record.time);
  if (!Selected) { Selected = S.trace; }
  Render();
}

function IsError(S) {
  return S.spans.some(Sp => Sp.error || Sp.status === 2) || S.logs.some(R => R.severity === 'ERROR');
}

function Commands(S) {
  const Rows = [];
  for (const R of S.logs) {
    const A = R.attributes || {};
    if (A['repl.command'] || (R.body || '').startsWith('repl ')) {
      Rows.push({
        time: R.time,
        command: A['repl.command'] || (R.body || '').split(' ')[1] || 'repl',
        args: A['repl.args'] || '',
        outcome: A['repl.outcome'] || ((R.severity === 'ERROR') ? 'error' : 'ok'),
        duration: A['repl.duration_ms'] || '',
        error: A['repl.error'] || '',
        body: R.body || '',
      });
    }
  }
  Rows.sort((A, B) => Number(A.time) - Number(B.time));
  return Rows;
}

function SessionMatches(S) {
  if (!FilterText) { return true; }
  const Needle = FilterText.toLowerCase();
  const Hay = [S.trace, S.service, ...S.spans.map(Sp => Sp.name),
               ...S.logs.map(R => R.body || '')].join(' ').toLowerCase();
  return Hay.includes(Needle);
}

function RenderList() {
  List.innerHTML = '';
  const Ordered = [...Sessions.values()].sort((A, B) => Number(B.end || 0) - Number(A.end || 0));
  for (const S of Ordered) {
    if (!SessionMatches(S)) { continue; }
    const Item = document.createElement('li');
    Item.className = 'session' + (S.trace === Selected ? ' active' : '');
    Item.onclick = () => { Selected = S.trace; Render(); };
    const CmdCount = Commands(S).length;
    const Error = IsError(S);
    Item.innerHTML = '';
    const Id = document.createElement('div');
    Id.className = 'id';
    Id.textContent = 'session ' + Short(S.trace);
    const Meta = document.createElement('div');
    Meta.className = 'meta';
    const Svc = document.createElement('span'); Svc.textContent = S.service; Meta.appendChild(Svc);
    const Cmd = document.createElement('span'); Cmd.textContent = CmdCount + ' cmd'; Meta.appendChild(Cmd);
    const Sp = document.createElement('span'); Sp.textContent = S.spans.length + ' span'; Meta.appendChild(Sp);
    if (S.start) { const T = document.createElement('span'); T.textContent = Time(S.start); Meta.appendChild(T); }
    if (S.root) {
      const Badge = document.createElement('span');
      Badge.className = 'badge ok';
      Badge.textContent = (S.root.attributes && S.root.attributes['repl.commands'] ? S.root.attributes['repl.commands'] : CmdCount) + ' emitted';
      Meta.appendChild(Badge);
    }
    if (Error) {
      const Badge = document.createElement('span');
      Badge.className = 'badge err';
      Badge.textContent = 'error';
      Meta.appendChild(Badge);
    }
    Item.appendChild(Id); Item.appendChild(Meta);
    List.appendChild(Item);
  }
  if (Ordered.length === 0) {
    const Item = document.createElement('li');
    Item.className = 'empty';
    Item.textContent = 'waiting for telemetry...';
    List.appendChild(Item);
  }
}

function RenderDetail() {
  Detail.innerHTML = '';
  const S = Sessions.get(Selected);
  if (!S) {
    const Empty = document.createElement('div');
    Empty.className = 'empty';
    Empty.textContent = 'Select a session. Sessions appear when a REPL emits telemetry (telemetry on) or another Element emits with REPLTelemetry=on.';
    Detail.appendChild(Empty);
    return;
  }
  const Head = document.createElement('div');
  Head.innerHTML = '';
  const Title = document.createElement('h2');
  Title.textContent = 'Session ' + S.trace;
  Head.appendChild(Title);
  const Summary = document.createElement('div');
  Summary.className = 'meta';
  const Parts = [S.service];
  if (S.start) { Parts.push('started ' + Time(S.start)); }
  if (S.start && S.end) { Parts.push('duration ' + Ms(S.start, S.end)); }
  if (S.root) { Parts.push('root span repl.session'); }
  Parts.push(S.spans.length + ' span(s)');
  Parts.push(S.logs.length + ' log record(s)');
  Summary.textContent = Parts.join(' · ');
  Head.appendChild(Summary);
  Detail.appendChild(Head);

  const CmdTitle = document.createElement('h2');
  CmdTitle.textContent = 'Commands';
  Detail.appendChild(CmdTitle);
  const Cmds = Commands(S);
  if (Cmds.length === 0) {
    const Empty = document.createElement('div');
    Empty.className = 'empty';
    Empty.textContent = 'no command records in this trace';
    Detail.appendChild(Empty);
  } else {
    const Table = document.createElement('table');
    Table.innerHTML = '<tr><th>time</th><th>command</th><th>args</th><th>outcome</th><th>duration</th><th>error</th></tr>';
    for (const C of Cmds) {
      const Row = document.createElement('tr');
      const Cell = (Text, Cls) => {
        const Td = document.createElement('td');
        if (Cls) { Td.className = Cls; }
        Td.textContent = Text;
        return Td;
      };
      Row.appendChild(Cell(Time(C.time)));
      Row.appendChild(Cell(C.command));
      Row.appendChild(Cell(C.args));
      Row.appendChild(Cell(C.outcome, C.outcome === 'error' ? 'err' : 'ok'));
      Row.appendChild(Cell(C.duration ? C.duration + ' ms' : ''));
      Row.appendChild(Cell(C.error || C.body, C.error ? 'err' : 'dim'));
      Table.appendChild(Row);
    }
    Detail.appendChild(Table);
  }

  const SpanTitle = document.createElement('h2');
  SpanTitle.textContent = 'Spans';
  Detail.appendChild(SpanTitle);
  const Base = Number(S.start || 0);
  const Span = Math.max(1, Number(S.end || 0) - Base);
  const Grid = document.createElement('div');
  Grid.className = 'spans';
  const Sorted = [...S.spans].sort((A, B) => Number(A.start) - Number(B.start));
  for (const Sp of Sorted) {
    const Name = document.createElement('div');
    Name.className = 'span-name';
    Name.textContent = Sp.name;
    const Track = document.createElement('div');
    Track.className = 'bar-track';
    const Bar = document.createElement('div');
    Bar.className = 'bar' + ((Sp.error || Sp.status === 2) ? ' err' : '');
    const Left = Math.max(0, ((Number(Sp.start) - Base) / Span) * 100);
    const Width = Math.max(0.2, ((Number(Sp.end) - Number(Sp.start)) / Span) * 100);
    Bar.style.left = Math.min(99.8, Left) + '%';
    Bar.style.width = Math.min(100 - Math.min(99.8, Left), Width) + '%';
    Bar.title = Sp.name + ' · ' + Ms(Sp.start, Sp.end) + (Sp.error ? ' · ' + Sp.error : '');
    Track.appendChild(Bar);
    const Right = document.createElement('div');
    Right.className = 'ms' + ((Sp.error || Sp.status === 2) ? ' err' : '');
    Right.textContent = Ms(Sp.start, Sp.end);
    Grid.appendChild(Name); Grid.appendChild(Track); Grid.appendChild(Right);
    if (Sp.error) {
      const Attr = document.createElement('div');
      Attr.className = 'attrs err';
      Attr.style.gridColumn = '1 / -1';
      Attr.textContent = 'error: ' + Sp.error;
      Grid.appendChild(Attr);
    }
  }
  Detail.appendChild(Grid);

  const AttrTitle = document.createElement('h2');
  AttrTitle.textContent = 'Span attributes';
  Detail.appendChild(AttrTitle);
  for (const Sp of Sorted) {
    const Details = document.createElement('details');
    const SummaryEl = document.createElement('summary');
    SummaryEl.textContent = Sp.name + ' · ' + Short(Sp.span) + (Sp.parent ? ' · parent ' + Short(Sp.parent) : '');
    Details.appendChild(SummaryEl);
    const Pre = document.createElement('div');
    Pre.className = 'attrs';
    Pre.textContent = JSON.stringify(Sp.attributes || {}, null, 2);
    Details.appendChild(Pre);
    Detail.appendChild(Details);
  }
}

function Render() {
  RenderList();
  RenderDetail();
}

const Source = new EventSource('/events');
Source.onopen = () => { Status.textContent = 'connected - live'; };
Source.onerror = () => { Status.textContent = 'reconnecting...'; };
Source.addEventListener('log', (Event) => OnLog(JSON.parse(Event.data)));
Source.addEventListener('span', (Event) => OnSpan(JSON.parse(Event.data)));

FilterInput.addEventListener('input', (Event) => {
  FilterText = Event.target.value;
  RenderList();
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
				<header>
					<h1>"Land REPL - live telemetry"</h1>
					<div id="status">"connecting..."</div>
					<input id="filter" placeholder="filter sessions, commands, spans..." />
				</header>
				<main>
					<aside><ol id="sessions"></ol></aside>
					<section id="detail"></section>
				</main>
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
