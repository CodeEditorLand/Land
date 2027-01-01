//! # Hosted::Execution::Topology: typed pool topology for runtimes, pools and lanes
//!
//! ## Contract
//!
//! - `Tokio` names a multi-thread runtime topology: `WorkerThreads`,
//!   `MaxBlockingThreads` and `ThreadName`.
//! - `Tokio::Resolve(WorkersEnv, MaxBlockingEnv, AvailableParallelism)` is the
//!   pure precedence and clamping rule: unset, empty or unparsable overrides
//!   fall back to defaults; numeric overrides clamp to `[1, 512]`; the worker
//!   default is `AvailableParallelism` clamped to `[1, 512]`; the blocking
//!   default is 64.
//! - `Tokio::Stock()` mirrors Tokio's stock multi-thread shape (machine worker
//!   count, 512 blocking cap) under the canonical thread name;
//!   `Tokio::Shared()` is the process-wide shared runtime shape (2 workers, 512
//!   blocking cap); `Tokio::Mountain()` reads the Mountain boot overrides
//!   through `Environment`.
//! - `Rayon` names a Rayon pool topology: `Workers` and `StackBytes`;
//!   `Rayon::Resolve(WorkersEnv, AvailableParallelism)` accepts a positive
//!   worker override and treats zero, invalid or unset as the machine count;
//!   the default stack is 64 MiB.
//! - `Topology` pairs the two and exposes `Stock`, `Shared`, `Mountain` and
//!   `Maintain`; `Clamped` keeps every count at least one.
//!
//! ## Limits
//!
//! - Pure value resolution; `Environment` performs the process reads and
//!   `Runtime`/`Rayon` build from the resolved values.
//! - Worker counts are bounded by `MAX_WORKER_THREADS` (512); there is no
//!   unbounded topology.

/// Upper bound for the Tokio worker-thread count.
pub const MAX_WORKER_THREADS: usize = 512;

/// Upper bound for the Tokio blocking-pool cap.
pub const MAX_BLOCKING_THREADS: usize = 512;

/// Blocking-pool cap when no override is set.
pub const DEFAULT_MAX_BLOCKING_THREADS: usize = 64;

/// Thread name for an owned Mountain boot runtime.
pub const THREAD_NAME: &str = "land-runtime";

/// Thread name for the process-wide shared execution runtime.
pub const SHARED_THREAD_NAME: &str = "land-execution";

/// Worker count of the process-wide shared execution runtime.
pub const SHARED_WORKERS: usize = 2;

/// Blocking-pool cap of the process-wide shared execution runtime.
pub const SHARED_MAX_BLOCKING_THREADS: usize = 512;

/// Stack size of every Rayon worker (virtual, committed lazily).
pub const RAYON_STACK_BYTES: usize = 64 * 1024 * 1024;

/// A multi-thread Tokio runtime topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tokio {
	/// Number of async worker threads.
	pub WorkerThreads: usize,

	/// Maximum number of blocking-pool threads.
	pub MaxBlockingThreads: usize,

	/// Name assigned to every worker and blocking-pool thread.
	pub ThreadName: &'static str,
}

impl Tokio {
	/// Tokio's stock multi-thread shape under the canonical thread name.
	pub fn Stock() -> Self {
		Self {
			WorkerThreads: super::Environment::Available_Parallelism(),

			MaxBlockingThreads: MAX_BLOCKING_THREADS,

			ThreadName: SHARED_THREAD_NAME,
		}
	}

	/// The process-wide shared runtime shape (2 workers, 512 blocking cap).
	pub const fn Shared() -> Self {
		Self {
			WorkerThreads: SHARED_WORKERS,

			MaxBlockingThreads: SHARED_MAX_BLOCKING_THREADS,

			ThreadName: SHARED_THREAD_NAME,
		}
	}

