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

#[cfg(not(target_family = "wasm"))]
#[test]
fn Rayon_Map_Preserves_Order_And_Matches_Sequential_Across_Worker_Counts() {
	let Items:Vec<usize> = (0..257).collect();

	let Sequential:Vec<usize> = Items.iter().map(|Each| Each * 3 + 1).collect();

	assert_eq!(
		Hosted::Execution::Rayon::Map(&Items, |Each| Each * 3 + 1),
		Sequential,
		"process-wide pool map equals the sequential pass"
	);

	let Empty:Vec<usize> = Vec::new();

	assert!(
		Hosted::Execution::Rayon::Map(&Empty, |Each| Each * 3).is_empty(),
		"an empty map is empty"
	);

	for Workers in [1usize, 2, 4, 8] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("build bounded pool");

		let Mapped = Hosted::Execution::Rayon::Install(Some(&Pool), || {
			Hosted::Execution::Rayon::Map(&Items, |Each| Each * 3 + 1)
		});

		assert_eq!(
			Mapped, Sequential,
			"map on a {Workers}-worker pool equals the sequential pass"
		);
	}
}

#[test]
fn Workload_Calibration_Estimate_Matches_Measured_Hook_And_Stays_Bounded() {
	let All = [
		Workload::Cargo,
		Workload::Compiler,
		Workload::Maintain,
		Workload::Derivation,
		Workload::Asset,
	];

	let Reference = Resources {
		Parallelism:16,

		Available_Memory_Bytes:Some(2 * 1024 * MIB),
	};

	for Workload in All {
		let Estimate = Workload.Per_Worker_Bytes();

		assert!(Estimate > 0, "{} estimate is positive", Workload.As_Str());

		// The declared workload estimate and the calibration hook must agree
		// for every workload and resource snapshot.
		assert_eq!(
			Resolve(Workload, Reference, None),
			Resolve_Measured(Estimate, Reference, None),
			"declared estimate equals the measured hook for {}",
			Workload.As_Str()
		);

		for Parallelism in [0usize, 1, 3, 16, usize::MAX] {
			for Memory in [
				None,
				Some(0u64),
				Some(64 * MIB),
				Some(2 * 1024 * MIB),
				Some(1024 * 1024 * MIB),
			] {
				let Resources =
					Resources { Parallelism, Available_Memory_Bytes:Memory };

				for Override in
					[None, Some(0u64), Some(1), Some(4), Some(999_999)]
				{
					let Resolved = Resolve(Workload, Resources, Override);

					assert!(Resolved >= 1, "at least one worker");

					let Ceiling = Parallelism.clamp(
						1,
						Hosted::Execution::Topology::MAX_WORKER_THREADS,
					);

					assert!(
						Resolved <= Ceiling,
						"resolve never exceeds clamped CPU parallelism"
					);

					if let Some(Value) = Override.filter(|Value| *Value > 0) {
						let Clamped = usize::try_from(Value)
							.unwrap_or(usize::MAX)
							.clamp(1, Ceiling);

						assert_eq!(
							Resolved, Clamped,
							"positive override is clamped to CPU parallelism"
						);
					}
				}
			}
		}
	}
}

#[test]
fn Parallel_Map_Preserves_Order_Across_Worker_Counts() {
	use Hosted::Derivation::Incremental::Parallel_Map;

	let Items:Vec<usize> = (0..257).collect();

	let Sequential:Vec<usize> = Items.iter().map(|Each| Each * 5 + 2).collect();

	for Workers in [0usize, 1, 2, 4, 8] {
		let Mapped =
			Parallel_Map(&Items, Workers, |Index, Each| (Index, Each * 5 + 2));

		assert_eq!(
			Mapped.into_iter().map(|(_, Value)| Value).collect::<Vec<_>>(),
			Sequential,
			"Parallel_Map with {Workers} workers equals the sequential pass"
		);
	}

	let Empty:Vec<usize> = Vec::new();

	assert!(Parallel_Map(&Empty, 4, |_, Each| Each + 1).is_empty());
}

#[test]
fn Parallel_Try_Map_Keeps_Lowest_Index_Error_And_Cancellation() {
	use std::sync::atomic::{AtomicBool, Ordering};

	use Hosted::Derivation::Incremental::{Map_Outcome, Parallel_Try_Map};

	let Items:Vec<usize> = (0..64).collect();

	match Parallel_Try_Map(
		&Items,
		4,
		|_, Each| Ok::<usize, String>(Each * 2),
		None,
	) {
		Map_Outcome::Completed(Values) => {
			assert_eq!(
				Values,
				Items.iter().map(|Each| Each * 2).collect::<Vec<_>>()
			);
		},

		_ => panic!("all-ok map must complete"),
	}

	match Parallel_Try_Map(
		&Items,
		4,
		|Index, _| match Index {
			3 => Err(String::from("three")),

			7 => Err(String::from("seven")),

			_ => Ok(Index),
		},
		None,
	) {
		Map_Outcome::Failed(Why) => {
			assert_eq!(Why, "three", "lowest index error wins")
		},

		_ => panic!("expected the lowest-index failure"),
	}

	let Cancel = AtomicBool::new(true);

	let Cancelled = Parallel_Try_Map(
		&Items,
		4,
		|_, Each| Ok::<usize, String>(*Each),
		Some(&Cancel),
	);

	assert!(
		matches!(Cancelled, Map_Outcome::Cancelled),
		"pre-set cancel yields Cancelled"
	);

	let _ = Ordering::Relaxed;
}
