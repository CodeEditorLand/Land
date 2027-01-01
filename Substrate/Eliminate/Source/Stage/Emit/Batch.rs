//! # Eliminate::Stage::Emit::Batch: bounded ordered parallel emit for independent files
//!
//! ## Contract
//!
//! - `Fn(Jobs) -> Contract::Result::ContractResultType<Vec<bool>>`: emits every
//!   `(At, Text, Producer)` job through the one write stage (`super::Write`, so
//!   `LAND_REACTOR_BUILD=1` keeps using the content-addressed emit cache) and
//!   returns each job's `changed` flag **in input order**. The first error in
//!   input order is returned, so a batch names the same failing file a
//!   sequential loop would.
//! - Worker count: `LAND_REACTOR_BUILD_PARALLEL` parsed as an unsigned integer,
//!   clamped to `1..=MAX_WORKERS`; unset, malformed or `0` means one worker
//!   (the unchanged sequential loop). At most one worker per job.
//! - `MUST` produce byte-identical outputs and the same returned flags as the
//!   sequential loop for every worker count: each job writes a distinct output
//!   path, and outputs are the pure result of the job's text, producer and the
//!   unchanged `Form`/`Save` path.
//! - A batch whose output paths repeat (after lexical `.`/`..` cleanup,
//!   case-insensitively so Windows spellings cannot alias) falls back to the
//!   sequential loop in input order, because concurrent writes to one path
//!   would race and the last writer would not be deterministic.
//! - With more than one worker, jobs are claimed from one atomic counter, so a
//!   slow job never blocks the others; on error, jobs already started may have
//!   written their outputs, but the returned error is still the first in input
//!   order and a rerun rewrites every output identically (write only when the
//!   bytes changed).
//!
//! ## Limits
//!
//! - Only `Emit::Write` jobs are batched; `Write_Checked::Fn` carries a
//!   caller-supplied validator with no stable identity and stays sequential.
//! - `.ts` type-checks are serialized inside the shared tsrs gate, so the
//!   speedup is in parsing, inlining, formatting and writing, not in
//!   type-checking.
//! - Duplicate detection is lexical: callers pass the output paths they mean;
//!   two different spellings that resolve to one file through a link or a
//!   different working directory are not detected.
//! - The registry settlement fixed point (`Constructive::Registry::Fixpoint::
//!   Settle`) routes both its settled template writes (`Generated/`) and its
//!   expanded target writes (`OUT_DIR/Expanded/`) through `Fn`, so a build with
//!   `LAND_REACTOR_BUILD_PARALLEL` greater than one emits those independent
//!   files concurrently while duplicate target names still fall back to
//!   sequential input order.
//!
//! Because: generated registries and model files are independent per output
//! path, and their inlining/formatting/writing is CPU and I/O bound; a bounded
//! worker pool preserves the sequential loop's bytes, order and first error
//! while using the idle cores.

/// Largest worker count honoured from `LAND_REACTOR_BUILD_PARALLEL`.
const MAX_WORKERS: usize = 32;

/// The environment knob that enables parallel emit.
const PARALLEL_ENV: &str = "LAND_REACTOR_BUILD_PARALLEL";

/// Emit every independent job with bounded worker parallelism.
///
/// # Errors
///
/// Returns the first job error in input order (parse, script or write),
/// unchanged from `super::Write`.
pub fn Fn(
	Jobs: &[(&std::path::Path, &str, &str)],
) -> crate::Contract::Result::ContractResultType<Vec<bool>> {
	Fn_With(Jobs, Workers())
}

/// Parse the worker count from one environment value: unset, malformed or `0`
/// means one worker; larger values are clamped to `MAX_WORKERS`.
pub(crate) fn Parse_Workers(Value: Option<&str>) -> usize {
	match Value.map(str::trim).and_then(|Each| Each.parse::<usize>().ok()) {
		Some(Count) if Count > 0 => Count.min(MAX_WORKERS),

		_ => 1,
	}
}

/// The configured worker count for this process.
fn Workers() -> usize {
	Parse_Workers(Hosted::Environment::Read::String(PARALLEL_ENV).as_deref())
}

/// `Fn` with an explicit worker count; the testable core without env reads.
/// Callers that do not need an explicit count use `Fn`, which reads
/// `LAND_REACTOR_BUILD_PARALLEL` and clamps it to `MAX_WORKERS`.
pub fn Fn_With(
	Jobs: &[(&std::path::Path, &str, &str)],

	Workers: usize,
) -> crate::Contract::Result::ContractResultType<Vec<bool>> {
	if Workers <= 1 || Jobs.len() <= 1 || Duplicates(Jobs) {
		let mut Out: Vec<bool> = Vec::with_capacity(Jobs.len());

		for (At, Text, Producer) in Jobs {
			Out.push(super::Write(At, Text, Producer)?);
		}

		return Ok(Out);
	}

	let Workers = Workers.min(Jobs.len());

	let Next = std::sync::atomic::AtomicUsize::new(0);

	let Results: std::sync::Mutex<
		Vec<Option<Result<bool, crate::Contract::Error::ContractErrorEnum>>>,
	> = std::sync::Mutex::new(
		std::iter::repeat_with(|| None).take(Jobs.len()).collect(),
	);

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			let _ = Scope.spawn(|| {
				loop {
					let Index =
						Next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

					if Index >= Jobs.len() {
						break;
					}

					let (At, Text, Producer) = Jobs[Index];

					let Outcome = super::Write(At, Text, Producer);

					let mut Slots = Results
						.lock()
						.unwrap_or_else(Hosted::Poison::Recover::Fn);

					Slots[Index] = Some(Outcome);
				}
			});
		}
	});

	let mut Slots =
		Results.into_inner().unwrap_or_else(Hosted::Poison::Recover::Fn);

	let mut Out: Vec<bool> = Vec::with_capacity(Jobs.len());

	for (Index, Slot) in Slots.drain(..).enumerate() {
		match Slot {
			Some(Ok(Changed)) => Out.push(Changed),

			Some(Err(Why)) => return Err(Why),

			None => {
				return Err(crate::Contract::Error::ContractErrorEnum::Write {
					Path: Jobs
						.get(Index)
						.map(|(At, ..)| At.display().to_string())
						.unwrap_or_default(),

					Source: String::from(
						"emit worker finished without recording an outcome",
					),
				});
			},
		}
	}

	Ok(Out)
}

/// Whether two jobs name the same output path after lexical cleanup; compared
/// case-insensitively so Windows spellings cannot alias two workers onto one
/// file.
fn Duplicates(Jobs: &[(&std::path::Path, &str, &str)]) -> bool {
	let mut Seen: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for (At, ..) in Jobs {
		if !Seen.insert(Clean(At).to_string_lossy().to_lowercase()) {
			return true;
		}
	}

	false
}

/// Lexically remove `.` and `..` components without touching the filesystem.
fn Clean(At: &std::path::Path) -> std::path::PathBuf {
	let mut Out = std::path::PathBuf::new();

	for Component in At.components() {
		match Component {
			std::path::Component::CurDir => {},

			std::path::Component::ParentDir => {
				let _ = Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Out
}

#[cfg(test)]
mod Tests {
	include!("Batch/Tests.rs");
}
