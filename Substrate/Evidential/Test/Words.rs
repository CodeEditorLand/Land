//! # Evidential::Test::Round::Words: every record word round-trips

/// Every `Word` MUST round-trip through `Name()`/`Parse()`.
#[test]
fn Fn() {

	for Each in RecordWord::All() {
		assert_eq!(RecordWord::Parse(Each.Name()), Some(Each));
	}
}

use Evidential::Record::Word::Enum::RecordWord;
