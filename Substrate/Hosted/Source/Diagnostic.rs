//! # Hosted::Diagnostic: structured diagnostic events with stable codes, correlation and bounded counters
//!
//! ## Contract
//!
//! - `Code` is the stable registry of diagnostic event codes shared with
//!   `Element/Common/TypeScript/Function/RecordDiagnostic.ts`; `As_Str` returns
//!   the canonical dotted code and `From_Str` is its exact inverse over
//!   `Code::All`. `Default_Severity` carries the per-code severity.
//! - `Registry::Record(<Code>, <Message>, <Fields>) -> Record` normalizes one
//!   event: severity from the code, bounded message and field text, at most
//!   `Limits::Field` sorted fields, correlation merged from the registry's
//!   ambient correlation, bounded counters and a bounded ring of recent
//!   records.
//! - `Registry::With_Correlation(<Correlation>, <Action>)` runs `Action` with
//!   the ambient correlation extended by `Correlation` and restores the
//!   previous correlation before returning; nested calls inherit outer IDs and
//!   may override individual IDs.
//! - `Render_JSON(<Record>) -> String` emits one canonical JSON object with
//!   `timestampMillis`, `severity`, `code`, `message`, optional `sessionID`,
//!   `runID`, `requestID`, and sorted `fields`. `Render_Text(<Record>) -> String`
//!   emits the human-readable `[SEVERITY] code "message" ...` form.
//! - `Record`, `Read`, `Reset` and `With_Correlation` at module level delegate
//!   to one process-global registry guarded by a mutex whose poison is
//!   recovered; a diagnostic call MUST NOT panic or throw.
//!
//! ## Limits
//!
//! - Process-local only; no persistence, timers, stack capture or transport.
//! - The sink is the caller: write `Render_JSON` to the structured sink and
//!   `Render_Text` to the human-readable sink.
//! - Counter overflow increments `Dropped`; recent records are a ring buffer.
//! - Ambient correlation is per-registry, so inside `With_Correlation` use the
//!   registry passed to the closure rather than the module-level `Record`,
//!   which would re-enter the global mutex.

/// Maximum distinct event codes tracked in `Registry` counters by default.
pub const MAXIMUM_DIAGNOSTIC_CODE: usize = 64;

/// Maximum recent events retained by default.
pub const MAXIMUM_DIAGNOSTIC_RECENT: usize = 64;

/// Maximum characters retained from one message by default.
pub const MAXIMUM_DIAGNOSTIC_MESSAGE: usize = 512;

/// Maximum structured fields retained on one record by default.
pub const MAXIMUM_DIAGNOSTIC_FIELD: usize = 16;

/// Maximum characters retained from one field key or value by default.
pub const MAXIMUM_DIAGNOSTIC_FIELD_TEXT: usize = 256;

/// Maximum characters retained from one correlation identifier by default.
pub const MAXIMUM_DIAGNOSTIC_IDENTIFIER: usize = 128;

/// Severity levels in increasing order of importance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
	Debug,

	Info,

	Warn,

	Error,
}

impl Severity {
	/// Canonical lowercase severity word used in JSON and the text prefix.
	pub fn As_Str(self) -> &'static str {
		match self {
			Severity::Debug => "debug",
			Severity::Info => "info",
			Severity::Warn => "warn",
			Severity::Error => "error",
		}
	}
}

/// Stable registry of structured diagnostic event codes shared across Elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
	BridgeDiagnosticDeliveryFailed,

	BridgeHandlerFailed,

	BridgeListenerRegisterFailed,

	BridgeReplayEventsFailed,

	MistMalformedReply,

	MistMalformedReplySuppressed,

	MistInvokeDisconnected,

	MistRequestTimeout,

	CocoonBridgeRequestFailed,

	MountainIPCDispatchFailed,

	MountainLifecycleStartupFailed,

	MountainLifecycleShutdownFailed,
}

