//! # Hosted::Execution::Worker: memory-aware adaptive worker budget
//!
//! ## Contract
//!
//! - `Workload`: closed set of bounded build/compile fan-out classes (`Cargo`,
//!   `Compiler`, `Maintain`, `Derivation`, `Asset`).
//!   `Workload::Per_Worker_Bytes` is the declared portable working-set estimate
//!   for one concurrent worker of that class; the deferred verification phase
//!   recalibrates it from `Hosted::Stage` peak-memory measurements.
//! - `Resources { Parallelism, Available_Memory_Bytes }` is the host resource
//!   snapshot a pool may draw on. `Resources::Read()` reads available
//!   parallelism through `Execution::Environment::Available_Parallelism` and
//!   available physical memory through `Platform::Memory::Available_Bytes`.
//! - `Resolve_Measured(Per_Worker_Bytes, Resources, Override) -> usize`: the
//!   one sizing rule. The adaptive default is `min(Parallelism,
//!   floor(Usable_Memory / Per_Worker_Bytes))`, where `Usable_Memory =
//!   Available_Memory_Bytes * 3 / 4` leaves one quarter of the snapshot as
//!   headroom; when memory is unknown the default is `Parallelism`. The result
//!   is always at least one and never exceeds `Parallelism` clamped to
//!   `1..=MAX_WORKER_THREADS`: an adaptive pool never oversubscribes CPU or
//!   memory.
//! - `Resolve(Workload, Resources, Override)` applies `Resolve_Measured` with
//!   the workload's declared per-worker estimate.
//! - `Resolve_Raw` and `Resolve_Environment` parse raw override text or take a
//!   parsed override and read `Resources::Read()`.
//! - Explicit override: a positive value is clamped to `1..=Parallelism`; it
//!   may exceed the memory-derived default because it is the operator's
//!   explicit choice, but it never exceeds CPU parallelism. Unset, blank, zero,
//!   negative or unparsable text falls back to the adaptive default.
//! - `Cargo_Jobs()` / `Cargo_Jobs_From(Override)` resolve the Cargo workload
//!   with the external `CARGO_BUILD_JOBS` override (or a caller's resolved
//!   profile value) so build owners pass one bounded job count to their single
//!   Cargo child.
//! - Stage telemetry feeding calibration: `Maintain.Cargo` and `Rest.Cargo`
//!   (bounded Cargo children), `Rest.Compiler`, `Rest.Test.Compile` and
//!   `Rest.Test.Extension` (compiler worker batches), and `Rest.Asset.Carry`,
//!   `Rest.Asset.Harness`, `Rest.Asset.Runtime`, `Rest.Asset.Bundle`,
//!   `Maintain.Asset` and `Maintain.Asset.Proactor` (asset staging/copy
//!   batches) are emitted through `Hosted::Stage` with wall, CPU and peak
//!   working set for each workload class.
//!
//! ## Limits
//!
//! - The memory snapshot is host-wide and advisory; it is not a reservation and
//!   does not see other concurrent processes beyond the headroom quarter.
//! - Per-worker estimates are portable policy constants, not live measurements;
//!   calibration belongs to the deferred verification phase.
//! - No caching: each call reads the current resources and override.

/// Numerator of the usable-memory fraction.
pub const HEADROOM_NUMERATOR: u64 = 3;

/// Denominator of the usable-memory fraction.
pub const HEADROOM_DENOMINATOR: u64 = 4;

/// One bounded build/compile fan-out class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Workload {
	/// One Cargo, rustc or linker build job.
	Cargo,

	/// One TypeScript/OXC compile worker.
	Compiler,

	/// One Maintain rayon or tokio worker (codegen, validation, formatting).
	Maintain,

	/// One incremental fingerprint or digest scoped worker.
	Derivation,

	/// One asset copy worker.
	Asset,
}

