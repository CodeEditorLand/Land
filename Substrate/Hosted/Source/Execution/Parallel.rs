//! # Hosted::Execution::Parallel: bounded ordered in-process parallel map and walk
//!
//! ## Contract
//!
//! - `Parallel_Map(Items, Workers, Work) -> Vec<R>`: run `Work` over `Items`
//!   with at most `Workers` scoped threads (clamped to
//!   `Execution::Topology::MAX_WORKER_THREADS` and to the item count) and
//!   return results in item order regardless of scheduling.
//! - `Parallel_Try_Map(Items, Workers, Work, Cancel) -> Map_Outcome<R, E>`: the
//!   same bounded ordered map where an error stops admission of new items;
//!   the lowest-index error wins deterministically, a cancelled `Cancel` flag
//!   stops admission and yields `Map_Outcome::Cancelled` when no error was
//!   recorded.
//! - `Map_Outcome<R, E>`: `Completed(Vec<R>)`, `Failed(E)` or `Cancelled`.
//! - `Walk_Files(Roots, Follow_Links, Workers) -> Vec<PathBuf>`: walk every
//!   file below `Roots` with at most `Workers` scoped threads and return the
//!   sorted absolute file paths; unreadable directories are skipped, never an
//!   error, `Follow_Links` matches `Path::is_dir`/`is_file` (symlinks followed)
//!   when true and walkdir's default (symlinks skipped) when false.
//! - `MUST` reassemble results by item index so aggregation order never
//!   depends on scheduling or worker count; `MUST` clamp `Workers` through the
//!   one `Execution::Topology::MAX_WORKER_THREADS` ceiling.
//!
//! ## Limits
//!
//! - Generic in-process helpers only; process spawning, lanes and budgets stay
//!   with the other `Hosted::Execution` modules, and the caller resolves the
//!   worker count through `Hosted::Execution::Worker`.
//! - Native targets only; wasm builds omit `Hosted::Execution`.

use std::{
	path::PathBuf,
	sync::{
		Mutex,
		MutexGuard,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
};

fn Lock<T>(Value: &Mutex<T>) -> MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(crate::Poison::Recover::Fn)
}

/// Outcome of one cancellable ordered parallel map.
#[derive(Debug)]
pub enum Map_Outcome<R, E> {
	/// Every item produced a value, in item order.
	Completed(Vec<R>),

	/// An item failed; the lowest-index error is returned.
	Failed(E),

	/// Admission was cancelled before every item ran.
	Cancelled,
}

/// Run `Work` over `Items` with at most `Workers` scoped threads; results are
/// returned in item order regardless of scheduling.
pub fn Parallel_Map<T, R>(
	Items: &[T],

	Workers: usize,

	Work: impl Fn(usize, &T) -> R + Sync,
) -> Vec<R>
where
	T: Sync,
	R: Send, {
	let Count = Items.len();

	let Workers = Workers
		.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS)
		.min(Count.max(1));

	if Workers <= 1 || Count <= 1 {
		return (0..Count).map(|Index| Work(Index, &Items[Index])).collect();
	}

	let Next = AtomicUsize::new(0);

	let Collected: Mutex<Vec<(usize, R)>> =
		Mutex::new(Vec::with_capacity(Count));

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| {
				loop {
					let Index = Next.fetch_add(1, Ordering::Relaxed);

					if Index >= Count {
						break;
					}

					let Value = Work(Index, &Items[Index]);

					Lock(&Collected).push((Index, Value));
				}
			});
		}
	});

	let mut Ordered: Vec<Option<R>> = (0..Count).map(|_| None).collect();

	for (Index, Value) in
		Collected.into_inner().unwrap_or_else(|Each| Each.into_inner())
	{
		if let Some(Slot) = Ordered.get_mut(Index) {
			*Slot = Some(Value);
		}
	}

	Ordered
		.into_iter()
		.enumerate()
		.map(|(Index, Value)| {
			match Value {
				Some(Value) => Value,

				None => Work(Index, &Items[Index]),
			}
		})
		.collect()
}

