//! # Composite::Vocabulary::Catalogue::Division::Valid_Operation: Division::Valid_Operation

impl Division {
	/// Compile-time check that the Division owns the Operation literal.
	pub const fn Valid_Operation(self, Operation: &str) -> bool {
		const fn Same(Left: &[u8], Right: &[u8]) -> bool {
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

		let Operations = self.Operations();

		let Op = Operation.as_bytes();

		let mut Index = 0;

		while Index < Operations.len() {
			if Same(Operations[Index].as_bytes(), Op) {
				return true;
			}

			Index += 1;
		}

		false
	}
}

use super::CatalogueDivision as Division;
