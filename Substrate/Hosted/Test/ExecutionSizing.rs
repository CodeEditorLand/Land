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

const MIB: u64 = 1024 * 1024;

#[test]
fn Adaptive_Default_Respects_Parallelism_And_Memory_Headroom() {
	let Resources = Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(2 * 1024 * MIB),
	};

	// 2 GiB * 3/4 = 1.5 GiB usable; Compiler costs 256 MiB per worker.
	assert_eq!(Resolve(Workload::Compiler, Resources, None), 6);

	// Cargo costs 1536 MiB per worker: 1.5 GiB fits one worker.
	assert_eq!(Resolve(Workload::Cargo, Resources, None), 1);

	// Unknown memory falls back to the CPU bound only.
	let Unknown = Resources { Parallelism: 12, Available_Memory_Bytes: None };

	assert_eq!(Resolve(Workload::Maintain, Unknown, None), 12);
}

#[test]
fn Explicit_Override_Never_Exceeds_Parallelism() {
	let Resources = Resources {
		Parallelism: 4,

		Available_Memory_Bytes: Some(8 * 1024 * MIB),
	};

	assert_eq!(Resolve(Workload::Asset, Resources, Some(2)), 2);

	assert_eq!(Resolve(Workload::Asset, Resources, Some(999_999)), 4);

	assert_eq!(Resolve(Workload::Asset, Resources, Some(0)), 4);
}

#[test]
fn Measured_Bytes_Override_The_Declared_Workload_Estimate() {
	let Resources =
		Resources { Parallelism: 8, Available_Memory_Bytes: Some(1024 * MIB) };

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

	let Items: Vec<usize> = (0..257).collect();

	let Sequential: Vec<usize> =
		Items.iter().map(|Each| Each * 3 + 1).collect();

	assert_eq!(
		Hosted::Execution::Rayon::Map(&Items, |Each| Each * 3 + 1),

		Sequential,

		"process-wide pool map equals the sequential pass"
	);

	let Empty: Vec<usize> = Vec::new();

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
		Parallelism: 16,

		Available_Memory_Bytes: Some(2 * 1024 * MIB),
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
					Resources { Parallelism, Available_Memory_Bytes: Memory };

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

	let Items: Vec<usize> = (0..257).collect();

	let Sequential: Vec<usize> =
		Items.iter().map(|Each| Each * 5 + 2).collect();

	for Workers in [0usize, 1, 2, 4, 8] {
		let Mapped =
			Parallel_Map(&Items, Workers, |Index, Each| (Index, Each * 5 + 2));

		assert_eq!(
			Mapped.into_iter().map(|(_, Value)| Value).collect::<Vec<_>>(),

			Sequential,

			"Parallel_Map with {Workers} workers equals the sequential pass"
		);
	}

	let Empty: Vec<usize> = Vec::new();

	assert!(Parallel_Map(&Empty, 4, |_, Each| Each + 1).is_empty());
}

#[test]
fn Parallel_Try_Map_Keeps_Lowest_Index_Error_And_Cancellation() {

	use std::sync::atomic::{AtomicBool, Ordering};

	use Hosted::Derivation::Incremental::{Map_Outcome, Parallel_Try_Map};

	let Items: Vec<usize> = (0..64).collect();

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

		|Index, _| {
			match Index {
				3 => Err(String::from("three")),

				7 => Err(String::from("seven")),

				_ => Ok(Index),
			}
		},

		None,
	) {
		Map_Outcome::Failed(Why) => {
			assert_eq!(Why, "three", "lowest index error wins")
		},

		_ => panic!("expected the lowest-index failure"),
	}

	let Cancel = AtomicBool::new(true);

	let Cancelled_Outcome = Parallel_Try_Map(
		&Items,

		4,

		|_, Each| Ok::<usize, String>(*Each),

		Some(&Cancel),
	);

	assert!(
		matches!(Cancelled_Outcome, Map_Outcome::Cancelled),

		"pre-set cancel yields Cancelled"
	);

	let _ = Ordering::Relaxed;
}

