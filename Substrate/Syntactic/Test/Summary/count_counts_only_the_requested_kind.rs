//! # Syntactic::Test::Summary::count_counts_only_the_requested_kind

#[test]
fn Fn() {

	let One = Summary::Type::Struct::New(
		"TypeScript",

		vec![
			Summary::Item::Struct {
				Kind:String::from("class"),
				Name:String::from("A"),
			},

			Summary::Item::Struct {
				Kind:String::from("function"),
				Name:String::from("f"),
			},

			Summary::Item::Struct {
				Kind:String::from("class"),
				Name:String::from("B"),
			},
		],

		vec![],

		0,
	);

	assert_eq!(One.Count("class"), 2);

	assert_eq!(One.Count("function"), 1);

	assert_eq!(One.Count("missing"), 0);
}

use Syntactic::Summary;