impl Workload {
	/// Canonical lowercase spelling used in diagnostics.
	pub fn As_Str(self) -> &'static str {
		match self {
			Workload::Cargo => "cargo",

			Workload::Compiler => "compiler",

			Workload::Maintain => "maintain",

			Workload::Derivation => "derivation",

			Workload::Asset => "asset",
		}
	}

	/// Declared portable per-worker working-set estimate in bytes.
	///
	/// These are the measurement-model inputs for adaptive sizing. The
	/// deferred verification phase measures each stage's peak working set
	/// through `Hosted::Stage` and recalibrates these portable bounds; they
	/// are not machine-specific values.
	pub const fn Per_Worker_Bytes(self) -> u64 {
		const MIB: u64 = 1024 * 1024;

		match self {
			Workload::Cargo => 1536 * MIB,

			Workload::Compiler => 256 * MIB,

			Workload::Maintain => 512 * MIB,

			Workload::Derivation => 128 * MIB,

			Workload::Asset => 64 * MIB,
		}
	}
}

/// Host resources available to one bounded pool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Resources {
	/// Process-visible CPU parallelism (logical processors), at least one.
	pub Parallelism: usize,

	/// Available physical memory in bytes, when the platform exposes it.
	pub Available_Memory_Bytes: Option<u64>,
}

impl Resources {
	/// Read the current host resources.
	pub fn Read() -> Self {
		Resources {
			Parallelism: super::Environment::Available_Parallelism(),

			Available_Memory_Bytes: crate::Platform::Memory::Available_Bytes(),
		}
	}
}

/// Resolve a worker count from measured per-worker memory, resources and an
/// explicit override.
pub fn Resolve_Measured(
	Per_Worker_Bytes: u64,

	Resources: Resources,

	Override: Option<u64>,
) -> usize {
	let Parallelism =
		Resources.Parallelism.clamp(1, super::Topology::MAX_WORKER_THREADS);

	let Per_Worker = Per_Worker_Bytes.max(1);

	let Adaptive = match Resources.Available_Memory_Bytes {
		Some(Available) => {
			let Usable = Available.saturating_mul(HEADROOM_NUMERATOR)
				/ HEADROOM_DENOMINATOR;

			let Memory_Bound = (Usable / Per_Worker).max(1);

			let Memory_Bound =
				usize::try_from(Memory_Bound).unwrap_or(usize::MAX);

			Parallelism.min(Memory_Bound).max(1)
		},

		None => Parallelism,
	};

	match Override {
		Some(Value) if Value > 0 => {
			let Value = usize::try_from(Value).unwrap_or(usize::MAX);

			Value.clamp(1, Parallelism)
		},

		_ => Adaptive,
	}
}

/// Resolve a worker count for `Workload` from its declared per-worker estimate.
pub fn Resolve(
	Workload: Workload,

	Resources: Resources,

	Override: Option<u64>,
) -> usize {
	Resolve_Measured(Workload.Per_Worker_Bytes(), Resources, Override)
}

/// Resolve a worker count from raw override text and host resources.
pub fn Resolve_Raw(
	Workload: Workload,

	Resources: Resources,

	Raw: Option<&str>,
) -> usize {
	let Override = Raw
		.map(str::trim)
		.and_then(|Each| Each.parse::<u64>().ok())
		.filter(|Each| *Each > 0);

	Resolve(Workload, Resources, Override)
}

/// Resolve a worker count from a parsed override and live host resources.
pub fn Resolve_Environment(Workload: Workload, Override: Option<u64>) -> usize {
	Resolve(Workload, Resources::Read(), Override)
}

/// Bounded worker count for incremental derivation fingerprint and digest work:
/// the `Derivation` workload at its declared per-worker working set with the
/// `LAND_DERIVER_WORKERS` explicit override.
pub fn Derivation_Workers() -> usize {
	Resolve_Environment(
		Workload::Derivation,
		crate::Environment::Typed::ReadLandDeriverWorkers(),
	)
}

