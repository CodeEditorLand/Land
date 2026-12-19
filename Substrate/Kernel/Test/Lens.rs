#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Kernel::Lens::Lens;

struct Person {
	Name:String,

	Age:u8,
}

fn Name_Lens() -> Lens<Person, String> {
	Lens::New(|Each| Each.Name.clone(), |Each, Value| Each.Name = Value)
}

fn Age_Lens() -> Lens<Person, u8> {
	Lens::New(|Each| Each.Age, |Each, Value| Each.Age = Value)
}

#[test]
fn get_reads_the_part_without_mutating() {
	let Who = Person { Name:String::from("Ada"), Age:36 };

	let Name = Name_Lens();

	assert_eq!(Name.Get(&Who), "Ada");

	assert_eq!(Who.Name, "Ada");
}

#[test]
fn set_writes_the_part() {
	let mut Who = Person { Name:String::from("Ada"), Age:36 };

	let Name = Name_Lens();

	Name.Set(&mut Who, String::from("Grace"));

	assert_eq!(Who.Name, "Grace");

	assert_eq!(Who.Age, 36);
}

#[test]
fn modify_reads_then_writes() {
	let mut Who = Person { Name:String::from("Ada"), Age:36 };

	let Age = Age_Lens();

	Age.Modify(&mut Who, |Each| Each + 1);

	assert_eq!(Who.Age, 37);
}

#[test]
fn lens_is_copy_and_keeps_its_pair() {
	let mut Who = Person { Name:String::from("Ada"), Age:36 };

	let Age = Age_Lens();

	let Copy = Age;

	Copy.Set(&mut Who, 40);

	assert_eq!(Age.Get(&Who), 40);
}
