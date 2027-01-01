//! # Hosted::Execution::Rayon: the one Rayon pool builder
//!
//! ## Contract
//!
//! - `Build(Workers, StackBytes)` is the only first-party Rayon pool
//!   constructor: it clamps both counts to at least one, sizes the pool from
//!   `Workers` and gives every worker a `StackBytes` stack.
//! - `Build_With(Topology)` builds from a resolved `Topology::Rayon`.
//! - `Build_Named(Workers, StackBytes, ThreadName)` builds the same pool with
//!   worker threads named `{ThreadName}-{Index}` for diagnostics.
//! - `Install(Pool, Work)` runs `Work` inside `Pool` when a pool exists and
//!   sequentially in the caller otherwise, preserving the fallback contract of
//!   owners whose pool could not be built.
//! - `Ensure_Global(Shape) -> bool` initializes the process-wide Rayon pool
//!   once from a resolved `Topology::Rayon` so every direct `par_iter` caller
//!   shares the same memory-aware worker count and stack size; later calls and
//!   an already-initialized global pool return `false` without changing
//!   anything.
//! - `MUST` return the builder's error unchanged so callers keep their
//!   sequential fallback when a pool cannot be built.
//!
//! ## Limits
//!
//! - Each caller caches its own `OnceLock`/local pool; this owner builds pools
//!   and keeps only the one process-wide Rayon initialization latch beside them
//!   (Rayon itself owns the global pool).
//! - `Install` requires `Work: Send` and `R: Send` because
//!   `ThreadPool::install` does; the sequential fallback runs in the caller's
//!   thread.
//! - The 64 MiB stack is virtual and committed lazily; it exists so deeply
//!   nested source parsing does not overflow a 2 MiB default stack.

/// Builds one Rayon pool with the clamped worker count and stack size.
pub fn Build(
	Workers: usize,

	StackBytes: usize,
) -> Result<rayon::ThreadPool, rayon::ThreadPoolBuildError> {
	rayon::ThreadPoolBuilder::new()
		.num_threads(Workers.max(1))
		.stack_size(StackBytes.max(1))
		.build()
}

/// Builds one Rayon pool from a resolved `Topology::Rayon`.
pub fn Build_With(
	Shape: super::Topology::Rayon,
) -> Result<rayon::ThreadPool, rayon::ThreadPoolBuildError> {
	let Shape = Shape.Clamped();

	Build(Shape.Workers, Shape.StackBytes)
}

/// Builds one Rayon pool with worker threads named `{ThreadName}-{Index}`.
pub fn Build_Named(
	Workers: usize,

	StackBytes: usize,

	ThreadName: &'static str,
) -> Result<rayon::ThreadPool, rayon::ThreadPoolBuildError> {
	rayon::ThreadPoolBuilder::new()
		.num_threads(Workers.max(1))
		.stack_size(StackBytes.max(1))
		.thread_name(move |Index| format!("{ThreadName}-{Index}"))
		.build()
}

/// Runs `Work` inside `Pool`, or sequentially when no pool exists.
pub fn Install<F, R>(Pool: Option<&rayon::ThreadPool>, Work: F) -> R
where
	F: FnOnce() -> R + Send,
	R: Send, {
	match Pool {
		Some(Pool) => Pool.install(Work),

		None => Work(),
	}
}

/// Map `Work` over `Items` on the current Rayon pool, preserving input order.
///
/// This is the one ordered parallel-map seam for Hosted verification loops:
/// callers inside an installed Maintain/Codegen pool share that pool, and
/// callers outside it share the process-wide Rayon pool; wasm callers keep
/// their sequential loop instead of calling this native-only module.
pub fn Map<Item, Out>(
	Items: &[Item],

	Work: impl Fn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Items.par_iter().map(|Each| Work(Each)).collect()
}

/// Initializes the process-wide Rayon pool once from `Shape`.
pub fn Ensure_Global(Shape: super::Topology::Rayon) -> bool {
	static INITIALIZED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

	*INITIALIZED.get_or_init(|| {
		let Shape = Shape.Clamped();

		rayon::ThreadPoolBuilder::new()
			.num_threads(Shape.Workers.max(1))
			.stack_size(Shape.StackBytes.max(1))
			.thread_name(|Index| format!("land-global-{Index}"))
			.build_global()
			.is_ok()
	})
}

use rayon::prelude::*;