/// Run `Work` over `Items` with at most `Workers` scoped threads, results in
/// item order. The first error (lowest index) stops admission of new items
/// and is returned; `Cancel` stops admission and yields `Cancelled` when no
/// error was recorded.
pub fn Parallel_Try_Map<T, R, E>(
	Items: &[T],

	Workers: usize,

	Work: impl Fn(usize, &T) -> Result<R, E> + Sync,

	Cancel: Option<&AtomicBool>,
) -> Map_Outcome<R, E>
where
	T: Sync,
	R: Send,
	E: Send, {
	let Count = Items.len();

	let Cancelled = || Cancel.is_some_and(|Flag| Flag.load(Ordering::Relaxed));

	if Cancelled() {
		return Map_Outcome::Cancelled;
	}

	let Workers = Workers
		.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS)
		.min(Count.max(1));

	if Workers <= 1 || Count <= 1 {
		let mut Out = Vec::with_capacity(Count);

		for Index in 0..Count {
			if Cancelled() {
				return Map_Outcome::Cancelled;
			}

			match Work(Index, &Items[Index]) {
				Ok(Value) => Out.push(Value),

				Err(Why) => return Map_Outcome::Failed(Why),
			}
		}

		return Map_Outcome::Completed(Out);
	}

	let Next = AtomicUsize::new(0);

	let Stop = AtomicBool::new(false);

	let Collected: Mutex<Vec<(usize, Result<R, E>)>> =
		Mutex::new(Vec::with_capacity(Count));

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| {
				loop {
					if Stop.load(Ordering::Relaxed) || Cancelled() {
						break;
					}

					let Index = Next.fetch_add(1, Ordering::Relaxed);

					if Index >= Count {
						break;
					}

					let Value = Work(Index, &Items[Index]);

					if Value.is_err() {
						Stop.store(true, Ordering::Relaxed);
					}

					Lock(&Collected).push((Index, Value));
				}
			});
		}
	});

	let mut Ordered: Vec<Option<Result<R, E>>> =
		(0..Count).map(|_| None).collect();

	for (Index, Value) in
		Collected.into_inner().unwrap_or_else(|Each| Each.into_inner())
	{
		if let Some(Slot) = Ordered.get_mut(Index) {
			*Slot = Some(Value);
		}
	}

	// Lowest-index error wins, deterministically.
	for Slot in Ordered.iter_mut() {
		if Slot.as_ref().is_some_and(|Each| Each.is_err()) {
			if let Some(Err(Why)) = Slot.take() {
				return Map_Outcome::Failed(Why);
			}
		}
	}

	if Cancelled() {
		return Map_Outcome::Cancelled;
	}

	let mut Out: Vec<R> = Vec::with_capacity(Count);

	for (Index, Value) in Ordered.into_iter().enumerate() {
		match Value {
			Some(Ok(Value)) => Out.push(Value),

			Some(Err(Why)) => return Map_Outcome::Failed(Why),

			None => {
				// A slot can only be missing after cancellation or a stop
				// caused by an error already returned above; finish it
				// sequentially so no item is silently dropped.
				match Work(Index, &Items[Index]) {
					Ok(Value) => Out.push(Value),

					Err(Why) => return Map_Outcome::Failed(Why),
				}
			},
		}
	}

	Map_Outcome::Completed(Out)
}

fn Visit_Directories(
	Queue: &Mutex<Vec<PathBuf>>,

	Out: &Mutex<Vec<PathBuf>>,

	Follow_Links: bool,
) {
	loop {
		let Directory = { Lock(Queue).pop() };

		let Some(Directory) = Directory else {
			break;
		};

		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		let mut Found_Files: Vec<PathBuf> = Vec::new();

		let mut Found_Dirs: Vec<PathBuf> = Vec::new();

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Follow_Links {
				if Path.is_dir() {
					Found_Dirs.push(Path);
				} else if Path.is_file() {
					Found_Files.push(Path);
				}
			} else {
				match Entry.file_type() {
					Ok(Kind) if Kind.is_dir() => Found_Dirs.push(Path),

					Ok(Kind) if Kind.is_file() => Found_Files.push(Path),

					_ => {},
				}
			}
		}

		if !Found_Files.is_empty() {
			Lock(Out).extend(Found_Files);
		}

		if !Found_Dirs.is_empty() {
			Lock(Queue).extend(Found_Dirs);
		}
	}
}

/// Walk every file below `Roots` with at most `Workers` scoped threads and
/// return the sorted absolute file paths (unreadable directories are skipped,
/// never an error). `Follow_Links` matches `Path::is_dir`/`is_file`
/// (symlinks followed) when true and walkdir's default (symlinks skipped)
/// when false.
pub fn Walk_Files(
	Roots: &[PathBuf],

	Follow_Links: bool,

	Workers: usize,
) -> Vec<PathBuf> {
	let Queue: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

	let Out: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

	{
		let mut Pending = Lock(&Queue);

		let mut Found = Lock(&Out);

		for Root in Roots {
			if Follow_Links {
				if Root.is_file() {
					Found.push(Root.clone());
				} else if Root.is_dir() {
					Pending.push(Root.clone());
				}
			} else {
				match std::fs::symlink_metadata(Root) {
					Ok(Meta) if Meta.is_dir() => Pending.push(Root.clone()),

					Ok(Meta) if Meta.is_file() => Found.push(Root.clone()),

					_ => {},
				}
			}
		}
	}

	let Workers =
		Workers.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS);

	if Workers <= 1 {
		Visit_Directories(&Queue, &Out, Follow_Links);
	} else {
		std::thread::scope(|Scope| {
			for _ in 0..Workers {
				Scope.spawn(|| {
					Visit_Directories(&Queue, &Out, Follow_Links);
				});
			}
		});
	}

	let mut Files = Out.into_inner().unwrap_or_else(|Each| Each.into_inner());

	Files.sort();

	Files
}
