//! # LibraryStore::Lifecycle::Machine::Advance: the pure `(state, event) -> state` reducer
//!
//! ## Contract
//!
//! - `Fn(<Row>, <Machine>, <From>, <Event>) -> Result`: MUST return the `To`
//!   state of the matching transition.
//! - An event with no transition from the current state MUST be refused by name
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure lookup over the transition rows; no store is opened.
//! - Cohesive step: one machine's event transition.

/// The pure reducer: the state an event leads to from `From`, or a named
/// refusal.
pub fn Fn(
	Row: &[crate::Lifecycle::Machine::Type],

	Machine: &str,

	From: &str,

	Event: &str,
) -> Result<String, String> {
	Row.iter()
		.find(|Each| {
			Each.Machine == Machine && Each.From == From && Each.Event == Event
		})
		.map(|Each| Each.To.clone())
		.ok_or_else(|| {
			format!(
				"machine `{Machine}` has no transition `{Event}` from `{From}`"
			)
		})
}
