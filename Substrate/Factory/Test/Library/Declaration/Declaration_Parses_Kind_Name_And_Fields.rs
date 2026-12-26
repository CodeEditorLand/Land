//! # Factory::Test::Library::Declaration::Declaration_Parses_Kind_Name_And_Fields: declaration parse
//!
//! ## Contract
//!
//! - `Declaration::All::Fn` parses a `Declare!` block into kind, name and
//!   binding fields.

#[test]
fn Fn() {

	let Rows = Declaration::All::Fn(
		r#"
Declare! {
	Flag Alpha {
		Enabled: "yes",
		Count: 3,
	}
}
"#,
	)
	.expect("declarations");

	assert_eq!(Rows.len(), 1, "{Rows:?}");

	let One = &Rows[0];

	assert_eq!(One.Kind, "Flag");

	assert_eq!(One.Name, "Alpha");

	assert_eq!(
		One.Field,

		vec![
			Declaration::Binding::Struct {
				Name:String::from("Enabled"),
				Value:String::from("\"yes\""),
			},

			Declaration::Binding::Struct {
				Name:String::from("Count"),
				Value:String::from("3"),
			},
		]
	);
}

use Factory::Declaration;