	/// Resolves the Mountain boot runtime tuning from raw override values.
	///
	/// `LAND_RUNTIME_WORKERS` overrides the worker count (default:
	/// `AvailableParallelism`, at least 1); `LAND_RUNTIME_MAX_BLOCKING`
	/// overrides the blocking-pool cap (default:
	/// `DEFAULT_MAX_BLOCKING_THREADS`). Both clamp to `[1, 512]`; an unset,
	/// empty or unparsable value falls back to the default.
	pub fn Resolve(
		WorkersEnv: Option<&str>,

		MaxBlockingEnv: Option<&str>,

		AvailableParallelism: usize,
	) -> Self {
		let WorkerDefault = AvailableParallelism.clamp(1, MAX_WORKER_THREADS);

		Self {
			WorkerThreads: Parse_Override(WorkersEnv, MAX_WORKER_THREADS)
				.unwrap_or(WorkerDefault),

			MaxBlockingThreads: Parse_Override(
				MaxBlockingEnv,
				MAX_BLOCKING_THREADS,
			)
			.unwrap_or(DEFAULT_MAX_BLOCKING_THREADS),

			ThreadName: THREAD_NAME,
		}
	}

	/// Reads the Mountain boot overrides through `Environment`.
	pub fn Mountain() -> Self { super::Environment::Runtime_Topology() }

	/// Keeps every count inside its valid range.
	pub const fn Clamped(self) -> Self {
		Self {
			WorkerThreads: clamp(self.WorkerThreads, 1, MAX_WORKER_THREADS),

			MaxBlockingThreads: clamp(
				self.MaxBlockingThreads,
				1,
				MAX_BLOCKING_THREADS,
			),

			ThreadName: self.ThreadName,
		}
	}
}

/// A Rayon pool topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rayon {
	/// Number of Rayon worker threads.
	pub Workers: usize,

	/// Stack size of every Rayon worker in bytes.
	pub StackBytes: usize,
}

impl Rayon {
	/// The default Rayon topology: machine worker count, 64 MiB stack.
	pub fn Default() -> Self {
		Self {
			Workers: super::Environment::Available_Parallelism(),

			StackBytes: RAYON_STACK_BYTES,
		}
	}

	/// Resolves the Rayon worker count from a raw override value.
	///
	/// A positive integer selects that count; zero, unset or unparsable input
	/// uses `AvailableParallelism`. The stack size is always
	/// `RAYON_STACK_BYTES`.
	pub fn Resolve(
		WorkersEnv: Option<&str>,

		AvailableParallelism: usize,
	) -> Self {
		let Machine = AvailableParallelism.max(1);

		let Workers = match WorkersEnv
			.map(str::trim)
			.and_then(|Raw| Raw.parse::<usize>().ok())
		{
			Some(0) | None => Machine,

			Some(Count) => Count,
		};

		Self { Workers: Workers.max(1), StackBytes: RAYON_STACK_BYTES }
	}

	/// Keeps every count at least one.
	pub const fn Clamped(self) -> Self {
		Self {
			Workers: if self.Workers < 1 { 1 } else { self.Workers },

			StackBytes: if self.StackBytes < 1 { 1 } else { self.StackBytes },
		}
	}
}

/// The paired Tokio and Rayon topology for one execution owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Topology {
	/// Tokio runtime shape.
	pub Tokio: Tokio,

	/// Rayon pool shape.
	pub Rayon: Rayon,
}

impl Topology {
	/// Stock Tokio shape plus the default Rayon shape.
	pub fn Stock() -> Self {
		Self { Tokio: Tokio::Stock(), Rayon: Rayon::Default() }
	}

	/// Shared runtime shape plus the default Rayon shape.
	pub fn Shared() -> Self {
		Self { Tokio: Tokio::Shared(), Rayon: Rayon::Default() }
	}

	/// Mountain boot tuning plus the default Rayon shape.
	pub fn Mountain() -> Self {
		Self { Tokio: Tokio::Mountain(), Rayon: Rayon::Default() }
	}

	/// Maintain sizing: memory-aware `Worker` resolution with the
	/// `MAINTAIN_WORKERS` explicit override for both pools, 64 MiB Rayon stack.
	pub fn Maintain() -> Self {
		let Workers = super::Environment::Maintain_Workers();

		Self {
			Tokio: Tokio {
				WorkerThreads: Workers,

				MaxBlockingThreads: Workers,

				ThreadName: THREAD_NAME,
			},

			Rayon: Rayon { Workers, StackBytes: RAYON_STACK_BYTES },
		}
	}
}

/// Parses one integer override and clamps it to `[1, Max]`.
fn Parse_Override(Raw: Option<&str>, Max: usize) -> Option<usize> {
	let Parsed = Raw?.trim().parse::<usize>().ok()?;

	Some(Parsed.clamp(1, Max))
}

