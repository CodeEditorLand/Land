//! # Composite::Vocabulary::Catalogue::Division::Valid_Operation: Division::Valid_Operation

impl Division {

	/// Compile-time check that the Division owns the Operation literal.
	pub const fn Valid_Operation(self, Operation:&str) -> bool {
		const fn Same(Left:&[u8], Right:&[u8]) -> bool {
			if Left.len() != Right.len() {
				return false;
			}

			let mut Index = 0;

			while Index < Left.len() {
				if Left[Index] != Right[Index] {
					return false;
				}

				Index += 1;
			}

			true
		}

		let Op = Operation.as_bytes();

		match self {
			Division::Survey => {
				Same(Op, b"Locate")

					|| Same(Op, b"Inventory")

					|| Same(Op, b"Watch")

					|| Same(Op, b"Acquire")
			},

			Division::Notation => {
				Same(Op, b"Encode")

					|| Same(Op, b"Seal")

					|| Same(Op, b"Resolve")

					|| Same(Op, b"Convert")
			},

			Division::Archive => {
				Same(Op, b"Store")

					|| Same(Op, b"Index")

					|| Same(Op, b"Project")

					|| Same(Op, b"Recover")
			},

			Division::Reason => {
				Same(Op, b"Parse")

					|| Same(Op, b"Extract")

					|| Same(Op, b"Query")

					|| Same(Op, b"Infer")
			},

			Division::Formation => {
				Same(Op, b"Bind")

					|| Same(Op, b"Constrain")

					|| Same(Op, b"Resolve")

					|| Same(Op, b"Specialise")
			},

			Division::Fabrication => {
				Same(Op, b"Lower")

					|| Same(Op, b"Emit")

					|| Same(Op, b"Patch")

					|| Same(Op, b"Compile")
			},

			Division::Motion => {
				Same(Op, b"Enqueue")

					|| Same(Op, b"Schedule")

					|| Same(Op, b"Invoke")

					|| Same(Op, b"Cancel")
			},

			Division::Continuity => {
				Same(Op, b"Transition")

					|| Same(Op, b"Replicate")

					|| Same(Op, b"Merge")

					|| Same(Op, b"Reconcile")
			},

			Division::Exchange => {
				Same(Op, b"Route")

					|| Same(Op, b"Stream")

					|| Same(Op, b"Batch")

					|| Same(Op, b"Deliver")
			},

			Division::Custody => {
				Same(Op, b"Grant")

					|| Same(Op, b"Acquire")

					|| Same(Op, b"Isolate")

					|| Same(Op, b"Release")
			},

			Division::Interaction => {
				Same(Op, b"Edit")

					|| Same(Op, b"Render")

					|| Same(Op, b"Input")

					|| Same(Op, b"Present")
			},

			Division::Evidence => {
				Same(Op, b"Measure")

					|| Same(Op, b"Verify")

					|| Same(Op, b"Explain")

					|| Same(Op, b"Publish")
			},
		}
	}
}

use super::CatalogueDivision as Division;
