//! # Kernel::Test::Support::Lens::AgeLens: the age field lens
//!
//! ## Contract
//!
//! - `Fn() -> Lens<Person, u8>`: get and set `Person.Age`.

/// The lens over `Person.Age`.
pub fn Fn() -> Lens<Person, u8> {

	Lens::New(|Each| Each.Age, |Each, Value| Each.Age = Value)
}

use Kernel::Lens::KernelLens as Lens;

use super::Person::LensPerson as Person;
