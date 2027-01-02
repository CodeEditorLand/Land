//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Emit_Log: emit one correlated log record with the next per-attempt sequence

/// Emits one correlated log record with the next per-attempt sequence.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn(
	Sink: &Event_Sink,

	Name: &str,

	Correlation: &str,

	PID_Slot: &AtomicU32,

	Generation: u32,

	Stream: Log_Stream,

	Sequence: &AtomicU64,

	Line: String,
) {
	let Next = Sequence.fetch_add(1, Ordering::Relaxed).saturating_add(1);

	Sink(Supervisor_Event::Log(Log_Record {
		Name: Name.to_string(),

		Correlation: Correlation.to_string(),

		PID: PID_Slot.load(Ordering::Relaxed),

		Generation,

		Stream,

		Sequence: Next,

		Line,
	}));
}

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::Platform::Process::Supervisor::{
	Supervisor_Event::Event_Sink,
	Log_Record::Log_Record,
	Log_Record::Log_Stream,
	Supervisor_Event::Supervisor_Event,
};
