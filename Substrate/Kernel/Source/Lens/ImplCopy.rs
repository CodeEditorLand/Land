//! # Kernel::Lens::ImplCopy: cheap Copy for a lens
//!
//! ## Contract
//!
//! - `impl Copy for Struct`: the lens holds two function pointers only.
//!
//! ## Limits
//!
//! - Does not require `Whole: Copy` or `Part: Copy`.

impl<Whole, Part> Copy for super::KernelLens<Whole, Part> {}
