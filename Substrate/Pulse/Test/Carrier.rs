//! # Pulse::Test::Carrier: canonical span, watch, ring and entry row behavior

#[test]
fn Span_Watch_Ring_And_Entry_Rows_Are_Canonical() {

	let Span = Pulse::Span::New::Fn("gate", 1, 5);

	assert!(Span.Validate().is_ok());

	let Range = Pulse::Carrier::Span_Range(&Span);

	assert_eq!(Range.Start, Carrier::ContainerCount::New(1));

	assert_eq!(Range.End, Carrier::ContainerCount::New(5));

	let Watch = Pulse::Record::Watch::New(Some(Word::Note), None);

	assert!(Watch.Validate().is_ok());

	let Ring = Pulse::Capture::Ring::New::Fn(2);

	assert!(Ring.Validate().is_ok());

	assert_eq!(
		Pulse::Carrier::Ring_Capacity(&Ring),

		Carrier::ContainerCount::New(2)
	);

	let Entry: Pulse::Carrier::EntryRow =
		Evidential::Record::Row::New(Word::Note, &["a"]);

	assert!(Evidential::Record::Row::Validate_Record(&Entry.Body).is_ok());
}

use Evidential::Record::Word::Enum::RecordWord as Word;
