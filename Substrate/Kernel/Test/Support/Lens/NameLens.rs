//! # Kernel::Test::Support::Lens::NameLens: the name field lens
//!
//! ## Contract
//!
//! - `Fn() -> Lens<Person, String>`: get and set `Person.Name`.

/// The lens over `Person.Name`.
pub fn Fn() -> Lens<Person, String> {

	Lens::New(|Each| Each.Name.clone(), |Each, Value| Each.Name = Value)
}

use Kernel::Lens::KernelLens as Lens;

use super::Person::LensPerson as Person;
