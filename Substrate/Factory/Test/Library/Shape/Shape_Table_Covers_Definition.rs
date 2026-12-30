//! # Factory::Test::Library::Shape::Shape_Table_Covers_Definition
//!
//! ## Contract
//!
//! - Every `shape <Name>(...)` declaration in `Source/Definition.rs` MUST
//!   appear exactly once in the compiled shared lexicon, and the compiled table
//!   MUST NOT carry a shape the authored definition does not declare.

#[test]
fn Fn() {

	let Source = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/Source/Definition.rs"
	))
	.expect("read Definition.rs");

	let Declared:Vec<String> = Source
		.lines()
		.filter_map(|Line| {
			let Rest = Line.trim().strip_prefix("shape ")?;

			let Name = Rest
				.split(|Ch:char| Ch == '(' || Ch == ' ' || Ch == '=')
				.next()?
				.trim();

			match Name.is_empty() {
				true => None,

				false => Some(Name.to_string()),
			}
		})
		.collect();

	let mut Unique = Declared.clone();

	Unique.sort();

	Unique.dedup();

	assert_eq!(
		Declared.len(),

		Unique.len(),

		"duplicate shape declaration in Definition.rs"
	);

	let Table = Factory::Global::Compile::Fn().expect("compile shared lexicon");

	let mut Compiled:Vec<String> =
		Table.Shape.iter().map(|Each| Each.Name.clone()).collect();

	Compiled.sort();

	assert_eq!(
		Compiled, Unique,

		"compiled shape table must equal the Definition.rs shape declarations"
	);

	assert!(
		Compiled.len() >= 50,

		"expected at least 50 declared shapes, compiled {}",

		Compiled.len()
	);
}
