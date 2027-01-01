//! # Kernel::Lens: a typed getter/setter pair
//!
//! ## Contract
//!
//! - `Struct<Whole, Part>` pairs a getter (`fn(&Whole) -> Part`) and a setter
//!   (`fn(&mut Whole, Part)`); `New::Fn(<Get>, <Set>)` MUST keep both
//!   unchanged.
//! - `Get::Fn(<Whole>)` MUST read the part without mutating the whole.
//! - `Set::Fn(<Whole>, <Part>)` MUST write the part into the whole.
//! - `Modify::Fn(<Whole>, <Change>)` MUST set the part to
//!   `Change(Get(<Whole>))`.
//! - `Clone`/`Copy` MUST be cheap: the lens holds two function pointers only.
//!
//! ## Limits
//!
//! - No allocation, interior mutability, composition combinator or I/O.
//! - A lens owns no validation: callers keep any invariant check beside `Set`.
//! - No fallible getter; a missing part is modelled by `Option<Part>`.
//!
//! Schema index: this file holds `Lens::KernelLens` and declares its children.

pub mod Get;

pub mod ImplClone;

pub mod ImplCopy;

pub mod Modify;

pub mod New;

pub mod Set;

/// A typed getter/setter pair over a part of a whole.
pub struct KernelLens<Whole, Part> {

	Get: fn(&Whole) -> Part,

	Set: fn(&mut Whole, Part),
}
