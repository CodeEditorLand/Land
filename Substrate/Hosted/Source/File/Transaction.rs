//! # Hosted::File::Writes::Transaction: all-or-nothing multi-file atomic write batch
//!
//! ## Contract
//!
//! - `Transaction::New()` / `With_Options(Options)` builds a batch; `Stage(At,
//!   Bytes)` or `Stage_Text(At, Text)` queues one target file and rejects
//!   duplicate or nameless targets.
//! - `Commit(self) -> Result<Report, Failure>`: classifies each queued target
//!   (identical bytes are `Unchanged`, compared in bounded chunks through
//!   `Hosted::File::Writes::Same`), stages every changed target to a unique sibling
//!   temporary file, writes a `Prepared` journal, renames the temporaries over
//!   their targets in staging order, and only after every rename succeeds
//!   creates the `.committed` marker (the atomic commit point). Existing
//!   targets are first moved to sibling `.bak` files so a failed or interrupted
//!   commit can restore them.
//! - Rollback: a staging, journal, rename or marker failure restores every
//!   already-replaced target from its backup, removes newly created targets and
//!   staged temporaries, and returns `Failure { Message, Report }` with
//!   `Report.State == Rolled_Back`. On a successful rollback the journal is
//!   removed; when rollback itself cannot finish, the journal stays for
//!   `Recover`.
//! - `Recover(Directory) -> Recovery_Report`: scans `Directory` recursively. A
//!   journal with a `.committed` marker finalizes cleanup (removes backups,
//!   temporaries, marker and journal). A journal without the marker rolls the
//!   transaction back (restores backups, removes newly created targets and
//!   temporaries, removes the journal). Orphan transaction temporaries,
//!   backups, markers and journals are removed last; an unparseable journal is
//!   reported and its referenced files are left untouched.
//! - `Options::Durable` (default `false`): fsync each staged temporary, the
//!   journal, the marker and (on Unix) the parent directory after renames and
//!   cleanup. `Options::Journal` overrides the default journal location
//!   (`<first changed target's parent>/.land-transaction-<id>.journal`).
//! - `Options::Fail_After` is a deterministic fault-injection hook: the commit
//!   fails before renaming entry `N` (0-based) so tests can exercise rollback
//!   without relying on permission errors.
//! - `MUST` not follow or replace symbolic-link targets; targets must be
//!   regular files or absent.
//!
//! ## Limits
//!
//! - Atomicity is journaled, not filesystem-transactional: there is a short
//!   window during renames where a crash leaves a `Prepared` journal and a mix
//!   of old and new targets. `Recover` must run before readers trust the tree
//!   again; until then `State.json`-style last-entry markers still let a reader
//!   prefer the previous state.
//! - Rollback restores previous bytes from `.bak` files, not previous metadata
//!   (permissions, timestamps, alternate data streams).
//! - An unreadable existing target is treated as changed (`File::Writes::Same` answers
//!   `false`); the subsequent staging, backup or rename reports any write
//!   failure.
//! - `Durable` fsyncs files and (on Unix) parent directories; Windows has no
//!   portable directory fsync, so the directory entry is only as durable as the
//!   filesystem's rename semantics there.
//! - No cross-process lock: two transactions touching the same target must be
//!   serialized by the caller.

use std::{
	fs::OpenOptions,
	io::Write,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::BBTreeSet;
use serde::{Deserialize, Serialize};

/// Journal schema tag for one file transaction.
pub const Journal_Schema: &str = "land.file-transaction/1";

/// Substring carried by every transaction-owned sibling file.
pub const Marker: &str = ".land-transaction-";

/// Options controlling durability, journal placement and fault injection.
#[derive(Clone, Debug, Default)]
pub struct Options {
	/// Fsync staged temporaries, journal, marker and (Unix) parent
	/// directories.
	pub Durable: bool,

	/// Explicit journal path; default is beside the first changed target.
	pub Journal: Option<PathBuf>,

	/// Test hook: fail before renaming entry `N` (0-based).
	pub Fail_After: Option<usize>,
}

impl Options {
	/// Default options: not durable, default journal, no injected failure.
	pub fn New() -> Self { Self::default() }

	/// Enable or disable fsync durability.
	pub fn With_Durable(mut self, Durable: bool) -> Self {
		self.Durable = Durable;

		self
	}

	/// Place the journal at an explicit path.
	pub fn With_Journal(mut self, Journal: impl Into<PathBuf>) -> Self {
		self.Journal = Some(Journal.into());

		self
	}
}

/// Final state of one committed/rolled-back transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
	/// Every changed target now holds the staged bytes.
	Committed,

	/// No target holds staged bytes; previous targets were restored.
	Rolled_Back,

	/// Every staged target already matched the bytes on disk.
	Nothing_To_Do,
}

