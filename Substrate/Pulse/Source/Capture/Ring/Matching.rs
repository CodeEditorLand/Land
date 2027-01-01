//! # Pulse::Capture::Ring::Matching: retained entries matching a watch
//!
//! ## Contract
//!
//! - `Fn(&Ring::CaptureRing, &Record::Watch::RecordWatch) ->
//!   Vec<&Record::Entry::Struct>` MUST select entries by `Word` and/or
//!   `Contains` substring, oldest first.
//!
//! ## Limits
//!
//! - Returns borrowed entries; no copy and no removal.

/// Retained entries matching a watch, oldest first.
pub fn Fn<'a>(
	Ring: &'a super::CaptureRing,

	Watch: &crate::Record::Watch::RecordWatch,
) -> Vec<&'a crate::Record::Entry::Struct> {
	Ring.Body
		.Entries
		.iter()
		.filter(|Each| crate::Record::Watch::Matches::Fn(Watch, Each))
		.collect()
}
