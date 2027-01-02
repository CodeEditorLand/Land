//! # Evidential::Test::Round::Words: every record word round-trips

/// Every `Word` MUST round-trip through `Name()`/`Parse()`.
#[test]
fn Fn() {
	for Each in RecordWord::All() {
		assert_eq!(RecordWord::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(RecordWord::All().len(), 43);

	assert_eq!(RecordWord::Repository.Name(), "repo");

	assert_eq!(RecordWord::Parse("Repository"), None);

	assert_eq!(RecordWord::Parse("absent"), None);
}

use Evidential::Record::Word::Enum::RecordWord;