/// Clamps `Value` into `[Min, Max]`.
const fn clamp(Value: usize, Min: usize, Max: usize) -> usize {
	if Value < Min {
		Min
	} else if Value > Max {
		Max
	} else {
		Value
	}
}

#[cfg(test)]
mod Test {
	use super::{
		DEFAULT_MAX_BLOCKING_THREADS,
		MAX_BLOCKING_THREADS,
		MAX_WORKER_THREADS,
		RAYON_STACK_BYTES,
		Rayon,
		SHARED_MAX_BLOCKING_THREADS,
		SHARED_WORKERS,
		THREAD_NAME,
		Tokio,
		Topology,
	};

	#[test]
	fn Resolve_Tokio_Defaults_From_Parallelism_And_Bounded_Blocking_Cap() {
		let Resolved = Tokio::Resolve(None, None, 8);

		assert_eq!(Resolved.WorkerThreads, 8);

		assert_eq!(Resolved.MaxBlockingThreads, DEFAULT_MAX_BLOCKING_THREADS);

		assert_eq!(Resolved.ThreadName, THREAD_NAME);

		assert!(Resolved.WorkerThreads >= 1);

		assert!(Resolved.MaxBlockingThreads >= 1);

		assert!(Resolved.MaxBlockingThreads <= MAX_BLOCKING_THREADS);

		assert!(DEFAULT_MAX_BLOCKING_THREADS <= MAX_BLOCKING_THREADS);
	}

	#[test]
	fn Clamp_Tokio_Overrides_And_Fall_Back_On_Invalid_Text() {
		assert_eq!(Tokio::Resolve(Some("6"), Some("12"), 8).WorkerThreads, 6);

		assert_eq!(
			Tokio::Resolve(Some("6"), Some("12"), 8).MaxBlockingThreads,
			12
		);

		assert_eq!(Tokio::Resolve(Some("0"), None, 8).WorkerThreads, 1);

		assert_eq!(
			Tokio::Resolve(Some("999999"), None, 8).WorkerThreads,
			MAX_WORKER_THREADS
		);

		assert_eq!(
			Tokio::Resolve(None, Some("999999"), 8).MaxBlockingThreads,
			MAX_BLOCKING_THREADS
		);

		for Raw in [None, Some(""), Some("   "), Some("abc"), Some("-4")] {
			let Resolved = Tokio::Resolve(Raw, Raw, 8);

			assert_eq!(Resolved.WorkerThreads, 8);

			assert_eq!(
				Resolved.MaxBlockingThreads,
				DEFAULT_MAX_BLOCKING_THREADS
			);
		}
	}

	#[test]
	fn Bound_Shared_And_Stock_Shapes() {
		let Shared = Tokio::Shared();

		assert_eq!(Shared.WorkerThreads, SHARED_WORKERS);

		assert_eq!(Shared.MaxBlockingThreads, SHARED_MAX_BLOCKING_THREADS);

		assert_eq!(Topology::Shared().Tokio, Shared);

		assert!(Topology::Stock().Tokio.WorkerThreads >= 1);
	}

	#[test]
	fn Resolve_Rayon_From_Machine_For_Zero_Invalid_Or_Unset() {
		assert_eq!(Rayon::Resolve(None, 8).Workers, 8);

		assert_eq!(Rayon::Resolve(Some("0"), 8).Workers, 8);

		assert_eq!(Rayon::Resolve(Some("abc"), 8).Workers, 8);

		assert_eq!(Rayon::Resolve(Some("4"), 8).Workers, 4);

		assert_eq!(Rayon::Resolve(Some("4"), 8).StackBytes, RAYON_STACK_BYTES);
	}

	#[test]
	fn Clamp_Counts_To_At_Least_One() {
		let Tokio = Tokio {
			WorkerThreads: 0,

			MaxBlockingThreads: 0,

			ThreadName: THREAD_NAME,
		}
		.Clamped();

		assert_eq!(Tokio.WorkerThreads, 1);

		assert_eq!(Tokio.MaxBlockingThreads, 1);

		let Rayon = Rayon { Workers: 0, StackBytes: 0 }.Clamped();

		assert_eq!(Rayon.Workers, 1);

		assert_eq!(Rayon.StackBytes, 1);
	}
}
