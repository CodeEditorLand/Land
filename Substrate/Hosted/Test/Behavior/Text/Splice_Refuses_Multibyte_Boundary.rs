//! # Hosted::Test::Behavior::Text::Splice_Refuses_Multibyte_Boundary: multibyte splice refusal
//!
//! ## Contract
//!
//! - `Text::Splice` MUST refuse edits whose boundaries split a UTF-8 character.

/// `Text::Splice` refuses edits whose boundaries split a UTF-8 character.
#[test]
fn Fn() {

	assert!(
		Text::Splice::Fn("é", &vec![(1usize, 1usize, "x".to_string())])
			.is_err()
	);

	assert_eq!(Text::Splice::Fn("é", &[(0, 2, "e".to_string())]).unwrap(), "e");

	assert_eq!(
		Text::Splice::Fn("aé b", &[(0, 1, "A".to_string())]).unwrap(),

		"Aé b"
	);
}

use Hosted::Text;
