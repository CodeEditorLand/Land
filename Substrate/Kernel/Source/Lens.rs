//! # Kernel::Lens: a typed getter/setter pair
//!
//! ## Contract
//!
//! - `Lens<Whole, Part>` pairs a getter (`fn(&Whole) -> Part`) and a setter
//!   (`fn(&mut Whole, Part)`); `New(<Get>, <Set>)` MUST keep both unchanged.
//! - `Get(<Whole>)` MUST read the part without mutating the whole.
//! - `Set(<Whole>, <Part>)` MUST write the part into the whole.
//! - `Modify(<Whole>, <Change>)` MUST set the part to `Change(Get(<Whole>))`.
//! - `Clone`/`Copy` MUST be cheap: the lens holds two function pointers only.
//!
//! ## Limits
//!
//! - No allocation, interior mutability, composition combinator or I/O.
//! - A lens owns no validation: callers keep any invariant check beside `Set`.
//! - No fallible getter; a missing part is modelled by `Option<Part>`.

/// A typed getter/setter pair over a part of a whole.
pub struct Lens<Whole, Part> {

	Get:fn(&Whole) -> Part,

	Set:fn(&mut Whole, Part),
}

// `Copy`/`Clone` by hand: the derived impls would demand `Whole: Copy` and
// `Part: Copy`, but a lens is just two function pointers whatever it reads.
impl<Whole, Part> Clone for Lens<Whole, Part> {

	fn clone(&self) -> Self { *self }
}

impl<Whole, Part> Copy for Lens<Whole, Part> {}

impl<Whole, Part> Lens<Whole, Part> {

	/// Build a lens from its getter and setter.
	pub fn New(Get:fn(&Whole) -> Part, Set:fn(&mut Whole, Part)) -> Self {
		Self { Get, Set }
	}

	/// Read the part without mutating the whole.
	pub fn Get(&self, Whole:&Whole) -> Part { (self.Get)(Whole) }

	/// Write the part into the whole.
	pub fn Set(&self, Whole:&mut Whole, Part:Part) { (self.Set)(Whole, Part) }

	/// Replace the part with the result of `Change` applied to its current
	/// value.
	pub fn Modify(&self, Whole:&mut Whole, Change:impl FnOnce(Part) -> Part) {
		let Next = Change((self.Get)(Whole));

		(self.Set)(Whole, Next);
	}
}