#[test]
fn Topology_Resolution_And_Clamping_Stay_Bounded() {

	use Hosted::Execution::Topology::{
		DEFAULT_MAX_BLOCKING_THREADS,
		MAX_BLOCKING_THREADS,
		MAX_WORKER_THREADS,
		RAYON_STACK_BYTES,
		Rayon,
		SHARED_MAX_BLOCKING_THREADS,
		SHARED_WORKERS,
		Tokio,
		Topology,
	};

	let Defaults = Tokio::Resolve(None, None, 8);

	assert_eq!(Defaults.WorkerThreads, 8);

	assert_eq!(Defaults.MaxBlockingThreads, DEFAULT_MAX_BLOCKING_THREADS);

	assert_eq!(Tokio::Resolve(Some("6"), Some("12"), 8).WorkerThreads, 6);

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

		assert_eq!(Resolved.MaxBlockingThreads, DEFAULT_MAX_BLOCKING_THREADS);
	}

	let Shared = Tokio::Shared();

	assert_eq!(Shared.WorkerThreads, SHARED_WORKERS);

	assert_eq!(Shared.MaxBlockingThreads, SHARED_MAX_BLOCKING_THREADS);

	assert!(Topology::Stock().Tokio.WorkerThreads >= 1);

	assert!(Topology::Stock().Tokio.WorkerThreads <= MAX_WORKER_THREADS);

	assert_eq!(Rayon::Resolve(None, 8).Workers, 8);

	assert_eq!(Rayon::Resolve(Some("0"), 8).Workers, 8);

	assert_eq!(Rayon::Resolve(Some("abc"), 8).Workers, 8);

	assert_eq!(Rayon::Resolve(Some("4"), 8).Workers, 4);

	assert_eq!(Rayon::Resolve(Some("4"), 8).StackBytes, RAYON_STACK_BYTES);

	let Clamped_Tokio = Tokio {
		WorkerThreads: 0,

		MaxBlockingThreads: 0,

		ThreadName: "land-test",
	}
	.Clamped();

	assert_eq!(Clamped_Tokio.WorkerThreads, 1);

	assert_eq!(Clamped_Tokio.MaxBlockingThreads, 1);

	let Clamped_Rayon = Rayon { Workers: 0, StackBytes: 0 }.Clamped();

	assert_eq!(Clamped_Rayon.Workers, 1);

	assert_eq!(Clamped_Rayon.StackBytes, 1);

	let Maintain = Topology::Maintain();

	assert!(Maintain.Rayon.Workers >= 1);

	assert!(Maintain.Rayon.Workers <= MAX_WORKER_THREADS);

	assert_eq!(Maintain.Rayon.StackBytes, RAYON_STACK_BYTES);

	assert!(Maintain.Tokio.WorkerThreads >= 1);

	assert!(Maintain.Tokio.WorkerThreads <= MAX_WORKER_THREADS);

	assert!(Maintain.Tokio.MaxBlockingThreads >= 1);

	assert!(Maintain.Tokio.MaxBlockingThreads <= MAX_BLOCKING_THREADS);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Rayon_Build_Clamps_Zero_Workers_And_Keeps_Order() {

	use Hosted::Execution::Topology::{RAYON_STACK_BYTES, Rayon as Shape};

	let Items: Vec<usize> = (0..129).collect();

	let Sequential: Vec<usize> =
		Items.iter().map(|Each| Each * 7 + 3).collect();

	let Pools = [
		Hosted::Execution::Rayon::Build(0, RAYON_STACK_BYTES)
			.expect("zero workers clamp to one"),

		Hosted::Execution::Rayon::Build_With(Shape {
			Workers: 0,

			StackBytes: RAYON_STACK_BYTES,
		})
		.expect("zero topology workers clamp to one"),

		Hosted::Execution::Rayon::Build_Named(
			0,

			RAYON_STACK_BYTES,

			"land-test-zero",
		)
		.expect("named zero workers clamp to one"),
	];

	for Pool in Pools {
		let Mapped = Hosted::Execution::Rayon::Install(Some(&Pool), || {
			Hosted::Execution::Rayon::Map(&Items, |Each| Each * 7 + 3)
		});

		assert_eq!(
			Mapped, Sequential,

			"clamped pool map equals the sequential pass"
		);
	}
}

