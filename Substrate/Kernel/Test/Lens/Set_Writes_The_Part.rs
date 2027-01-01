//! # Kernel::Test::Lens::Set_Writes_The_Part: set
//!
//! ## Contract
//!
//! - `Set(&mut <Whole>, <Value>)` writes the part and leaves sibling fields
//!   unchanged.

#[test]
fn Fn() {
	let mut Who = Person { Age: 36, Name: String::from("Ada") };

	let Name = Name_Lens();

	Name.Set(&mut Who, String::from("Grace"));

	assert_eq!(Who.Name, "Grace");

	assert_eq!(Who.Age, 36);
}

use crate::Support::Lens::{
	NameLens::Fn as Name_Lens,
	Person::Struct as Person,
};
