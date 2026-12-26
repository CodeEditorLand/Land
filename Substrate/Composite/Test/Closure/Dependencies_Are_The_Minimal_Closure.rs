//! # Composite::Test::Closure::Dependencies_Are_The_Minimal_Closure

#[test]
fn Dependencies_Are_The_Minimal_Closure() {

	let Text = Manifest();

	let Deps =
		Text.split("[dependencies]").nth(1).expect("dependencies section");

	let Deps = Deps.split("\n[").next().unwrap_or(Deps);

	let mut Found = Vec::new();

	for Line in Deps.lines() {
		let Line = Line.trim();

		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let Name = Line.split(['=', ' ']).next().unwrap_or("").trim();

		if !Name.is_empty() {
			Found.push(Name.to_string());
		}
	}

	Found.sort();

	let mut Allowed:Vec<String> = {
		let Eliminated:&[&str] = &["Evidential", "Kernel", "bbtree"];

		Eliminated
	}
	.iter()
	.map(|Each| Each.to_string())
	.collect();

	Allowed.sort();

	assert_eq!(
		Found, Allowed,

		"Composite dependency closure must stay {{Evidential, Kernel, bbtree}}"
	);
}

use Composite::Vocabulary::Catalogue;

use crate::Support::Manifest::Fn as Manifest;
