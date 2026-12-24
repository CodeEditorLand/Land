//! # Kernel::Test::Support: shared test fixtures
//!
//! ## Contract
//!
//! - Declares the shared fixture leaves used by the Kernel test targets: the
//!   algebra and coalgebra implementations, the lens person and field lenses,
//!   and the `Double`/`Refuse` recursors.
//!
//! ## Limits
//!
//! - Tests only; no production code.
//!
//! Schema index: `Support` declares its child modules; each leaf owns one
//! fixture.

pub mod Algebra;

pub mod Lens;

pub mod Recursor;