impl Code {
	/// Every registered code, in registry order.
	pub const All: [Code; 12] = [
		Code::BridgeDiagnosticDeliveryFailed,
		Code::BridgeHandlerFailed,
		Code::BridgeListenerRegisterFailed,
		Code::BridgeReplayEventsFailed,
		Code::MistMalformedReply,
		Code::MistMalformedReplySuppressed,
		Code::MistInvokeDisconnected,
		Code::MistRequestTimeout,
		Code::CocoonBridgeRequestFailed,
		Code::MountainIPCDispatchFailed,
		Code::MountainLifecycleStartupFailed,
		Code::MountainLifecycleShutdownFailed,
	];

	/// Canonical dotted event code; matches the TypeScript registry key.
	pub fn As_Str(self) -> &'static str {
		match self {
			Code::BridgeDiagnosticDeliveryFailed => "sky.bridge.diagnostic-delivery-failed",
			Code::BridgeHandlerFailed => "sky.bridge.handler-failed",
			Code::BridgeListenerRegisterFailed => "sky.bridge.listener-register-failed",
			Code::BridgeReplayEventsFailed => "sky.bridge.replay-events-failed",
			Code::MistMalformedReply => "wind.mist.malformed-reply",
			Code::MistMalformedReplySuppressed => "wind.mist.malformed-reply-suppressed",
			Code::MistInvokeDisconnected => "wind.mist.invoke-disconnected",
			Code::MistRequestTimeout => "wind.mist.request-timeout",
			Code::CocoonBridgeRequestFailed => "cocoon.bridge.request-failed",
			Code::MountainIPCDispatchFailed => "mountain.ipc.dispatch-failed",
			Code::MountainLifecycleStartupFailed => "mountain.lifecycle.startup-failed",
			Code::MountainLifecycleShutdownFailed => "mountain.lifecycle.shutdown-failed",
		}
	}

	/// Resolve one canonical dotted event code back to its registry variant.
	pub fn From_Str(Text: &str) -> Option<Code> {
		Code::All.iter().copied().find(|Entry| Entry.As_Str() == Text)
	}

	/// Default severity for this code.
	pub fn Default_Severity(self) -> Severity {
		match self {
			Code::BridgeHandlerFailed
			| Code::BridgeListenerRegisterFailed
			| Code::CocoonBridgeRequestFailed
			| Code::MountainIPCDispatchFailed
			| Code::MountainLifecycleStartupFailed
			| Code::MountainLifecycleShutdownFailed => Severity::Error,

			Code::MistMalformedReplySuppressed => Severity::Info,

			_ => Severity::Warn,
		}
	}
}

/// Correlation identifiers for the session, run and request that produced an event.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Correlation {
	pub SessionID: Option<String>,

	pub RunID: Option<String>,

	pub RequestID: Option<String>,
}

/// Bounds applied by one registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
	pub Code: usize,

	pub Recent: usize,

	pub Message: usize,

	pub Field: usize,

	pub FieldText: usize,

	pub Identifier: usize,
}

impl Default for Limits {
	fn default() -> Self {
		Limits {
			Code: MAXIMUM_DIAGNOSTIC_CODE,

			Recent: MAXIMUM_DIAGNOSTIC_RECENT,

			Message: MAXIMUM_DIAGNOSTIC_MESSAGE,

			Field: MAXIMUM_DIAGNOSTIC_FIELD,

			FieldText: MAXIMUM_DIAGNOSTIC_FIELD_TEXT,

			Identifier: MAXIMUM_DIAGNOSTIC_IDENTIFIER,
		}
	}
}

/// One normalized diagnostic event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	pub TimestampMillis: u64,

	pub Severity: Severity,

	pub Code: Code,

	pub Message: String,

	pub Correlation: Correlation,

	pub Fields: Vec<(String, String)>,
}

/// Defensive snapshot of one registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Total: u64,

	pub Dropped: u64,

	pub Distinct: usize,

	pub Counters: Vec<(Code, u64)>,

	pub Recent: Vec<Record>,
}

/// Bounded diagnostic recorder with ambient correlation.
pub struct Registry {
	Total: u64,

	Dropped: u64,

	Counters: Vec<(Code, u64)>,

