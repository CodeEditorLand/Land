//! # Hosted::Certificate::Fresh: certificate freshness verification over the row-state owner
//!
//! ## Contract
//!
//! - `Fn(Certificate, Root)`: recompute every recorded `File`, `Section`,
//!   `Directory` and `Glob` digest through `Row_State` with the no-custom-row
//!   resolver and report stale, drifted, missing, unreadable and glob-empty
//!   rows; `Symbolic` rows are skipped; recorded `Missing` inputs report
//!   `MissingInput` and recorded `Missing` outputs report `MissingOutput` unless
//!   `BuildOnly`.
//! - `With<F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync>`:
//!   closure-view adapter over `With_Resolver`, keeping the existing
//!   `Hosted::Certificate::Fresh::With` signature.
//! - `With_Resolver(Certificate, Root, Resolver)`: the one freshness engine;
//!   rows verify in parallel on the bounded derivation worker pool and the
//!   returned problems are sorted and deduplicated deterministically. Custom
//!   rows resolve through `Resolver::Resolve_Row` with the certificate context.
//! - `With_Session(Certificate, Root, Session)`: `With_Resolver` over the
//!   `Session::Session_Resolver` view so every certificate row is memoized by
//!   the session while findings, labels, codes and messages stay identical to
//!   `Fn`.
//! - `Batch(Certificates, Root)`: verify many certificates in input order in one
//!   bounded worker pass; results regroup per certificate in input order and are
//!   sorted/deduplicated exactly like `With_Resolver`.
//! - `Artifact(Root, Relative)` and `Artifact_Batch(Root, Relatives)`: read,
//!   structurally `Verify` and freshness-check checked-in certificates; batch
//!   keeps input order and returns one result per relative path.
//! - Finding codes and messages are unchanged from the legacy verifier:
//!   `StaleInput`/`DriftedOutput` with recorded and current `(SHA, Bytes)`,
//!   `MissingInput`/`MissingOutput` (exempt for output `BuildOnly`),
//!   `UnreadableInput`/`UnreadableOutput` with the resolver/tree error text, and
//!   a drifted/empty-glob message; `Same_Row` keeps zero recorded bytes
//!   compatible with any current count.
//! - `MUST NOT` write files, rows or certificates; freshness stays read-only.
//!
//! ## Limits
//!
//! - Does not run semantic invariants or derive outputs; `Verify` stays with
//!   `Hosted::Certificate::Verify` and callers own semantic checks.

use std::path::Path;

use crate::Derivation::Certificate;

use super::{
	DigestRow, Problem, Regen_Of, Resolver::{Current_Only, Fn_Resolver, Resolver},
	Row_State, Session,
};

#[derive(Clone, Copy)]
enum Task<'a> {
	Input(&'a DigestRow),

	Output(&'a DigestRow),
}

/// Collect one certificate's digest tasks and static missing-row problems.
fn Fresh_Tasks<'a>(
	Certificate: &'a Certificate,

	Regen: &str,

	Tasks: &mut Vec<Task<'a>>,

	Problems: &mut Vec<Problem>,
) {
	for Row in &Certificate.Inputs {
		match Row.Kind.as_str() {
			"File" | "Section" | "Directory" | "Glob" => {
				Tasks.push(Task::Input(Row));
			},

			"Missing" => {
				Problems.push(Problem::New(
					"MissingInput",
					&Row.Path,
					format!("input `{}` is missing", Row.Path),
					Regen,
				))
			},

			_ => {},
		}
	}

	for Row in &Certificate.Outputs {
		match Row.Kind.as_str() {
			"File" | "Section" | "Directory" | "Glob" => {
				Tasks.push(Task::Output(Row));
			},

			"Missing" => {
				if Row.Policy != "BuildOnly" {
					Problems.push(Problem::New(
						"MissingOutput",
						&Row.Path,
						format!("output `{}` is missing", Row.Path),
						Regen,
					));
				}
			},

			_ => {},
		}
	}
}