/// State of one staged target in the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry_State {
	/// Target was replaced (or created) with the staged bytes.
	Committed,

	/// Existing target bytes already equaled the staged bytes.
	Unchanged,

	/// Target was left at (or restored to) its previous state.
	Rolled_Back,

	/// Target could not be read or written.
	Failed,
}

/// One target's result row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry_Report {
	/// Absolute target path.
	pub Path: PathBuf,

	/// What happened to this target.
	pub State: Entry_State,

	/// Staged byte length.
	pub Bytes: u64,
}

/// Structured result of `Commit` or `Rollback`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	/// Transaction id used in sibling file names.
	pub ID: String,

	/// Final transaction state.
	pub State: State,

	/// One row per staged target, in staging order.
	pub Entries: Vec<Entry_Report>,

	/// Journal path when one was written.
	pub Journal: Option<PathBuf>,

	/// Non-fatal cleanup problems (for example a leftover backup that
	/// `Recover` can remove later).
	pub Problems: Vec<String>,
}

impl Report {
	/// Number of targets replaced or created.
	pub fn Committed(&self) -> usize {
		self.Entries
			.iter()
			.filter(|Each| Each.State == Entry_State::Committed)
			.count()
	}

	/// Number of targets whose bytes already matched.
	pub fn Unchanged(&self) -> usize {
		self.Entries
			.iter()
			.filter(|Each| Each.State == Entry_State::Unchanged)
			.count()
	}

	/// Number of changed targets restored to their previous state.
	pub fn Rolled_Back(&self) -> usize {
		self.Entries
			.iter()
			.filter(|Each| Each.State == Entry_State::Rolled_Back)
			.count()
	}
}

/// A failed commit/rollback with its structured report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
	/// Human-readable cause naming the failing path or operation.
	pub Message: String,

	/// Structured per-target state at the failure.
	pub Report: Report,
}

impl std::fmt::Display for Failure {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Message)
	}
}

impl std::error::Error for Failure {}

/// Structured result of `Recover`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recovery_Report {
	/// Number of journals found and processed.
	pub Journals: usize,

	/// Number of uncommitted transactions rolled back.
	pub Rolled_Back: usize,

	/// Number of committed transactions whose leftovers were cleaned.
	pub Finalized: usize,

	/// Number of orphan transaction files removed.
	pub Removed_Leftovers: usize,

	/// Problems that prevented cleanup; the affected journal is retained.
	pub Problems: Vec<String>,
}

#[derive(Clone, Debug)]
struct Pending {
	Target: PathBuf,