	Recent: VecDeque<Record>,

	Correlation: Correlation,

	Limits: Limits,
}

impl Registry {
	/// Create an empty registry with the default bounds.
	pub const fn New() -> Self {
		Registry {
			Total: 0,

			Dropped: 0,

			Counters: Vec::new(),

			Recent: VecDeque::new(),

			Correlation: Correlation {
				SessionID: None,

				RunID: None,

				RequestID: None,
			},

			Limits: Limits {
				Code: MAXIMUM_DIAGNOSTIC_CODE,

				Recent: MAXIMUM_DIAGNOSTIC_RECENT,

				Message: MAXIMUM_DIAGNOSTIC_MESSAGE,

				Field: MAXIMUM_DIAGNOSTIC_FIELD,

				FieldText: MAXIMUM_DIAGNOSTIC_FIELD_TEXT,

				Identifier: MAXIMUM_DIAGNOSTIC_IDENTIFIER,
			},
		}
	}

	/// Create an empty registry with explicit bounds.
	pub fn With_Limits(Limits: Limits) -> Self {
		let mut Registry = Registry::New();

		Registry.Limits = Limits;

		Registry
	}

	/// Run `Action` with the ambient correlation extended by `Correlation`.
	pub fn With_Correlation<Result>(
		&mut self,

		Correlation: Correlation,

		Action: impl FnOnce(&mut Registry) -> Result,
	) -> Result {
		let Previous = self.Correlation.clone();

		self.Correlation = Merge_Correlation(&Previous, &Correlation, self.Limits.Identifier);

		let Outcome = Action(self);

		self.Correlation = Previous;

		Outcome
	}

	/// Record one structured diagnostic event in this registry.
	pub fn Record(&mut self, Code: Code, Message: &str, Fields: &[(&str, &str)]) -> Record {
		let Record = Record {
			TimestampMillis: Now_Millis(),

			Severity: Code.Default_Severity(),

			Code,

			Message: Bound_Text(Message, self.Limits.Message),

			Correlation: self.Correlation.clone(),

			Fields: Normalize_Fields(Fields, self.Limits),
		};

		self.Total = self.Total.saturating_add(1);

		let Position = self.Counters.iter().position(|(Entry, _)| *Entry == Code);

		match Position {
			Some(Index) => {
				self.Counters[Index].1 = self.Counters[Index].1.saturating_add(1);
			},

			None if self.Counters.len() < self.Limits.Code => self.Counters.push((Code, 1)),

			None => self.Dropped = self.Dropped.saturating_add(1),
		}

		self.Recent.push_back(Record.clone());

		while self.Recent.len() > self.Limits.Recent {
			self.Recent.pop_front();
		}

		Record
	}

	/// Read a defensive snapshot of counters and recent records.
	pub fn Read(&self) -> Snapshot {
		Snapshot {
			Total: self.Total,

			Dropped: self.Dropped,

			Distinct: self.Counters.len(),

			Counters: self.Counters.clone(),

			Recent: self.Recent.iter().cloned().collect(),
		}
	}

	/// Clear every counter, recent record and the ambient correlation.
	pub fn Reset(&mut self) {
		self.Total = 0;

		self.Dropped = 0;

		self.Counters.clear();

		self.Recent.clear();

		self.Correlation = Correlation::default();
	}
}

/// Render one record as a single-line canonical JSON object.
pub fn Render_JSON(Record: &Record) -> String {
	let mut Out = String::from("{\"timestampMillis\":");

	Out.push_str(&Record.TimestampMillis.to_string());

	Out.push_str(",\"severity\":");

	Out.push_str(&Quote(Record.Severity.As_Str()));

	Out.push_str(",\"code\":");

	Out.push_str(&Quote(Record.Code.As_Str()));

	Out.push_str(",\"message\":");

	Out.push_str(&Quote(&Record.Message));

	Push_Correlation_JSON(&mut Out, "sessionID", &Record.Correlation.SessionID);

	Push_Correlation_JSON(&mut Out, "runID", &Record.Correlation.RunID);

	Push_Correlation_JSON(&mut Out, "requestID", &Record.Correlation.RequestID);

	Out.push_str(",\"fields\":{");

	let mut Fields: Vec<&(String, String)> = Record.Fields.iter().collect();

	Fields.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (Index, (Key, Value)) in Fields.iter().enumerate() {
		if Index > 0 {
			Out.push(',');
		}

		Out.push_str(&Quote(Key));

		Out.push(':');

		Out.push_str(&Quote(Value));
	}

	Out.push_str("}}");

	Out
}

