//! # Syntactic::Test::Library::source_edit_constructor_refuses_invalid_spans: source edit constructor refuses invalid spans

#[test]
fn Fn() {
	let Edit = Patch::Edit::PatchEdit::New("abc", 1, 2, "X").expect("valid");

	assert_eq!(Edit.Expected, "b");

	assert_eq!(Patch::Fn::Fn("abc", &[Edit]), Ok("aXc".to_string()));

	assert_eq!(
		Patch::Edit::PatchEdit::New("é", 0, 1, "e"),
		Err(Patch::Refusal::PatchRefusal::Boundary)
	);

	assert_eq!(
		Patch::Edit::PatchEdit::New("abc", 0, 4, ""),
		Err(Patch::Refusal::PatchRefusal::Range)
	);

	let Overlap = vec![
		Patch::Edit::PatchEdit::New("abc", 0, 2, "X").expect("valid"),
		Patch::Edit::PatchEdit::New("abc", 1, 3, "Y").expect("valid"),
	];

	assert_eq!(
		Patch::Fn::Fn("abc", &Overlap),
		Err(Patch::Refusal::PatchRefusal::Overlap)
	);
}

use Syntactic::Text::Patch;
