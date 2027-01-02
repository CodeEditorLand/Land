//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Pump_Logs: read one streamed pipe into correlated log records until EOF

/// Reads one streamed pipe into correlated log records until EOF.
pub(in crate::Platform::Process::Supervisor::Runtime) async fn Fn(
	mut Receiver: mpsc::Receiver<Vec<u8>>,

	Stream: Log_Stream,

	Sink: Event_Sink,

	Name: String,

	Correlation: String,

	Generation: u32,

	Sequence: Arc<AtomicU64>,

	PID_Slot: Arc<AtomicU32>,
) {
	let mut Pending = Vec::new();

	while let Some(Chunk) = Receiver.recv().await {
		for Line in
			Push_Log_Chunk(&mut Pending, &Chunk, Limit::Max_Log_Line::Const)
		{
			Emit_Log(
				&Sink,
				&Name,
				&Correlation,
				&PID_Slot,
				Generation,
				Stream,
				&Sequence,
				Line,
			);
		}
	}

	if let Some(Line) = Flush_Log_Pending(&mut Pending) {
		Emit_Log(
			&Sink,
			&Name,
			&Correlation,
			&PID_Slot,
			Generation,
			Stream,
			&Sequence,
			Line,
		);
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU32, AtomicU64},
};

use tokio::sync::mpsc;

use crate::Platform::Process::Supervisor::{
	Supervisor_Event::Event_Sink,
	Log_Record::Flush_Log_Pending,
	Log_Record::Log_Stream,
	Log_Record::Push_Log_Chunk,
	Runtime::{Attempt::Emit_Log::Fn as Emit_Log, Limit},
};
