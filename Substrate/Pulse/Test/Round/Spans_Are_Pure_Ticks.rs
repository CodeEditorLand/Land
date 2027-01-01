//! # Pulse::Test::Round::Spans_Are_Pure_Ticks: pure span arithmetic
//!
//! ## Contract
//!
//! - `Span::New::Fn(<Name>, <Start>, <End>)` MUST build the canonical span row
//!   whose `Ticks::Fn` is `End - Start`, `Live::Fn` is true for a forward span
//!   and `Overlaps::Fn` is true for intersecting spans.
//! - `Record::Entry::Struct` is the canonical `Evidential::Record::Row::Row`;
//!   `Evidential::Record::Row::Line(&Row::New(<Word>, <Fields>))` MUST render a
//!   tab-separated line.
//!
//! ## Limits
//!
//! - Fixed spans only; no clock or async timing.

#[test]
fn Fn() {
	let One = Span::New::Fn("build", 10, 20);

	assert_eq!(Span::Ticks::Fn(&One), 10);

	assert!(Span::Live::Fn(&One));

	assert!(Span::Overlaps::Fn(&One, &Span::New::Fn("test", 15, 25)));

	assert!(!Span::Overlaps::Fn(&One, &Span::New::Fn("late", 30, 40)));

	assert_eq!(
		Evidential::Record::Row::Line(&Evidential::Record::Row::New(
			Word::Done,
			&["a"]
		)),
		"done\ta"
	);
}

use Evidential::Record::Word::Enum::RecordWord as Word;
use Pulse::Span;
