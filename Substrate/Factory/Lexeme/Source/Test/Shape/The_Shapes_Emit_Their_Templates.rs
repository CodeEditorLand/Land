//! # Lexeme::Test::Shape::The_Shapes_Emit_Their_Templates: shape templates
//!
//! ## Contract
//!
//! - Every shape template expansion is deterministic and preserves the
//!   identifiers named by its input expression; exact token spelling is owned
//!   by the shared template owner, not snapshotted here.

#[test]
fn Fn() {
	let Cases = [
		(r#"Texted(Param, "commandID", "")"#, "commandID"),
		(r#"Digest(&Prior, "Digest")"#, "Prior"),
		(r#"Digest(&Prior, "Digest")"#, "Digest"),
		("Locked(self.initialized)", "initialized"),
		(r#"Spanned(Result, "{}: {}", "label")"#, "label"),
		("Keyed(Table)", "Table"),
		("Identified(Value)", "Value"),
		("Texted_List(Items)", "Items"),
		("Keyed_List(Items)", "Items"),
	];

	for (Input, Expected) in Cases {
		let Expanded = Expand(Input);

		assert!(!Expanded.is_empty());

		assert!(Expanded.contains(Expected), "{Input} -> {Expanded}");

		assert_eq!(
			Expanded,
			Expand(Input),
			"template expansion is deterministic: {Input}"
		);
	}
}

use crate::Test::Support::Expand::Fn as Expand;
