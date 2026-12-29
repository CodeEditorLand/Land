//! # Hosted::Remap::Parallel: safe deterministic parallel remap mechanisms
//!
//! ## Contract
//!
//! - Native callers pass `Pool: Option<&rayon::ThreadPool>`; `Some(Pool)` runs
//!   the mechanism through `Hosted::Execution::Rayon::Install`, while `None`
//!   runs the sequential core.
//! - `Pool` is the existing `Option<&rayon::ThreadPool>` shape, not a new
//!   executor, pool builder or registry. `Hosted::Execution::Rayon` remains the
//!   only pool owner.
//! - On wasm the same entry points use the sequential core; no rayon symbol is
//!   referenced on wasm.
//! - Every mechanism returns the same output and the same deterministic error
//!   selection as its sequential path, independent of worker count.
//! - No unsafe code and no payload publication through an atomic: winner
//!   indices are published with `Relaxed` CAS only, then joined before gather.
//!
//! ## Limits
//!
//! - `FoldCanonical` parallelizes only `BalancedTree`; left folds remain
//!   sequential because their order is the contract.
//! - `GroupByKey::LastWinsSequential` is always sequential, even with a pool.
//! - No global pool is created or cached here.

#![forbid(unsafe_code)]

/// The existing pool option shape; wasm has no rayon pool.
#[cfg(not(target_family = "wasm"))]
pub type Pool<'a> = Option<&'a rayon::ThreadPool>;

/// The wasm fallback has no pool and always uses the sequential core.
#[cfg(target_family = "wasm")]
pub type Pool<'a> = Option<&'a ()>;

pub mod DenseKey;

pub mod ScatterDense;

pub mod ScatterSparse;

pub mod FoldGrouped;

pub mod FoldCanonical;

pub mod GroupByKey;

pub mod WidenNested;