	Bytes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Journal_Entry {
	Target: String,

	Temp: String,

	Backup: String,

	Existed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Journal {
	Schema: String,

	ID: String,

	Entries: Vec<Journal_Entry>,
}

static NEXT: AtomicU64 = AtomicU64::new(0);

/// One queued target's independent classification outcome.
enum Classified_Target {
	Unchanged,

	Changed,

	Fail(String),
}

/// One queued multi-file write batch.
#[derive(Clone, Debug)]
pub struct Transaction {
	ID: String,

	Options: Options,

	Entries: Vec<Pending>,
}

impl Transaction {
	/// New batch with default options.
	pub fn New() -> Self { Self::With_Options(Options::New()) }

	/// New batch with explicit options.
	pub fn With_Options(Options: Options) -> Self {
		let ID = format!(
			"{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		);

		Transaction { ID, Options, Entries: Vec::new() }
	}

	/// Transaction id used in sibling temporary/backup/journal names.
	pub fn ID(&self) -> &str { &self.ID }

	/// Queue one target and its new bytes. Rejects duplicate targets.
	pub fn Stage(
		&mut self,

		Target: impl Into<PathBuf>,

		Bytes: impl Into<Vec<u8>>,
	) -> Result<(), String> {
		let Target = Absolute(&Target.into())?;

		if Target.file_name().is_none() {
			return Err(format!(
				"transaction target {} has no file name",
				Target.display()
			));
		}

		if self.Entries.iter().any(|Each| Each.Target == Target) {
			return Err(format!(
				"transaction target {} is staged more than once",
				Target.display()
			));
		}

		self.Entries.push(Pending { Target, Bytes: Bytes.into() });

		Ok(())
	}

	/// Queue one UTF-8 target.
	pub fn Stage_Text(
		&mut self,

		Target: impl Into<PathBuf>,

		Text: &str,
	) -> Result<(), String> {
		self.Stage(Target, Text.as_bytes().to_vec())
	}

	/// Stage changed targets, rename them into place and mark the transaction
	/// committed; rollback on any failure.
	pub fn Commit(self) -> Result<Report, Failure> {
		let ID = self.ID.clone();

		let Durable = self.Options.Durable;

		let mut Reports: Vec<Option<Entry_Report>> = self
			.Entries
			.iter()
			.map(|Each| {
				Some(Entry_Report {
					Path: Each.Target.clone(),
					State: Entry_State::Unchanged,
					Bytes: Each.Bytes.len() as u64,
				})
			})
			.collect();

		let mut Changed: Vec<usize> = Vec::new();

		// Classify every target independently (symlink/regular-file check plus
		// bounded-chunk File::Writes::Same byte compare); run concurrently on the
		// shared Hosted Rayon pool (wasm sequential) and fold in staging order
		// below so the first failing target and the Changed list match the
		// sequential pass.
		let Classify = |Each: &Pending| -> Classified_Target {
			match std::fs::symlink_metadata(&Each.Target) {
				Ok(Meta) => {
					if Meta.file_type().is_symlink() {
						return Classified_Target::Fail(format!(
							"{}: refusing to replace a symbolic link",
							Each.Target.display()
						));
					}

					if !Meta.is_file() {
						return Classified_Target::Fail(format!(
							"{}: target is not a regular file",
							Each.Target.display()
						));
					}

					if crate::File::Writes::Same::Fn(&Each.Target, &Each.Bytes) {
						Classified_Target::Unchanged
					} else {
						Classified_Target::Changed
					}
				},

				Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
					Classified_Target::Changed
				},

				Err(Why) => {
					Classified_Target::Fail(format!(
						"{}: {Why}",
						Each.Target.display()
					))
				},
			}
		};

		#[cfg(not(target_family = "wasm"))]
		let Classified: Vec<Classified_Target> =
			crate::Execution::Rayon::Map(&self.Entries, |Each| Classify(Each));

		#[cfg(target_family = "wasm")]
		let Classified: Vec<Classified_Target> =
			self.Entries.iter().map(|Each| Classify(Each)).collect();

		for (Index, Outcome) in Classified.into_iter().enumerate() {
			match Outcome {
				Classified_Target::Unchanged => {},

				Classified_Target::Changed => Changed.push(Index),

				Classified_Target::Fail(Message) => {
					Changed.push(Index);

					return Err(Failure {
						Message,
						Report: Fail_Report(
							ID,
							&mut Reports,
							&Changed,
							Entry_State::Failed,
							None,
							Vec::new(),
						),
					});
				},
			}
		}

		if Changed.is_empty() {
			return Ok(Report {
				ID,
				State: State::Nothing_To_Do,
				Entries: Reports.into_iter().flatten().collect(),
				Journal: None,
				Problems: Vec::new(),
			});
		}

		let mut Journal_Entries: Vec<Journal_Entry> = Vec::new();

		let mut Staged: Vec<PathBuf> = Vec::new();

		let mut Staging_Failure: Option<String> = None;

		for &Index in &Changed {
			let Pending = &self.Entries[Index];

			let Temp = Temp_Path(&Pending.Target, &ID);

			let Backup = Backup_Path(&Pending.Target, &ID);

			if let Err(Why) =
				Stage_Temp(&Pending.Target, &Temp, &Pending.Bytes, Durable)
			{
				Staging_Failure = Some(Why);

				break;
			}

			Staged.push(Temp.clone());

			Journal_Entries.push(Journal_Entry {
				Target: Pending.Target.to_string_lossy().into_owned(),
				Temp: Temp.to_string_lossy().into_owned(),
				Backup: Backup.to_string_lossy().into_owned(),
				Existed: true,
			});
		}

		if let Some(Message) = Staging_Failure {
			for Temp in &Staged {
				let _ = std::fs::remove_file(Temp);
			}

			return Err(Failure {
				Message,
				Report: Fail_Report(
					ID,
					&mut Reports,
					&Changed,
					Entry_State::Rolled_Back,
					None,
					Vec::new(),
				),
			});
		}

		// Record which targets existed before any rename; a missing target has
		// no backup to restore and is removed on rollback.
		for (Slot, &Index) in Journal_Entries.iter_mut().zip(Changed.iter()) {
			Slot.Existed = self.Entries[Index].Target.exists();
		}

		let Journal_Path = match &self.Options.Journal {
			Some(Explicit) => {
				match Absolute(Explicit) {
					Ok(Path) => Path,

					Err(Why) => {
						Cleanup_Staged(&Staged);

						return Err(Failure {
							Message: Why,
							Report: Fail_Report(
								ID,
								&mut Reports,
								&Changed,
								Entry_State::Rolled_Back,
								None,
								Vec::new(),
							),
						});
					},
				}
			},

			None => {
				let First = &self.Entries[Changed[0]].Target;

				let Parent = First
					.parent()
					.map(Path::to_path_buf)
					.unwrap_or_else(|| PathBuf::from("."));

				Parent.join(format!("{Marker}{ID}.journal"))
			},
		};

		let Journal_Record = Journal {
			Schema: Journal_Schema.to_string(),

			ID: ID.clone(),

			Entries: Journal_Entries.clone(),
		};

		if let Err(Why) = Write_Journal(&Journal_Path, &Journal_Record, Durable)
		{
			Cleanup_Staged(&Staged);

			return Err(Failure {
				Message: Why,
				Report: Fail_Report(
					ID,
					&mut Reports,
					&Changed,
					Entry_State::Rolled_Back,
					None,
					Vec::new(),
				),
			});
		}

		let Marker_Path = Marker_Path_Of(&Journal_Path);

		let mut Failure_Message: Option<String> = None;

		for (Position, Entry) in Journal_Entries.iter().enumerate() {
			if let Some(Limit) = self.Options.Fail_After {
				if Position >= Limit {
					Failure_Message = Some(format!(
						"simulated commit failure before renaming entry {Position} \
						 of {}",
						Journal_Entries.len()
					));

					break;
				}
			}

			let Target = Path::new(&Entry.Target);

			let Temp = Path::new(&Entry.Temp);

			let Backup = Path::new(&Entry.Backup);

			if Entry.Existed {
				if let Err(Why) = std::fs::rename(Target, Backup) {
					Failure_Message = Some(format!(
						"{}: move existing target to backup: {Why}",
						Target.display()
					));

					break;
				}
			}

			if let Err(Why) = std::fs::rename(Temp, Target) {
				let mut Detail =
					format!("{}: replace target: {Why}", Target.display());

				if Entry.Existed {
					if let Err(Restore) = std::fs::rename(Backup, Target) {
						Detail
							.push_str(&format!("; restore backup: {Restore}"));
					}
				}

				Failure_Message = Some(Detail);

				break;
			}

			if Durable {
				Sync_Parent(Target);
			}
		}

		if let Some(Message) = Failure_Message {
			let mut Problems: Vec<String> = Vec::new();

			Rollback_Entries(&Journal_Entries, &mut Problems);

			if Problems.is_empty() {
				let _ = std::fs::remove_file(&Journal_Path);

				let _ = std::fs::remove_file(&Marker_Path);
			}

			return Err(Failure {
				Message,
				Report: Fail_Report(
					ID,
					&mut Reports,
					&Changed,
					Entry_State::Rolled_Back,
					Some(Journal_Path),
					Problems,
				),
			});
		}

		if let Err(Why) = Create_Marker(&Marker_Path, Durable) {
			let mut Problems: Vec<String> = Vec::new();

			Rollback_Entries(&Journal_Entries, &mut Problems);

			if Problems.is_empty() {
				let _ = std::fs::remove_file(&Journal_Path);
			}

			return Err(Failure {
				Message: format!(
					"commit marker {}: {Why}",
					Marker_Path.display()
				),
				Report: Fail_Report(
					ID,
					&mut Reports,
					&Changed,
					Entry_State::Rolled_Back,
					Some(Journal_Path),
					Problems,
				),
			});
		}

		let mut Problems: Vec<String> = Vec::new();

		for Entry in &Journal_Entries {
			if Entry.Existed {
				let Backup = Path::new(&Entry.Backup);

				if Backup.exists() {
					if let Err(Why) = std::fs::remove_file(Backup) {
						Problems.push(format!(
							"remove backup {}: {Why}",
							Backup.display()
						));
					}
				}
			}
		}

		if let Err(Why) = std::fs::remove_file(&Journal_Path) {
			if Why.kind() != std::io::ErrorKind::NotFound {
				Problems.push(format!(
					"remove journal {}: {Why}",
					Journal_Path.display()
				));
			}
		}

		if let Err(Why) = std::fs::remove_file(&Marker_Path) {
			if Why.kind() != std::io::ErrorKind::NotFound {
				Problems.push(format!(
					"remove commit marker {}: {Why}",
					Marker_Path.display()
				));
			}
		}

		for &Index in &Changed {
			if let Some(Entry) = Reports[Index].as_mut() {
				Entry.State = Entry_State::Committed;
			}
		}

		Ok(Report {
			ID,
			State: State::Committed,
			Entries: Reports.into_iter().flatten().collect(),
			Journal: Some(Journal_Path),
			Problems,
		})
	}
}

impl Default for Transaction {
	fn default() -> Self { Self::New() }
}

fn Cleanup_Staged(Staged: &[PathBuf]) {
	for Temp in Staged {
		let _ = std::fs::remove_file(Temp);
	}
}

fn Rolled_Report(
	Reports: &mut [Option<Entry_Report>],

	Changed: &[usize],
) -> Vec<Entry_Report> {
	for Index in Changed {
		if let Some(Entry) = Reports[*Index].as_mut() {
			Entry.State = Entry_State::Rolled_Back;
		}
	}

	Reports.iter_mut().filter_map(Option::take).collect::<Vec<_>>()
}

fn Fail_Report(
	ID: String,

	Reports: &mut [Option<Entry_Report>],

	Changed: &[usize],

	State_Of_Changed: Entry_State,

	Journal: Option<PathBuf>,

	Problems: Vec<String>,
) -> Report {
	for Index in Changed {
		if let Some(Entry) = Reports[*Index].as_mut() {
			Entry.State = State_Of_Changed;
		}
	}

	Report {
		ID,

		State: State::Rolled_Back,

		Entries: Reports
			.iter_mut()
			.filter_map(Option::take)
			.collect::<Vec<_>>(),

		Journal,

		Problems,
	}
}

fn Absolute(Path: &Path) -> Result<PathBuf, String> {
	if Path.is_absolute() {
		return Ok(Path.to_path_buf());
	}

	std::env::current_dir()
		.map(|Current| Current.join(Path))
		.map_err(|Why| format!("resolve {}: {Why}", Path.display()))
}

fn Name_Of(Path: &Path) -> String {
	Path.file_name()
		.map(|Each| Each.to_string_lossy().into_owned())
		.unwrap_or_else(|| String::from("file"))
}

fn Sibling_Path(Target: &Path, ID: &str, Suffix: &str) -> PathBuf {
	let Name = Name_Of(Target);

	let Parent = Target
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	Parent.join(format!(".{Name}{Marker}{ID}.{Suffix}"))
}

fn Temp_Path(Target: &Path, ID: &str) -> PathBuf {
	Sibling_Path(Target, ID, "tmp")
}

fn Backup_Path(Target: &Path, ID: &str) -> PathBuf {
	Sibling_Path(Target, ID, "bak")
}

fn Marker_Path_Of(Journal: &Path) -> PathBuf {
	let Name = Journal
		.file_name()
		.map(|Each| Each.to_string_lossy().into_owned())
		.unwrap_or_else(|| String::from("transaction.journal"));

	let Stem = Name.strip_suffix(".journal").unwrap_or(&Name);

	let Parent = Journal
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."));

	Parent.join(format!("{Stem}.committed"))
}

/// Whether a file name belongs to the transaction protocol.
pub fn Is_Leftover_Name(Name: &str) -> bool {
	Name.contains(Marker)
		&& (Name.ends_with(".tmp")
			|| Name.ends_with(".bak")
			|| Name.ends_with(".journal")
			|| Name.ends_with(".committed"))
}

fn Stage_Temp(
	Target: &Path,

	Temp: &Path,

	Bytes: &[u8],

	Durable: bool,
) -> Result<(), String> {
	if let Some(Parent) = Target.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("create directory {}: {Why}", Parent.display())
			})?;
		}
	}

	let mut File = OpenOptions::new()
		.write(true)
		.create(true)
		.truncate(true)
		.open(Temp)
		.map_err(|Why| format!("stage {}: {Why}", Temp.display()))?;

	if let Err(Why) = File.write_all(Bytes) {
		let _ = std::fs::remove_file(Temp);

		return Err(format!("stage {}: {Why}", Temp.display()));
	}

	if Durable {
		if let Err(Why) = File.sync_all() {
			let _ = std::fs::remove_file(Temp);

			return Err(format!("sync {}: {Why}", Temp.display()));
		}
	}

	Ok(())
}

