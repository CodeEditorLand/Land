//! # Kernel::Test::Lens::Get_Reads_The_Part_Without_Mutating: get
//!
//! ## Contract
//!
//! - `Get(&<Whole>)` reads the part without mutating the whole.

#[test]
fn Fn() {
	let Who = Person { Age: 36, Name: String::from("Ada") };

	let Name = Name_Lens();

	assert_eq!(Name.Get(&Who), "Ada");

	assert_eq!(Who.Name, "Ada");
}

use crate::Support::Lens::{
	NameLens::Fn as Name_Lens,
	Person::Struct as Person,
};