/// Render one record as a human-readable `[SEVERITY] code "message" ...` line.
pub fn Render_Text(Record: &Record) -> String {
	let mut Parts: Vec<String> = vec![
		format!("[{}]", Record.Severity.As_Str().to_uppercase()),

		Record.Code.As_Str().to_string(),

		Quote(&Record.Message),
	];

	if let Some(Value) = &Record.Correlation.SessionID {
		Parts.push(format!("sessionID={}", Quote(Value)));
	}

	if let Some(Value) = &Record.Correlation.RunID {
		Parts.push(format!("runID={}", Quote(Value)));
	}

	if let Some(Value) = &Record.Correlation.RequestID {
		Parts.push(format!("requestID={}", Quote(Value)));
	}

	let mut Fields: Vec<&(String, String)> = Record.Fields.iter().collect();

	Fields.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (Key, Value) in Fields {
		Parts.push(format!("{}={}", Key, Quote(Value)));
	}

	Parts.join(" ")
}

static GLOBAL: Mutex<Registry> = Mutex::new(Registry::New());

fn Lock() -> MutexGuard<'static, Registry> {
	match GLOBAL.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Record one event in the process-global registry.
pub fn Record(Code: Code, Message: &str, Fields: &[(&str, &str)]) -> Record {
	Lock().Record(Code, Message, Fields)
}

/// Run `Action` with the process-global registry's ambient correlation extended.
pub fn With_Correlation<Result>(
	Correlation: Correlation,

	Action: impl FnOnce(&mut Registry) -> Result,
) -> Result {
	Lock().With_Correlation(Correlation, Action)
}

/// Read a snapshot of the process-global registry.
pub fn Read() -> Snapshot {
	Lock().Read()
}

/// Clear the process-global registry.
pub fn Reset() {
	Lock().Reset();
}

fn Bound_Text(Value: &str, Maximum: usize) -> String {
	Value.chars().take(Maximum).collect()
}

fn Normalize_Identifier(Value: &Option<String>, Maximum: usize) -> Option<String> {
	let Text = Value.as_deref()?;

	let Bounded = Bound_Text(Text, Maximum);

	if Bounded.is_empty() { None } else { Some(Bounded) }
}

fn Merge_Correlation(Ambient: &Correlation, Explicit: &Correlation, Maximum: usize) -> Correlation {
	Correlation {
		SessionID: Normalize_Identifier(&Explicit.SessionID, Maximum)
			.or_else(|| Normalize_Identifier(&Ambient.SessionID, Maximum)),

		RunID: Normalize_Identifier(&Explicit.RunID, Maximum)
			.or_else(|| Normalize_Identifier(&Ambient.RunID, Maximum)),

		RequestID: Normalize_Identifier(&Explicit.RequestID, Maximum)
			.or_else(|| Normalize_Identifier(&Ambient.RequestID, Maximum)),
	}
}

fn Normalize_Fields(Fields: &[(&str, &str)], Limits: Limits) -> Vec<(String, String)> {
	let mut Normalized: Vec<(String, String)> = Vec::new();

	for (Raw_Key, Raw_Value) in Fields {
		if Normalized.len() >= Limits.Field {
			break;
		}

		if Raw_Key.is_empty()
			|| *Raw_Key == "__proto__"
			|| *Raw_Key == "constructor"
			|| *Raw_Key == "prototype"
			|| Normalized.iter().any(|(Key, _)| Key.as_str() == *Raw_Key)
		{
			continue;
		}

		Normalized.push((
			Bound_Text(Raw_Key, Limits.FieldText),
			Bound_Text(Raw_Value, Limits.FieldText),
		));
	}

	Normalized.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Normalized
}

