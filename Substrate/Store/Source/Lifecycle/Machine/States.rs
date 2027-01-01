//! # LibraryStore::Lifecycle::Machine::States: the state set of one machine
//!
//! ## Contract
//!
//! - `Fn(<Row>, <Machine>) -> Vec<String>`: MUST return every `From` and `To`
//!   state of that machine, sorted and deduplicated.
//!
//! ## Limits
//!
//! - Pure projection over the transition rows; no store is opened.
//! - Cohesive query: one machine's state set.

/// The states a machine can be in (every `From` and `To`), sorted.
pub fn Fn(
	Row: &[crate::Lifecycle::Machine::Type],

	Machine: &str,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Each in Row.iter().filter(|Each| Each.Machine == Machine) {
		Out.push(Each.From.clone());

		Out.push(Each.To.clone());
	}

	Out.sort();

	Out.dedup();

	Out
}
