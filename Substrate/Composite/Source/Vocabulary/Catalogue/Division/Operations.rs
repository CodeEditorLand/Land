//! # Composite::Vocabulary::Catalogue::Division::Operations: Division::Operations

impl Division {
	/// The four Operations of this Division.
	pub const fn Operations(self) -> [&'static str; 4] {
		match self {
			Division::Survey => ["Locate", "Inventory", "Watch", "Acquire"],

			Division::Notation => ["Encode", "Seal", "Resolve", "Convert"],

			Division::Archive => ["Store", "Index", "Project", "Recover"],

			Division::Reason => ["Parse", "Extract", "Query", "Infer"],

			Division::Formation => {
				["Bind", "Constrain", "Resolve", "Specialise"]
			},

			Division::Fabrication => ["Lower", "Emit", "Patch", "Compile"],

			Division::Motion => ["Enqueue", "Schedule", "Invoke", "Cancel"],

			Division::Continuity => {
				["Transition", "Replicate", "Merge", "Reconcile"]
			},

			Division::Exchange => ["Route", "Stream", "Batch", "Deliver"],

			Division::Custody => ["Grant", "Acquire", "Isolate", "Release"],

			Division::Interaction => ["Edit", "Render", "Input", "Present"],

			Division::Evidence => ["Measure", "Verify", "Explain", "Publish"],
		}
	}
}

use super::CatalogueDivision as Division;
