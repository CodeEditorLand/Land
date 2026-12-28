//! # Syntactic::Test::Library::source_edit_constructor_refuses_invalid_spans

#[test]
fn Fn() {

	let Edit = Patch::Edit::Struct::New("abc", 1, 2, "X").expect("valid");

	assert_eq!(Edit.Expected, "b");

	assert_eq!(Patch::Fn::Fn("abc", &[Edit]), Ok("aXc".to_string()));

	assert_eq!(
		Patch::Edit::Struct::New("é", 0, 1, "e"),

		Err(Patch::Refusal::Enum::Boundary)
	);

	assert_eq!(
		Patch::Edit::Struct::New("abc", 0, 4, ""),

		Err(Patch::Refusal::Enum::Range)
	);

	let Overlap = vec![
		Patch::Edit::Struct::New("abc", 0, 2, "X").expect("valid"),

		Patch::Edit::Struct::New("abc", 1, 3, "Y").expect("valid"),
	];

	assert_eq!(
		Patch::Fn::Fn("abc", &Overlap),

		Err(Patch::Refusal::Enum::Overlap)
	);
}

use Syntactic::Text::Patch;