fn Write_Journal(
	At: &Path,

	Record: &Journal,

	Durable: bool,
) -> Result<(), String> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("create directory {}: {Why}", Parent.display())
			})?;
		}
	}

	let Bytes = serde_json::to_vec(Record)
		.map_err(|Why| format!("journal {}: {Why}", At.display()))?;

	let Temp = At.with_file_name(format!(
		".{}.{}.tmp",
		Name_Of(At),
		std::process::id()
	));

	let Written = (|| -> Result<(), String> {
		let mut File = OpenOptions::new()
			.write(true)
			.create(true)
			.truncate(true)
			.open(&Temp)
			.map_err(|Why| format!("journal {}: {Why}", Temp.display()))?;

		File.write_all(&Bytes)
			.map_err(|Why| format!("journal {}: {Why}", Temp.display()))?;

		if Durable {
			File.sync_all()
				.map_err(|Why| format!("sync {}: {Why}", Temp.display()))?;
		}

		Ok(())
	})();

	if let Err(Why) = Written {
		let _ = std::fs::remove_file(&Temp);

		return Err(Why);
	}

	if let Err(First) = std::fs::rename(&Temp, At) {
		if let Err(Remove) = std::fs::remove_file(At) {
			if Remove.kind() != std::io::ErrorKind::NotFound {
				let _ = std::fs::remove_file(&Temp);

				return Err(format!(
					"journal {}: rename failed: {First}; remove failed: {Remove}",
					At.display()
				));
			}
		}

		if let Err(Second) = std::fs::rename(&Temp, At) {
			let _ = std::fs::remove_file(&Temp);

			return Err(format!(
				"journal {}: rename failed: {First}; retry: {Second}",
				At.display()
			));
		}
	}

	if Durable {
		Sync_Parent(At);
	}

	Ok(())
}

