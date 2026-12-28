//! # Factory::Test::Library::Reference::Reference_Is_Derived_From_The_Tables: derived reference
//!
//! ## Contract
//!
//! - `Factory::Reference::Fn` contains the `Texted` row, its composition and
//!   example, and the atom list from the compiled tables.

#[test]
fn Fn() {

	let Reference =
		Factory::Reference::Fn().expect("the shared lexicon compiles");

	assert!(
		Reference.contains("| 1 | `Texted` | `Value, Key, Fallback` |"),

		"{Reference}"
	);

	assert!(
		Reference.contains("Key(Key) |> Texted |> Or(Fallback)"),

		"{Reference}"
	);

	assert!(Reference.contains("T!(Digest(Prior, Key))"), "{Reference}");

	assert!(
		Reference.contains("Atom: Key(Key), Child(Key), First, Texted"),

		"{Reference}"
	);
}
