//! # Kernel::Test::Lens::Modify_Reads_Then_Writes: modify
//!
//! ## Contract
//!
//! - `Modify(&mut <Whole>, <Fn>)` reads the part, applies `<Fn>` and writes
//!   the result back.

use crate::Support::Lens::{
	AgeLens::Fn as Age_Lens,
	Person::Struct as Person,
};

#[test]
fn Fn() {
	let mut Who = Person { Age:36, Name:String::from("Ada") };

	let Age = Age_Lens();

	Age.Modify(&mut Who, |Each| Each + 1);

	assert_eq!(Who.Age, 37);
}