fn Create_Marker(At: &Path, Durable: bool) -> std::io::Result<()> {
	let mut File = OpenOptions::new().write(true).create_new(true).open(At)?;

	File.write_all(b"committed\n")?;

	if Durable {
		File.sync_all()?;
	}

	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			Sync_Parent(At);
		}
	}

	Ok(())
}

#[cfg(unix)]
fn Sync_Parent(At: &Path) {
	if let Some(Parent) = At.parent() {
		if let Ok(Directory) = std::fs::File::open(Parent) {
			if let Err(Error) = Directory.sync_all() {
				crate::BestEffort_Stderr!(
					"[File] Failed to sync parent directory {}: {}\n",
					Parent.display(),
					Error
				);
			}
		}
	}
}

#[cfg(not(unix))]
fn Sync_Parent(_At: &Path) {}

fn Rollback_Entries(Entries: &[Journal_Entry], Problems: &mut Vec<String>) {
	for Entry in Entries.iter().rev() {
		let Target = Path::new(&Entry.Target);

		let Temp = Path::new(&Entry.Temp);

		let Backup = Path::new(&Entry.Backup);

		if Backup.is_file() {
			if Target.exists() {
				if let Err(Why) = std::fs::remove_file(Target) {
					Problems.push(format!(
						"rollback remove {}: {Why}",
						Target.display()
					));

					continue;
				}
			}

			if let Err(Why) = std::fs::rename(Backup, Target) {
				Problems.push(format!(
					"rollback restore {} from {}: {Why}",
					Target.display(),
					Backup.display()
				));

				continue;
			}
		} else if !Entry.Existed && Target.exists() {
			if let Err(Why) = std::fs::remove_file(Target) {
				Problems.push(format!(
					"rollback remove new target {}: {Why}",
					Target.display()
				));

				continue;
			}
		}

		if Temp.exists() {
			let _ = std::fs::remove_file(Temp);
		}
	}
}