fn Verify_Task(
	Task: Task<'_>,

	Certificate: &Certificate,

	Root: &Path,

	Regen: &str,

	Resolver: &dyn Resolver,
) -> Option<Problem> {
	let (Row, Is_Input) = match Task {
		Task::Input(Row) => (Row, true),

		Task::Output(Row) => (Row, false),
	};

	let Build_Only = !Is_Input && Row.Policy == "BuildOnly";

	let (Subject, Missing_Code, Drift_Code, Unreadable_Code) = match Is_Input {
		true => ("input", "MissingInput", "StaleInput", "UnreadableInput"),

		false => {
			("output", "MissingOutput", "DriftedOutput", "UnreadableOutput")
		}
	};

	let Drift = |Kind: &str, SHA: &str, Bytes: u64| {
		Problem::New(
			Drift_Code,
			&Row.Path,
			format!(
				"{Subject} {Kind} `{}`: recorded {} ({} bytes) now {} ({} \
				 bytes)",
				Row.Path, Row.SHA256, Row.Bytes, SHA, Bytes
			),
			Regen,
		)
	};

	let Missing = |Kind: &str| {
		if Build_Only {
			None
		} else {
			Some(Problem::New(
				Missing_Code,
				&Row.Path,
				format!(
					"{Subject} {Kind} `{}` is missing (recorded {})",
					Row.Path, Row.SHA256
				),
				Regen,
			))
		}
	};

	match Row_State::Resolve_Current_Row(Certificate, Row, Root, Resolver) {
		Row_State::Current_Row::Skipped => None,

		Row_State::Current_Row::Digest { SHA, Bytes, Label } => {
			match Row_State::Same_Row(Row, &SHA, Bytes) {
				true => None,

				false => Some(Drift(&Label, &SHA, Bytes)),
			}
		},

		Row_State::Current_Row::Missing { Label } => Missing(Label),

		Row_State::Current_Row::Unreadable(Why) => {
			Some(Problem::New(Unreadable_Code, &Row.Path, Why, Regen))
		},

		Row_State::Current_Row::Glob_Empty => {
			if Row.SHA256.is_empty() && Row.Bytes == 0 {
				None
			} else if Build_Only {
				None
			} else {
				Some(Problem::New(
					Drift_Code,
					&Row.Path,
					format!(
						"{Subject} glob `{}`: recorded {} ({} bytes) now \
						 matches nothing",
						Row.Path, Row.SHA256, Row.Bytes
					),
					Regen,
				))
			}
		},
	}
}

/// Recompute every recorded `File`, `Section`, `Directory` and `Glob` digest
/// below `Root` and report stale, drifted or missing rows.
pub fn Fn(Certificate: &Certificate, Root: &Path) -> Vec<Problem> {
	With_Resolver(Certificate, Root, &Current_Only)
}

/// `With_Resolver` over one closure resolver.
pub fn With<F>(Certificate: &Certificate, Root: &Path, Resolve: F) -> Vec<Problem>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let Adapter = Fn_Resolver(Resolve);

	With_Resolver(Certificate, Root, &Adapter)
}

/// `With` with a caller-supplied `Resolver` for rows whose digest convention is
/// owned by the generator instead of `Hosted::Digest::Tree`.
pub fn With_Resolver(
	Certificate: &Certificate,

	Root: &Path,

	Resolver: &dyn Resolver,
) -> Vec<Problem> {
	let Regen = Regen_Of(Certificate);

	let mut Problems: Vec<Problem> = Vec::new();

	let mut Tasks: Vec<Task<'_>> = Vec::new();

	Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Problems);

	let Results = crate::Execution::Parallel::Parallel_Map(
		&Tasks,
		crate::Execution::Worker::Derivation_Workers(),
		|_, Task| Verify_Task(*Task, Certificate, Root, Regen, Resolver),
	);

	Problems.extend(Results.into_iter().flatten());

	Problems.sort();

	Problems.dedup();

	Problems
}

/// `With_Resolver` over one session's memoized certificate-row resolver.
pub fn With_Session<'a, R: Resolver>(
	Certificate: &Certificate,

	Root: &Path,

	Session: &Session::Struct<'a, R>,
) -> Vec<Problem> {
	let Adapter = Session::Session_Resolver(Session);

	With_Resolver(Certificate, Root, &Adapter)
}

/// Verify freshness for many certificates in input order.
pub fn Batch(Certificates: &[&Certificate], Root: &Path) -> Vec<Vec<Problem>> {
	let Regens: Vec<&str> =
		Certificates.iter().map(|Each| Regen_Of(Each)).collect();

	let mut Per_Cert_Tasks: Vec<Vec<Task<'_>>> = Vec::new();

	let mut Problems: Vec<Vec<Problem>> = Vec::new();

	for (Certificate, Regen) in Certificates.iter().zip(Regens.iter()) {
		let mut Tasks: Vec<Task<'_>> = Vec::new();

		let mut Static: Vec<Problem> = Vec::new();

		Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Static);

		Per_Cert_Tasks.push(Tasks);

		Problems.push(Static);
	}

	// Verify every certificate's rows in one bounded pass instead of one
	// worker team per certificate; results are regrouped per certificate in
	// input order and sorted/deduplicated exactly like With_Resolver.
	let Flat: Vec<(usize, Task<'_>)> = Per_Cert_Tasks
		.iter()
		.enumerate()
		.flat_map(|(Index, Tasks)| Tasks.iter().map(move |Task| (Index, *Task)))
		.collect();

	let Resolver = Current_Only;

	let Results = crate::Execution::Parallel::Parallel_Map(
		&Flat,
		crate::Execution::Worker::Derivation_Workers(),
		|_, (Index, Task)| {
			(*Index, Verify_Task(*Task, Certificates[*Index], Root, Regens[*Index], &Resolver))
		},
	);

	for (Index, Found) in Results {
		if let Some(Found) = Found {
			Problems[Index].push(Found);
		}
	}

	for Each in &mut Problems {
		Each.sort();

		Each.dedup();
	}

	Problems
}

