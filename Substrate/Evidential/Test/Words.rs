//! # Evidential::Test::Round::Words: every record word round-trips

/// Every `Word` MUST round-trip through `Name()`/`Parse()`.
#[test]
fn Fn() {

	for Each in Enum::All() {
		assert_eq!(Enum::Parse(Each.Name()), Some(Each));
	}
}

use Evidential::Record::Word::Enum::Enum;