/// Resolve the bounded Cargo job count from an explicit profile value or
/// `CARGO_BUILD_JOBS`.
///
/// `Override` is the caller's resolved profile environment value when it has
/// one; otherwise `CARGO_BUILD_JOBS` is the explicit override. Unset, zero or
/// invalid uses the memory-aware Cargo workload default. Build owners pass
/// the result to their single Cargo child so the build lease remains
/// single-builder.
pub fn Cargo_Jobs_From(Override: Option<&str>) -> usize {
	let Raw = match Override {
		Some(Value) => Some(Value.to_string()),

		None => {
			crate::Environment::Typed::ReadCargoBuildJobs()
				.map(|Each| Each.to_string())
		},
	};

	Resolve_Raw(Workload::Cargo, Resources::Read(), Raw.as_deref())
}

/// Resolve the bounded Cargo job count for one build child.
///
/// `CARGO_BUILD_JOBS` is the explicit override; unset, zero or invalid uses the
/// memory-aware Cargo workload default. Build owners pass the result to their
/// single Cargo child so the build lease remains single-builder.
pub fn Cargo_Jobs() -> usize { Cargo_Jobs_From(None) }

#[cfg(test)]
mod Test {
	use super::{Resolve, Resolve_Measured, Resolve_Raw, Resources, Workload};

	#[test]
	fn Use_CPU_Parallelism_When_Memory_Is_Unknown() {
		let Resources =
			Resources { Parallelism: 8, Available_Memory_Bytes: None };

		assert_eq!(Resolve(Workload::Compiler, Resources, None), 8);
	}

	#[test]
	fn Bound_Adaptive_Default_By_Available_Memory_Headroom() {
		// 2 GiB available -> 1.5 GiB usable; Compiler is 256 MiB per worker.
		let Resources = Resources {
			Parallelism: 16,

			Available_Memory_Bytes: Some(2 * 1024 * 1024 * 1024),
		};

		assert_eq!(Resolve(Workload::Compiler, Resources, None), 6);
	}

	#[test]
	fn Keep_Adaptive_Default_At_Least_One_Worker() {
		let Resources =
			Resources { Parallelism: 16, Available_Memory_Bytes: Some(1024) };

		assert_eq!(Resolve(Workload::Cargo, Resources, None), 1);

		assert_eq!(Resolve_Measured(usize::MAX as u64, Resources, None), 1);
	}

	#[test]
	fn Clamp_Explicit_Override_To_Parallelism_Above_Memory_Default() {
		let Resources = Resources {
			Parallelism: 8,

			Available_Memory_Bytes: Some(512 * 1024 * 1024),
		};

		assert_eq!(Resolve(Workload::Cargo, Resources, None), 1);

		assert_eq!(Resolve(Workload::Cargo, Resources, Some(4)), 4);

		assert_eq!(Resolve(Workload::Cargo, Resources, Some(999_999)), 8);

		assert_eq!(Resolve(Workload::Cargo, Resources, Some(0)), 1);
	}

	#[test]
	fn Parse_Raw_Override_And_Ignore_Invalid_Text() {
		let Resources =
			Resources { Parallelism: 6, Available_Memory_Bytes: None };

		assert_eq!(Resolve_Raw(Workload::Compiler, Resources, Some(" 4 ")), 4);

		assert_eq!(
			Resolve_Raw(Workload::Compiler, Resources, Some("999999")),
			6
		);

		for Raw in
			[None, Some(""), Some("   "), Some("0"), Some("-3"), Some("x")]
		{
			assert_eq!(Resolve_Raw(Workload::Compiler, Resources, Raw), 6);
		}
	}

	#[test]
	fn Clamp_Zero_And_Huge_Parallelism_To_Shared_Ceiling() {
		let None_Memory =
			Resources { Parallelism: 0, Available_Memory_Bytes: None };

		assert_eq!(Resolve(Workload::Compiler, None_Memory, None), 1);

		let Huge =
			Resources { Parallelism: usize::MAX, Available_Memory_Bytes: None };

		assert_eq!(
			Resolve(Workload::Compiler, Huge, None),
			super::super::Topology::MAX_WORKER_THREADS
		);
	}
}