#[test]
fn Spawn_Scoped_Runs_Work_And_Contains_Panics() {

	let Outcome =
		Hosted::Execution::Spawn::Scoped(2 * 1024 * 1024, || 21usize * 2);

	assert!(Outcome.is_ok(), "scoped work starts");

	assert_eq!(Outcome.ok().and_then(|Joined| Joined.ok()), Some(42));

	let Panicked =
		Hosted::Execution::Spawn::Scoped(2 * 1024 * 1024, || -> usize {
			panic!("scoped panic is contained")
		});

	assert!(Panicked.is_ok(), "scoped panic is contained by the join");

	assert!(Panicked.ok().and_then(|Joined| Joined.ok()).is_none());

	assert!(
		!Hosted::Execution::Runtime::Available(),

		"the test thread runs outside a Tokio runtime"
	);
}

#[test]
fn Capacity_And_Lane_Defaults_Stay_Bounded() {

	use Hosted::Execution::{Capacity, Lane};

	for (Each, Base, Index) in [
		(Lane::ExecutionLane::Interactive, Capacity::Interactive, 0usize),

		(Lane::ExecutionLane::Normal, Capacity::Normal, 1),

		(Lane::ExecutionLane::Background, Capacity::Background, 2),
	] {
		assert_eq!(Each.Index(), Index);

		assert_eq!(Each.Capacity(), Base);

		assert_eq!(Capacity::Base(Each), Base);

		assert!(
			Capacity::Fn(Each) >= 1,

			"configured lane capacity is positive"
		);
	}

	assert_eq!(Capacity::Interactive, 64);

	assert_eq!(Capacity::Normal, 128);

	assert_eq!(Capacity::Background, 32);
}

#[test]
fn Global_Handle_And_Shared_Runtime_Are_Bounded_Singletons() {

	use Hosted::Execution::{Global, Runtime};

	assert!(
		std::ptr::eq(Global::Fn(), Global::Fn()),

		"the process-wide lane handle is initialized once"
	);

	assert!(
		std::ptr::eq(Runtime::Shared(), Runtime::Shared()),

		"the process-wide Tokio runtime is built once"
	);

	assert_eq!(Runtime::Block_On(async { 40u32 + 2 }), 42);

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	assert_eq!(Runtime::Block_On_Owned(&Owned, async { 7u32 }), 7);

	assert!(
		!Runtime::Available(),

		"the test thread is not inside a Tokio runtime"
	);
}

#[test]
fn Lane_Permits_Bound_Admission_And_Release_On_Completion() {

	use Hosted::Execution::{Handle::Handle as Lanes, Lane, Runtime};

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	let Rejected = Runtime::Block_On_Owned(&Owned, async {
		let Handle = Lanes::New([1, 1, 1]);

		let First =
			Handle.Try_Submit(Lane::ExecutionLane::Normal, async { 1usize });

		assert!(First.is_ok(), "the first admission takes the single permit");

		let Second =
			Handle.Try_Submit(Lane::ExecutionLane::Normal, async { 2usize });

		assert!(
			Second.is_err(),

			"a second admission is refused while the permit is held"
		);

		let First = match First {
			Ok(Handle) => Handle,

			Err(_) => panic!("first admission handle"),
		};

		assert_eq!(First.await.expect("first task"), 1);

		let Third =
			Handle.Try_Submit(Lane::ExecutionLane::Normal, async { 3usize });

		let Third = match Third {
			Ok(Handle) => Handle,

			Err(_) => {
				panic!("permit is released after the first task completes")
			},
		};

		assert_eq!(Third.await.expect("third task"), 3);

		Handle.Metrics().Normal.Rejected
	});

	assert_eq!(Rejected, 1, "exactly one admission was refused");
}

#[test]
fn Spawn_Thread_Runs_Named_Work_And_Joins() {

	let Handle =
		Hosted::Execution::Spawn::Thread("land-test-thread", 0, || {
			(std::thread::current().name().map(str::to_string), 6usize * 7)
		})
		.expect("named thread spawns");

	let (Name, Value) = Handle.join().expect("named thread joins");

	assert_eq!(Name.as_deref(), Some("land-test-thread"));

	assert_eq!(Value, 42);
}