/// Read, structurally verify and freshness-check one checked-in certificate.
///
/// # Errors
///
/// Returns a message when the certificate file is missing or malformed.
pub fn Artifact(Root: &Path, Relative: &str) -> Result<Vec<Problem>, String> {
	let Certificate = crate::Certificate::Read(Root, Relative)?;

	let mut Problems = crate::Certificate::Verify(&Certificate);

	Problems.extend(Fn(&Certificate, Root));

	Problems.sort();

	Problems.dedup();

	Ok(Problems)
}

/// Read, structurally verify and freshness-check many checked-in certificates
/// in parallel; results keep the input order.
pub fn Artifact_Batch(
	Root: &Path,

	Relatives: &[&str],
) -> Vec<Result<Vec<Problem>, String>> {
	let Items: Vec<String> =
		Relatives.iter().map(|Each| (*Each).to_string()).collect();

	// Read and structurally verify every certificate concurrently, then verify
	// all readable certificates' digest rows in one bounded worker pass
	// instead of spawning a nested worker team per certificate.
	let Loaded: Vec<Result<(Certificate, Vec<Problem>), String>> =
		crate::Execution::Parallel::Parallel_Map(
			&Items,
			crate::Execution::Worker::Derivation_Workers(),
			|_, Relative| {
				let Certificate = crate::Certificate::Read(Root, Relative)?;

				let Problems = crate::Certificate::Verify(&Certificate);

				Ok((Certificate, Problems))
			},
		);

	let mut Certificates: Vec<Option<Certificate>> =
		Vec::with_capacity(Loaded.len());

	let mut Problems: Vec<Vec<Problem>> = Vec::with_capacity(Loaded.len());

	let mut Failed: Vec<Option<String>> = Vec::with_capacity(Loaded.len());

	for Each in Loaded {
		match Each {
			Ok((Certificate, Structural)) => {
				Certificates.push(Some(Certificate));

				Problems.push(Structural);

				Failed.push(None);
			},

			Err(Why) => {
				Certificates.push(None);

				Problems.push(Vec::new());

				Failed.push(Some(Why));
			},
		}
	}

	let Regens: Vec<Option<String>> = Certificates
		.iter()
		.map(|Each| {
			Each.as_ref().map(|Certificate| Regen_Of(Certificate).to_string())
		})
		.collect();

	let Fresh: Vec<(usize, Option<Problem>)> = {
		let mut Per_Cert_Tasks: Vec<Vec<Task<'_>>> = Vec::new();

		let mut Cert_Index: Vec<usize> = Vec::new();

		for (Index, Certificate) in Certificates.iter().enumerate() {
			let Some(Certificate) = Certificate else {
				continue;
			};

			let Regen = Regens[Index].as_deref().unwrap_or("");

			let mut Tasks: Vec<Task<'_>> = Vec::new();

			let mut Static: Vec<Problem> = Vec::new();

			Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Static);

			Problems[Index].extend(Static);

			Per_Cert_Tasks.push(Tasks);

			Cert_Index.push(Index);
		}

		let Flat: Vec<(usize, Task<'_>)> = Per_Cert_Tasks
			.iter()
			.zip(Cert_Index.iter())
			.flat_map(|(Tasks, Index)| {
				Tasks.iter().map(move |Task| (*Index, *Task))
			})
			.collect();

		let Resolver = Current_Only;

		crate::Execution::Parallel::Parallel_Map(
			&Flat,
			crate::Execution::Worker::Derivation_Workers(),
			|_, (Index, Task)| {
				let Regen = Regens[*Index].as_deref().unwrap_or("");

				let Certificate = match &Certificates[*Index] {
					Some(Certificate) => Certificate,

					None => return (*Index, None),
				};

				(*Index, Verify_Task(*Task, Certificate, Root, Regen, &Resolver))
			},
		)
	};

	for (Index, Found) in Fresh {
		if let Some(Found) = Found {
			Problems[Index].push(Found);
		}
	}

	let mut Out: Vec<Result<Vec<Problem>, String>> =
		Vec::with_capacity(Problems.len());

	let mut Problem_Iter = Problems.into_iter();

	for Why in Failed {
		let mut Each = Problem_Iter.next().unwrap_or_default();

		match Why {
			Some(Why) => Out.push(Err(Why)),

			None => {
				Each.sort();

				Each.dedup();

				Out.push(Ok(Each));
			},
		}
	}

	Out
}
