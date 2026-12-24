//! # Kernel::Test::Lens::Lens_Is_Copy_And_Keeps_Its_Pair: copy
//!
//! ## Contract
//!
//! - A lens is `Copy`: setting through the copy is visible through the
//!   original lens.

#[test]
fn Fn() {
	let mut Who = Person { Age:36, Name:String::from("Ada") };

	let Age = Age_Lens();

	Age.Set(&mut Who, 40);

	assert_eq!(Age.Get(&Who), 40);
}

use crate::Support::Lens::{
	AgeLens::Fn as Age_Lens,
	Person::Struct as Person,
};
