//! # Hosted::Execution::Environment: typed execution-tuning reads
//!
//! ## Contract
//!
//! - `Available_Parallelism()` returns the machine parallelism clamped to at
//!   least one.
//! - `Runtime_Topology()` reads `LAND_RUNTIME_WORKERS` and
//!   `LAND_RUNTIME_MAX_BLOCKING` through `Hosted::Environment::Read::String`
//!   and resolves them with `Topology::Tokio::Resolve`.
//! - `Maintain_Workers()` reads `MAINTAIN_WORKERS` through
//!   `Hosted::Environment::Typed::ReadMaintainWorkers` and resolves it with
//!   `Worker::Resolve_Environment(Workload::Maintain, ..)`: the override is
//!   clamped to CPU parallelism and an unset/zero/invalid value uses the
//!   memory-aware adaptive default.
//! - `Lane_Capacity(Lane)` reads the lane's `LAND_REACTOR_LANES_*_CAPACITY`
//!   override through `Hosted::Environment::Read::String`; unset, zero or
//!   unparsable values fall back to the compiled lane default.
//!
//! ## Limits
//!
//! - No raw `std::env` access here; `Hosted::Environment::Read` is the only raw
//!   environment owner and `Hosted::Environment::Registry` owns the rows.
//! - Values are read on call, not cached.

/// Machine parallelism, clamped to at least one.
pub fn Available_Parallelism() -> usize {
	std::thread::available_parallelism()
		.map(|Count| Count.get())
		.unwrap_or(1)
		.max(1)
}

/// Resolves the Mountain boot runtime topology from the process environment.
pub fn Runtime_Topology() -> super::Topology::Tokio {
	let Workers = Read::String("LAND_RUNTIME_WORKERS");

	let MaxBlocking = Read::String("LAND_RUNTIME_MAX_BLOCKING");

	super::Topology::Tokio::Resolve(
		Workers.as_deref(),
		MaxBlocking.as_deref(),
		Available_Parallelism(),
	)
}

/// Resolves the Maintain worker limit from `MAINTAIN_WORKERS`.
pub fn Maintain_Workers() -> usize {
	super::Worker::Resolve_Environment(
		super::Worker::Workload::Maintain,
		crate::Environment::Typed::ReadMaintainWorkers(),
	)
}

/// Resolves the configured capacity for `Lane`.
pub fn Lane_Capacity(Lane: Lane::ExecutionLane) -> usize {
	let Name = match Lane {
		Lane::ExecutionLane::Interactive => {
			"LAND_REACTOR_LANES_INTERACTIVE_CAPACITY"
		},

		Lane::ExecutionLane::Normal => "LAND_REACTOR_LANES_NORMAL_CAPACITY",

		Lane::ExecutionLane::Background => {
			"LAND_REACTOR_LANES_BACKGROUND_CAPACITY"
		},
	};

	Read::String(Name)
		.and_then(|Raw| Raw.trim().parse::<usize>().ok())
		.filter(|Parsed| *Parsed > 0)
		.unwrap_or(Capacity::Base(Lane))
}

use crate::Environment::Read;
use super::{Capacity, Lane};
