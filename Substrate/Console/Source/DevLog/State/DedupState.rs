//! # DevLog::State::DedupState: rolling dedup state for consecutive lines

/// Rolling dedup state for consecutive identical lines.
pub struct StateDedupState {
	/// The key (tag and message) of the last printed line.
	pub LastKey: String,

	/// How many times the current key has been collapsed.
	pub Count: u64,
}
