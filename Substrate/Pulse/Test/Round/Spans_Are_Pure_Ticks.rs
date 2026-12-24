//! # Pulse::Test::Round::Spans_Are_Pure_Ticks: pure span arithmetic
//!
//! ## Contract
//!
//! - `Span::Struct::New(<Name>, <Start>, <End>)` MUST report `Ticks()` as `End
//!   - Start`, `Live()` for a forward span and `Overlaps` for intersecting
//!   spans.
//! - `Record::Entry::Struct::New(<Word>, <Fields>).Text()` MUST render a
//!   tab-separated line.
//!
//! ## Limits
//!
//! - Fixed spans only; no clock or async timing.

use Evidential::Record::Word::Enum::Enum as Word;

use Pulse::Record::Entry::Struct as Entry;

use Pulse::Span::Struct as Span;

#[test]
fn Fn() {
	let One = Span::New("build", 10, 20);

	assert_eq!(One.Ticks(), 10);

	assert!(One.Live());

	assert!(One.Overlaps(&Span::New("test", 15, 25)));

	assert!(!One.Overlaps(&Span::New("late", 30, 40)));

	assert_eq!(Entry::New(Word::Done, &["a"]).Text(), "done\ta");
}
