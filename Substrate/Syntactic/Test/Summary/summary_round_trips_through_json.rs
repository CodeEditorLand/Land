//! # Syntactic::Test::Summary::summary_round_trips_through_json

#[test]
fn Fn() {

	let One = Summary::Type::Struct::New(
		"Rust",

		vec![Summary::Item::Struct {
			Kind:String::from("mod"),
			Name:String::from("Alpha"),
		}],

		vec![String::from("std::fmt")],

		17,
	);

	let Text = serde_json::to_string(&One).expect("serializes");

	let Back:Summary::Type::Struct =
		serde_json::from_str(&Text).expect("deserializes");

	assert_eq!(Back, One);
}

use Syntactic::Summary;
