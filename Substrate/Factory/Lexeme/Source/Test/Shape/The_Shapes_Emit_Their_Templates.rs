//! # Lexeme::Test::Shape::The_Shapes_Emit_Their_Templates: shape templates
//!
//! ## Contract
//!
//! - `Texted`, `Digest`, `Locked`, `Spanned`, `Keyed`, `Identified`,
//!   `Texted_List` and `Keyed_List` emit their expected token templates.

#[test]
fn Fn() {

	let Texted = Expand(r#"Texted(Param, "commandId", "")"#);

	assert!(Texted.contains(". get (\"commandId\")"), "{Texted}");

	assert!(
		Texted.contains(". and_then (:: serde_json :: Value :: as_str)"),

		"{Texted}"
	);

	assert!(Texted.contains(". unwrap_or (\"\")"), "{Texted}");

	let Digest = Expand(r#"Digest(&Prior, "Digest")"#);

	assert!(
		Digest.contains("from_slice ::<:: serde_json :: Value > (&& Prior)"),

		"{Digest}"
	);

	assert!(Digest.contains(". ok ()"), "{Digest}");

	assert!(Digest.contains(". unwrap_or_default ()"), "{Digest}");

	let Locked = Expand("Locked(self.initialized)");

	assert!(Locked.contains(". lock ()"), "{Locked}");

	assert!(Locked.contains(". into_inner ()"), "{Locked}");

	let Spanned = Expand(r#"Spanned(Result, "{}: {}", "label")"#);

	assert!(Spanned.contains(". map_err ("), "{Spanned}");

	assert!(
		Spanned.contains("format ! (\"{}: {}\" , \"label\" , Problem)"),

		"{Spanned}"
	);

	let Keyed = Expand("Keyed(Table)");

	assert!(Keyed.contains(". iter ()"), "{Keyed}");

	assert!(Keyed.contains(". collect ()"), "{Keyed}");

	let Identified = Expand("Identified(Value)");

	assert!(Identified.contains(". unwrap_or_default ()"), "{Identified}");

	assert!(Identified.contains(". into_iter ()"), "{Identified}");

	assert!(Identified.contains(". map (| Each | Each . ID)"), "{Identified}");

	assert!(Identified.contains(". collect ()"), "{Identified}");

	let Texted_List = Expand("Texted_List(Items)");

	assert!(Texted_List.contains(". iter ()"), "{Texted_List}");

	assert!(
		Texted_List.contains(". map (| Each | Each . to_string ())"),

		"{Texted_List}"
	);

	assert!(Texted_List.contains(". collect ()"), "{Texted_List}");

	let Keyed_List = Expand("Keyed_List(Items)");

	assert!(
		Keyed_List.contains(". map (| Each | Each . Key ())"),

		"{Keyed_List}"
	);
}

use crate::Test::Support::Expand::Fn as Expand;
