//! # Kernel::Lens::ImplClone: cheap Clone for a lens
//!
//! ## Contract
//!
//! - `impl Clone for Struct`: clones by copying the two function pointers.
//!
//! ## Limits
//!
//! - Does not require `Whole: Clone` or `Part: Clone`.

// `Copy`/`Clone` by hand: the derived impls would demand `Whole: Copy` and
// `Part: Copy`, but a lens is just two function pointers whatever it reads.
impl<Whole, Part> Clone for super::KernelLens<Whole, Part> {

	fn clone(&self) -> Self { *self }
}
