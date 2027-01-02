//! # Hosted::ErrorTaxonomy::Test::Keep_Codes_Unique_And_Well_Formed: keep codes unique and well formed

#[test]
fn Fn() {
	for (Index, Each) in Table::Const.iter().enumerate() {
		assert!(Each.Code.starts_with("common."), "{}", Each.Code);

		assert!(
			Each.Code.chars().all(|Character| {
				Character.is_ascii_lowercase()
					|| Character.is_ascii_digit()
					|| Character == '.'
					|| Character == '-'
			}),
			"{}",
			Each.Code
		);

		assert!(!Each.Variant.is_empty(), "{}", Each.Code);

		assert!(!Each.Message.is_empty(), "{}", Each.Code);

		for Other in &Table::Const[Index + 1..] {
			assert_ne!(Each.Code, Other.Code, "duplicate code");

			assert_ne!(Each.Variant, Other.Variant, "duplicate variant");
		}
	}

	assert_eq!(
		Find::Fn(UnknownCode::Const).map(|Each| Each.Variant),
		Some("Unknown")
	);
}

use super::super::Entry::Table;
use super::super::Lookup::Find;
use super::super::Lookup::UnknownCode;
