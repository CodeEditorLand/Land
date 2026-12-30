//! # Hosted::Test::Behavior::Text::Splice_Refuses_Equal_Zero_Length_Spans: equal empty splice spans
//!
//! ## Contract
//!
//! - `Text::Splice::Fn` MUST refuse two equal zero-length spans at one offset
//!   while still allowing adjacent edits.

/// `Text::Splice::Fn` refuses equal zero-length spans at one offset.
#[test]
fn Fn() {

	let Equal =
		vec![(2usize, 2usize, "a".to_string()), (2, 2, "b".to_string())];

	assert!(Text::Splice::Fn("abcd", &Equal).is_err());

	assert_eq!(
		Text::Splice::Fn(
			"abcd",

			&[(2, 2, "a".to_string()), (3, 3, "b".to_string())]
		)
		.unwrap(),

		"abacbd"
	);

	assert_eq!(
		Text::Splice::Fn(
			"abcd",

			&[(0, 2, "X".to_string()), (2, 2, "Y".to_string())]
		)
		.unwrap(),

		"XYcd"
	);
}

use Hosted::Text;
