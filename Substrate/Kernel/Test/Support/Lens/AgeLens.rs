//! # Kernel::Test::Support::Lens::AgeLens: the age field lens
//!
//! ## Contract
//!
//! - `Fn() -> Lens<Person, u8>`: get and set `Person.Age`.

use Kernel::Lens::Struct as Lens;

use super::Person::Struct as Person;

/// The lens over `Person.Age`.
pub fn Fn() -> Lens<Person, u8> {
	Lens::New(|Each| Each.Age, |Each, Value| Each.Age = Value)
}