#[test]
fn Detached_Admission_Refuses_And_Drops_Over_Capacity() {

	use std::sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	};

	use Hosted::Execution::{Handle::Handle as Lanes, Lane, Runtime};

	struct Mark(Arc<AtomicBool>);

	impl Drop for Mark {
		fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
	}

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	let (Accepted, Refused, Dropped) = Runtime::Block_On_Owned(&Owned, async {
		let Handle = Lanes::New([1, 1, 1]);

		let First = Handle.Detached(Lane::ExecutionLane::Normal, async {
			std::future::pending::<()>().await;
		});

		let Dropped_Flag = Arc::new(AtomicBool::new(false));

		let Guard = Mark(Arc::clone(&Dropped_Flag));

		let Second = Handle.Detached(Lane::ExecutionLane::Normal, async move {
			let _Guard = Guard;

			std::future::pending::<()>().await;
		});

		(First.is_ok(), Second.is_err(), Dropped_Flag.load(Ordering::SeqCst))
	});

	assert!(Accepted, "the first detached admission takes the only permit");

	assert!(
		Refused,

		"the second detached admission is refused while the lane is full"
	);

	assert!(
		Dropped,

		"the refused operation future is dropped, closing its stream"
	);
}

#[test]
fn Spawn_Owned_Requires_A_Runtime_And_Runs_Work() {

	use Hosted::Execution::{Lane, Runtime, Spawn};

	assert!(
		Spawn::Owned(Lane::ExecutionLane::Background, async { 1usize })
			.is_err(),

		"owned spawn outside a runtime is refused, never panicking"
	);

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	let Value = Runtime::Block_On_Owned(&Owned, async {
		let Task =
			Spawn::Owned(Lane::ExecutionLane::Background, async { 6usize * 7 })
				.expect("owned spawn inside a runtime");

		Task.await.expect("owned task joins")
	});

	assert_eq!(Value, 42);
}

#[test]
fn Tauri_Spawn_Uses_Registered_Handle_And_Blocking_Joins() {

	use Hosted::Execution::{Lane, Runtime, Spawn};

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	let Registered = Runtime::Tauri_Handle_Of(&Owned);

	assert_eq!(Registered.id(), Runtime::Tauri_Handle().id());

	let Value = Runtime::Block_On_Owned(&Owned, async {
		let AsyncTask =
			Spawn::Tauri(Lane::ExecutionLane::Background, async { 6usize * 7 });

		let AsyncValue = AsyncTask.await.expect("tauri async task");

		let BlockingTask =
			Spawn::Tauri_Blocking(Lane::ExecutionLane::Background, || {
				40usize + 2
			});

		let BlockingValue = BlockingTask.await.expect("tauri blocking task");

		(AsyncValue, BlockingValue)
	});

	assert_eq!(Value, (42, 42));
}

#[test]
fn Spawn_Blocking_And_Try_Blocking_Run_Work_And_Join() {

	use Hosted::Execution::{Lane, Runtime, Spawn};

	let Owned = Runtime::Current_Thread().expect("current-thread runtime");

	let Value = Runtime::Block_On_Owned(&Owned, async {
		let Blocking =
			Spawn::Blocking(Lane::ExecutionLane::Background, || 40usize + 2)
				.await
				.await
				.expect("blocking work runs");

		let Try_Blocking =
			Spawn::Try_Blocking(Lane::ExecutionLane::Background, || 6usize * 7)
				.expect("lane has capacity");

		let Async =
			Spawn::Async(Lane::ExecutionLane::Background, async { 42usize })
				.await;

		let Try_Async =
			Spawn::Try_Async(Lane::ExecutionLane::Background, async {
				42usize
			})
			.expect("lane has capacity");

		(
			Blocking,

			Try_Blocking.await.expect("try blocking joins"),

			Async.await.expect("async joins"),

			Try_Async.await.expect("try async joins"),
		)
	});

	assert_eq!(Value, (42, 42, 42, 42));
}
