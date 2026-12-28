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
//!   `Hosted::Environment::Read::String` and resolves it with
//!   `Topology::Rayon::Resolve`.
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

	let Raw = Read::String("MAINTAIN_WORKERS");

	super::Topology::Rayon::Resolve(Raw.as_deref(), Available_Parallelism())
		.Workers
}

/// Resolves the configured capacity for `Lane`.
pub fn Lane_Capacity(Lane:Lane::Enum) -> usize {

	let Name = match Lane {
		Lane::Enum::Interactive => "LAND_REACTOR_LANES_INTERACTIVE_CAPACITY",

		Lane::Enum::Normal => "LAND_REACTOR_LANES_NORMAL_CAPACITY",

		Lane::Enum::Background => "LAND_REACTOR_LANES_BACKGROUND_CAPACITY",
	};

	Read::String(Name)
		.and_then(|Raw| Raw.trim().parse::<usize>().ok())
		.filter(|Parsed| *Parsed > 0)
		.unwrap_or(Capacity::Base(Lane))
}

use crate::Environment::Read;

use super::{Capacity, Lane};
