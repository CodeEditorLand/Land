//! # TestSupport::Stage::Capture::Rows: captured stage records as Container rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<RecordRow>`: projects every captured `Hosted::Stage::Record`
//!   into its canonical `Carrier::Container<Hosted::Stage::StageRecordKind>`
//!   row, in capture order.
//!
//! ## Limits
//!
//! - Read-only; leaves the capture list untouched.

/// Project every captured stage record into its canonical Container row.
pub fn Fn() -> Vec<super::RecordRow> {

	super::CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.enumerate()
		.map(|(Index, Record)| {
			Record.Into_Container(format!("stage/{}/{}", Record.Stage, Index))
		})
		.collect()
}
