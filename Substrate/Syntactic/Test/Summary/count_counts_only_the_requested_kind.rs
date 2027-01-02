//! # Syntactic::Test::Summary::count_counts_only_the_requested_kind: count counts only the requested kind

#[test]
fn Fn() {
	let One = Summary::Type::New::Fn(
		"TypeScript",
		vec![
			Summary::Item::New(String::from("class"), String::from("A")),
			Summary::Item::New(String::from("function"), String::from("f")),
			Summary::Item::New(String::from("class"), String::from("B")),
		],
		vec![],
		0,
	);

	assert_eq!(Summary::Type::Count::Fn(&One, "class"), 2);

	assert_eq!(Summary::Type::Count::Fn(&One, "function"), 1);

	assert_eq!(Summary::Type::Count::Fn(&One, "missing"), 0);
}

use Syntactic::Summary;