/// Recover crash leftovers below `Directory`: finalize committed transactions,
/// roll back uncommitted journals and remove orphan transaction files.
pub fn Recover(Directory: &Path) -> Recovery_Report {
	let mut Report = Recovery_Report::default();

	let Root = match Absolute(Directory) {
		Ok(Path) => Path,

		Err(Why) => {
			Report.Problems.push(Why);

			return Report;
		},
	};

	if !Root.is_dir() {
		Report.Problems.push(format!(
			"recover root {} is not a directory",
			Root.display()
		));

		return Report;
	}

	let mut Files: Vec<PathBuf> = walkdir::WalkDir::new(&Root)
		.into_iter()
		.filter_map(Result::ok)
		.filter(|Each| Each.file_type().is_file())
		.map(|Each| Each.into_path())
		.collect();

	Files.sort();

	let Journals: Vec<PathBuf> = Files
		.iter()
		.filter(|Each| {
			let Name = Name_Of(Each);

			Name.contains(Marker) && Name.ends_with(".journal")
		})
		.cloned()
		.collect();

	let mut Protected: BBTreeSet<PathBuf> = BBTreeSet::new();

	for Journal_Path in Journals {
		let Handle = match std::fs::File::open(&Journal_Path) {
			Ok(Handle) => Handle,

			Err(Why) => {
				Report
					.Problems
					.push(format!("journal {}: {Why}", Journal_Path.display()));

				continue;
			},
		};

		let Record: Journal =
			match serde_json::from_reader(std::io::BufReader::new(Handle)) {
				Ok(Record) => Record,

				Err(Why) => {
					Report.Problems.push(format!(
						"journal {}: {Why}",
						Journal_Path.display()
					));

					for Each in Files.iter() {
						if Each.parent() == Journal_Path.parent() {
							Protected.insert(Each.clone());
						}
					}

					continue;
				},
			};

		Report.Journals += 1;

		let Marker_Path = Marker_Path_Of(&Journal_Path);

		if Marker_Path.exists() {
			for Entry in &Record.Entries {
				let Backup = Path::new(&Entry.Backup);

				let Temp = Path::new(&Entry.Temp);

				for Each in [Backup, Temp] {
					if Each.is_file() {
						if let Err(Why) = std::fs::remove_file(Each) {
							Report.Problems.push(format!(
								"finalize remove {}: {Why}",
								Each.display()
							));
						}
					}
				}
			}

			for Each in [&Marker_Path, &Journal_Path] {
				if Each.is_file() {
					if let Err(Why) = std::fs::remove_file(Each) {
						Report.Problems.push(format!(
							"finalize remove {}: {Why}",
							Each.display()
						));
					}
				}
			}

			Report.Finalized += 1;
		} else {
			let mut Problems: Vec<String> = Vec::new();

			Rollback_Entries(&Record.Entries, &mut Problems);

			if Problems.is_empty() {
				if let Err(Why) = std::fs::remove_file(&Journal_Path) {
					if Why.kind() != std::io::ErrorKind::NotFound {
						Report.Problems.push(format!(
							"remove journal {}: {Why}",
							Journal_Path.display()
						));
					}
				}

				if Marker_Path.exists() {
					let _ = std::fs::remove_file(&Marker_Path);
				}

				Report.Rolled_Back += 1;
			} else {
				for Problem in Problems {
					Report.Problems.push(Problem);
				}

				for Entry in &Record.Entries {
					Protected.insert(PathBuf::from(&Entry.Target));

					Protected.insert(PathBuf::from(&Entry.Temp));

					Protected.insert(PathBuf::from(&Entry.Backup));
				}

				Protected.insert(Journal_Path.clone());

				Protected.insert(Marker_Path.clone());
			}
		}
	}

	for File in &Files {
		let Name = Name_Of(File);

		if !Is_Leftover_Name(&Name) || Name.ends_with(".journal") {
			continue;
		}

		if Protected.contains(File) || !File.is_file() {
			continue;
		}

		match std::fs::remove_file(File) {
			Ok(()) => Report.Removed_Leftovers += 1,

			Err(Why) => {
				Report
					.Problems
					.push(format!("remove leftover {}: {Why}", File.display()))
			},
		}
	}

	Report
}
