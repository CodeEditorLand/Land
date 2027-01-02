//! # Hosted::ErrorTaxonomy::Test::Map_Every_Legacy_Variant_Once_And_Round_Trip: map every legacy variant once and round trip

#[test]
fn Fn() {
	for Each in Table::Const {
		if Each.From_Enum.is_empty() {
			continue;
		}

		assert_eq!(Each.From_Enum, Each.To_Enum, "{}", Each.Code);

		let Origins = Table::Const
			.iter()
			.filter(|Other| Other.From_Enum == Each.From_Enum)
			.count();

		assert_eq!(Origins, 1, "{} has {Origins} origins", Each.From_Enum);
	}
}

use super::super::Entry::Table;