fn Push_Correlation_JSON(Out: &mut String, Key: &str, Value: &Option<String>) {
	if let Some(Text) = Value {
		Out.push(',');

		Out.push_str(&Quote(Key));

		Out.push(':');

		Out.push_str(&Quote(Text));
	}
}

fn Quote(Value: &str) -> String {
	let mut Out = String::with_capacity(Value.len() + 2);

	Out.push('"');

	for Character in Value.chars() {
		match Character {
			'"' => Out.push_str("\\\""),

			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Control if (Control as u32) < 0x20 => {
				Out.push_str(&format!("\\u{:04x}", Control as u32));
			},

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}

fn Now_Millis() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Elapsed| Elapsed.as_millis() as u64)
		.unwrap_or(0)
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Stable_Registry_Round_Trips_Every_Code() {
		let mut Seen: Vec<&str> = Vec::new();

		for Entry in Code::All {
			let Text = Entry.As_Str();

			assert!(!Text.is_empty());

			assert!(!Seen.contains(&Text), "duplicate code {}", Text);

			Seen.push(Text);

			assert_eq!(Code::From_Str(Text), Some(Entry));
		}

		assert_eq!(Code::From_Str("unknown.code"), None);

		assert_eq!(
			Code::BridgeDiagnosticDeliveryFailed.Default_Severity(),
			Severity::Warn
		);

		assert_eq!(Code::BridgeHandlerFailed.Default_Severity(), Severity::Error);

		assert_eq!(
			Code::MistMalformedReplySuppressed.Default_Severity(),
			Severity::Info
		);
	}

	#[test]
	fn Counters_Aggregate_And_Bounds_Hold() {
		let mut Registry = Registry::With_Limits(Limits {
			Code: 2,

			Recent: 3,

			..Limits::default()
		});

		for Index in 0..5 {
			Registry.Record(
				Code::MistMalformedReply,
				&format!("event {}", Index),
				&[("method", "getThing")],
			);
		}

		Registry.Record(Code::MistRequestTimeout, "timeout", &[]);

		Registry.Record(Code::MistInvokeDisconnected, "overflow", &[]);

		Registry.Record(Code::MistRequestTimeout, "timeout again", &[]);

		let Snapshot = Registry.Read();

		assert_eq!(Snapshot.Total, 8);

		assert_eq!(Snapshot.Distinct, 2);

		assert_eq!(Snapshot.Dropped, 1);

		assert_eq!(
			Snapshot.Counters,
			vec![(Code::MistMalformedReply, 5), (Code::MistRequestTimeout, 2)]
		);

		assert_eq!(Snapshot.Recent.len(), 3);

		assert_eq!(Snapshot.Recent[0].Message, "timeout");

		assert_eq!(Snapshot.Recent[1].Message, "overflow");

		assert_eq!(Snapshot.Recent[2].Message, "timeout again");

		Registry.Reset();

		let Cleared = Registry.Read();

		assert_eq!(Cleared.Total, 0);

		assert!(Cleared.Counters.is_empty());

		assert!(Cleared.Recent.is_empty());
	}

	#[test]
	fn Correlation_Propagates_And_Restores() {
		let mut Registry = Registry::New();

		let Outer = Correlation {
			SessionID: Some("session-1".into()),

			RunID: Some("run-1".into()),

			RequestID: None,
		};

		Registry.With_Correlation(Outer, |Registry| {
			Registry.Record(Code::MistInvokeDisconnected, "outer", &[]);

			Registry.With_Correlation(
				Correlation {
					SessionID: None,

					RunID: None,

					RequestID: Some("request-9".into()),
				},
				|Registry| {
					Registry.Record(Code::MistRequestTimeout, "inner", &[]);
				},
			);

			Registry.Record(Code::MistRequestTimeout, "after", &[]);
		});

		Registry.Record(Code::MistMalformedReply, "outside", &[]);

		let Snapshot = Registry.Read();

		let Outer_Correlation = &Snapshot.Recent[0].Correlation;

		assert_eq!(Outer_Correlation.SessionID.as_deref(), Some("session-1"));

		assert_eq!(Outer_Correlation.RunID.as_deref(), Some("run-1"));

		assert_eq!(Outer_Correlation.RequestID, None);

		let Inner_Correlation = &Snapshot.Recent[1].Correlation;

		assert_eq!(Inner_Correlation.SessionID.as_deref(), Some("session-1"));

		assert_eq!(Inner_Correlation.RunID.as_deref(), Some("run-1"));

		assert_eq!(Inner_Correlation.RequestID.as_deref(), Some("request-9"));

		assert_eq!(Snapshot.Recent[2].Correlation.RequestID, None);

		let Outside = &Snapshot.Recent[3].Correlation;

		assert_eq!(Outside.SessionID, None);

		assert_eq!(Outside.RunID, None);

		assert_eq!(Outside.RequestID, None);
	}

	#[test]
	fn Renderers_Escape_Sort_And_Omit_Absent_Identifiers() {
		let Record = Record {
			TimestampMillis: 1234,

			Severity: Severity::Warn,

			Code: Code::MistRequestTimeout,

			Message: "RPC timed out \"quoted\"\nline".into(),

			Correlation: Correlation {
				SessionID: Some("session-1".into()),

				RunID: Some("run-2".into()),

				RequestID: None,
			},

			Fields: vec![("method".into(), "getThing".into()), ("id".into(), "7".into())],
		};

		let Json = Render_JSON(&Record);

		assert!(!Json.contains('\n'));

		assert_eq!(
			Json,
			"{\"timestampMillis\":1234,\"severity\":\"warn\",\"code\":\"wind.mist.request-timeout\",\"message\":\"RPC timed out \\\"quoted\\\"\\nline\",\"sessionID\":\"session-1\",\"runID\":\"run-2\",\"fields\":{\"id\":\"7\",\"method\":\"getThing\"}}"
		);

		assert_eq!(
			Render_Text(&Record),
			"[WARN] wind.mist.request-timeout \"RPC timed out \\\"quoted\\\"\\nline\" sessionID=\"session-1\" runID=\"run-2\" id=\"7\" method=\"getThing\""
		);

		let Bare = Record {
			Correlation: Correlation::default(),

			Fields: Vec::new(),

			..Record
		};

		assert_eq!(
			Render_JSON(&Bare),
			"{\"timestampMillis\":1234,\"severity\":\"warn\",\"code\":\"wind.mist.request-timeout\",\"message\":\"RPC timed out \\\"quoted\\\"\\nline\",\"fields\":{}}"
		);

		assert_eq!(
			Render_Text(&Bare),
			"[WARN] wind.mist.request-timeout \"RPC timed out \\\"quoted\\\"\\nline\""
		);
	}

	#[test]
	fn Fields_Are_Bounded_Sorted_And_Deduplicated() {
		let Limits = Limits {
			Field: 2,

			FieldText: 4,

			..Limits::default()
		};

		let Fields = Normalize_Fields(
			&[
				("zeta", "123456"),
				("alpha", "ok"),
				("alpha", "duplicate"),
				("beta", "third"),
				("__proto__", "forbidden"),
			],
			Limits,
		);

		assert_eq!(
			Fields,
			vec![("alph".into(), "ok".into()), ("zeta".into(), "1234".into())]
		);
	}

	#[test]
	fn Global_Record_Read_And_Reset() {
		Reset();

		let Record = super::Record(Code::BridgeHandlerFailed, "handler threw", &[("channel", "sky://a")]);

		assert_eq!(Record.Severity, Severity::Error);

		assert!(Record.TimestampMillis > 0);

		let Snapshot = Read();

		assert_eq!(Snapshot.Total, 1);

		assert_eq!(Snapshot.Counters, vec![(Code::BridgeHandlerFailed, 1)]);

		Reset();

		assert_eq!(Read().Total, 0);
	}
}

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
