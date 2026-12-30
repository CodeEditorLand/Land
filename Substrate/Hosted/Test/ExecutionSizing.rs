//! # ExecutionSizing: memory-aware worker budget and its environment rows

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Hosted::Execution::Worker::{
	Resolve,
	Resolve_Measured,
	Resources,
	Workload,
};

const MIB:u64 = 1024 * 1024;

#[test]
fn Adaptive_Default_Respects_Parallelism_And_Memory_Headroom() {
	let Resources = Resources {
		Parallelism:16,

		Available_Memory_Bytes:Some(2 * 1024 * MIB),
	};

	// 2 GiB * 3/4 = 1.5 GiB usable; Compiler costs 256 MiB per worker.
	assert_eq!(Resolve(Workload::Compiler, Resources, None), 6);

	// Cargo costs 1536 MiB per worker: 1.5 GiB fits one worker.
	assert_eq!(Resolve(Workload::Cargo, Resources, None), 1);

	// Unknown memory falls back to the CPU bound only.
	let Unknown = Resources { Parallelism:12, Available_Memory_Bytes:None };

	assert_eq!(Resolve(Workload::Maintain, Unknown, None), 12);
}

#[test]
fn Explicit_Override_Never_Exceeds_Parallelism() {
	let Resources = Resources {
		Parallelism:4,

		Available_Memory_Bytes:Some(8 * 1024 * MIB),
	};

	assert_eq!(Resolve(Workload::Asset, Resources, Some(2)), 2);

	assert_eq!(Resolve(Workload::Asset, Resources, Some(999_999)), 4);

	assert_eq!(Resolve(Workload::Asset, Resources, Some(0)), 4);
}

#[test]
fn Measured_Bytes_Override_The_Declared_Workload_Estimate() {
	let Resources =
		Resources { Parallelism:8, Available_Memory_Bytes:Some(1024 * MIB) };

	// 768 MiB usable; a 128 MiB measured working set allows six workers.
	assert_eq!(Resolve_Measured(128 * MIB, Resources, None), 6);

	// A 512 MiB measured working set allows one worker.
	assert_eq!(Resolve_Measured(512 * MIB, Resources, None), 1);
}

#[test]
fn Worker_Override_Rows_Are_Registered_And_Memory_Probe_Answers() {
	for Name in [
		"MAINTAIN_WORKERS",
		"CARGO_BUILD_JOBS",
		"REST_WORKERS",
		"LandTestJobs",
		"LAND_ASSET_WORKERS",
		"LAND_DERIVER_WORKERS",
	] {
		assert!(
			Hosted::Environment::Registry::Find(Name).is_some(),

			"{Name} must be a typed environment registry row"
		);
	}

	if cfg!(any(windows, unix)) {
		assert!(Hosted::Platform::Memory::Available_Bytes().is_some());
	}
}
