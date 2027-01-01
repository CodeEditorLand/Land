//! # Hosted::Test::Transaction: multi-file atomic transaction primitive
//!
//! ## Contract
//!
//! - `Commit_Replaces_All_Targets_And_Skips_Unchanged`: one batch commits
//!   changed existing/new targets, skips identical bytes, creates missing
//!   parents and leaves no transaction siblings behind.
//! - `Commit_Rolls_Back_When_Rename_Fails`: an injected failure after some
//!   renames restores every existing target and removes newly created targets.
//! - `Commit_Rolls_Back_On_Staging_Failure`: a target whose parent cannot be
//!   created leaves every other queued target untouched.
//! - `Recover_Rolls_Back_Prepared_Journal_And_Finalizes_Committed`: crash
//!   recovery restores an uncommitted journal, finalizes a committed journal
//!   and removes orphan transaction files.
//! - `Stage_Rejects_Duplicate_Targets` and `Durable_Commit_Succeeds`.
//! - `MUST` write only under a unique OS temp directory and remove it.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::{Path, PathBuf};

use Hosted::File::Transaction::{
	Entry_State,
	Is_Leftover_Name,
	Journal_Schema,
	Options,
	Recover,
	State,
	Transaction as Batch,
};

fn Scratch(Name: &str) -> PathBuf {

	TestSupport::Scratch::Dir::Fn("hosted-transaction", Name)
}

fn Clean(Root: &Path) { TestSupport::Scratch::Clean::Fn(Root); }

fn Read(At: &Path) -> String {

	std::fs::read_to_string(At).expect("read target")
}

fn Leftovers(Root: &Path) -> Vec<PathBuf> {

	Hosted::Walk::FilesAnySkipping::Fn(Root, &[], &[])
		.into_iter()
		.filter(|Each| {
			Each.file_name()
				.map(|Name| Is_Leftover_Name(&Name.to_string_lossy()))
				.unwrap_or(false)
		})
		.collect()
}

#[test]
fn Commit_Replaces_All_Targets_And_Skips_Unchanged() {

	let Root = Scratch("commit");

	let A = Root.join("a.txt");

	let B = Root.join("b.txt");

	let C = Root.join("nested").join("c.txt");

	std::fs::write(&A, "old-a").expect("write a");

	std::fs::write(&B, "same-b").expect("write b");

	let mut Batch = Batch::New();

	Batch.Stage_Text(A.as_path(), "new-a").expect("stage a");

	Batch.Stage_Text(B.as_path(), "same-b").expect("stage b");

	Batch.Stage_Text(C.as_path(), "new-c").expect("stage c");

	let Report = Batch.Commit().expect("commit");

	assert_eq!(Report.State, State::Committed);

	assert_eq!(Report.Entries.len(), 3);

	assert_eq!(Report.Entries[0].State, Entry_State::Committed);

	assert_eq!(Report.Entries[1].State, Entry_State::Unchanged);

	assert_eq!(Report.Entries[2].State, Entry_State::Committed);

	assert_eq!(Report.Committed(), 2);

	assert_eq!(Report.Unchanged(), 1);

	assert_eq!(Read(&A), "new-a");

	assert_eq!(Read(&B), "same-b");

	assert_eq!(Read(&C), "new-c");

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	let Journal = Report.Journal.expect("journal path recorded");

	assert!(!Journal.exists());

	Clean(&Root);
}

#[test]
fn Commit_Rolls_Back_When_Rename_Fails() {

	let Root = Scratch("rollback");

	let Targets: Vec<PathBuf> = ["a.txt", "b.txt", "c.txt"]
		.iter()
		.map(|Name| Root.join(Name))
		.collect();

	for (Index, At) in Targets.iter().enumerate() {
		std::fs::write(At, format!("old-{Index}")).expect("write old");
	}

	let mut Options = Options::New();

	Options.Fail_After = Some(2);

	let mut Batch = Batch::With_Options(Options);

	for (Index, At) in Targets.iter().enumerate() {
		Batch.Stage_Text(At.as_path(), &format!("new-{Index}")).expect("stage");
	}

	let Failure = Batch.Commit().expect_err("injected failure");

	assert_eq!(Failure.Report.State, State::Rolled_Back);

	assert_eq!(Failure.Report.Rolled_Back(), 3);

	assert!(Failure.Message.contains("simulated commit failure"));

	for (Index, At) in Targets.iter().enumerate() {
		assert_eq!(Read(At), format!("old-{Index}"));
	}

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	if let Some(Journal) = Failure.Report.Journal {
		assert!(!Journal.exists(), "rolled-back journal must be removed");
	}

	Clean(&Root);
}

#[test]
fn Commit_Rolls_Back_New_Targets_On_Failure() {

	let Root = Scratch("new-target");

	let A = Root.join("a.txt");

	let B = Root.join("b.txt");

	let C = Root.join("c.txt");

	std::fs::write(&A, "old-a").expect("write a");

	std::fs::write(&C, "old-c").expect("write c");

	let mut Options = Options::New();

	Options.Fail_After = Some(2);

	let mut Batch = Batch::With_Options(Options);

	Batch.Stage_Text(A.as_path(), "new-a").expect("stage a");

	Batch.Stage_Text(B.as_path(), "new-b").expect("stage b");

	Batch.Stage_Text(C.as_path(), "new-c").expect("stage c");

	let Failure = Batch.Commit().expect_err("injected failure");

	assert_eq!(Failure.Report.State, State::Rolled_Back);

	assert_eq!(Failure.Report.Rolled_Back(), 3);

	assert_eq!(Read(&A), "old-a");

	assert!(!B.exists(), "newly created target must be removed on rollback");

	assert_eq!(Read(&C), "old-c");

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	Clean(&Root);
}

#[test]
fn Commit_Rolls_Back_On_Staging_Failure() {

	let Root = Scratch("staging-failure");

	let Good = Root.join("good.txt");

	let Blocker = Root.join("blocker");

	let Impossible = Blocker.join("child.txt");

	std::fs::write(&Good, "old-good").expect("write good");

	std::fs::write(&Blocker, "not a directory").expect("write blocker");

	let mut Batch = Batch::New();

	Batch.Stage_Text(Good.as_path(), "new-good").expect("stage good");

	Batch.Stage_Text(Impossible.as_path(), "never").expect("stage impossible");

	let Failure = Batch.Commit().expect_err("staging must fail");

	assert_eq!(Failure.Report.State, State::Rolled_Back);

	assert_eq!(Read(&Good), "old-good");

	assert!(!Impossible.exists());

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	Clean(&Root);
}

#[test]
fn Stage_Rejects_Duplicate_Targets() {

	let Root = Scratch("duplicate");

	let At = Root.join("a.txt");

	let mut Batch = Batch::New();

	Batch.Stage_Text(At.as_path(), "one").expect("first stage");

	assert!(Batch.Stage_Text(At.as_path(), "two").is_err());

	Clean(&Root);
}

#[test]
fn Durable_Commit_Succeeds() {

	let Root = Scratch("durable");

	let At = Root.join("a.txt");

	std::fs::write(&At, "old").expect("write");

	let mut Batch = Batch::With_Options(Options::New().With_Durable(true));

	Batch.Stage_Text(At.as_path(), "durable-new").expect("stage");

	let Report = Batch.Commit().expect("durable commit");

	assert_eq!(Report.State, State::Committed);

	assert_eq!(Read(&At), "durable-new");

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	Clean(&Root);
}

#[test]
fn Recover_Rolls_Back_Prepared_Journal_And_Finalizes_Committed() {

	let Root = Scratch("recover");

	// Uncommitted transaction: target holds new bytes, backup holds old bytes,
	// journal exists but the commit marker does not.
	let Prepared_ID = "999-1";

	let A = Root.join("a.txt");

	let A_Temp =
		Root.join(format!(".a.txt.land-transaction-{Prepared_ID}.tmp"));

	let A_Backup =
		Root.join(format!(".a.txt.land-transaction-{Prepared_ID}.bak"));

	let Prepared_Journal =
		Root.join(format!(".land-transaction-{Prepared_ID}.journal"));

	std::fs::write(&A, "new-a").expect("write new a");

	std::fs::write(&A_Temp, "staged-a").expect("write temp a");

	std::fs::write(&A_Backup, "old-a").expect("write backup a");

	let Prepared = serde_json::json!({
		"Entries": [{
			"Backup": A_Backup.to_string_lossy(),
			"Existed": true,
			"Target": A.to_string_lossy(),
			"Temp": A_Temp.to_string_lossy()
		}],
		"ID": Prepared_ID,
		"Schema": Journal_Schema
	});

	std::fs::write(
		&Prepared_Journal,

		serde_json::to_vec(&Prepared).expect("journal json"),
	)
	.expect("write prepared journal");

	// Committed transaction: marker exists, so recovery keeps new bytes and
	// only cleans the backup/journal/marker.
	let Committed_ID = "999-2";

	let B = Root.join("b.txt");

	let B_Temp =
		Root.join(format!(".b.txt.land-transaction-{Committed_ID}.tmp"));

	let B_Backup =
		Root.join(format!(".b.txt.land-transaction-{Committed_ID}.bak"));

	let Committed_Journal =
		Root.join(format!(".land-transaction-{Committed_ID}.journal"));

	let Committed_Marker =
		Root.join(format!(".land-transaction-{Committed_ID}.committed"));

	std::fs::write(&B, "new-b").expect("write new b");

	std::fs::write(&B_Backup, "old-b").expect("write backup b");

	std::fs::write(&Committed_Marker, "committed\n").expect("write marker");

	let Committed = serde_json::json!({
		"Entries": [{
			"Backup": B_Backup.to_string_lossy(),
			"Existed": true,
			"Target": B.to_string_lossy(),
			"Temp": B_Temp.to_string_lossy()
		}],
		"ID": Committed_ID,
		"Schema": Journal_Schema
	});

	std::fs::write(
		&Committed_Journal,

		serde_json::to_vec(&Committed).expect("journal json"),
	)
	.expect("write committed journal");

	// Orphan protocol files with no journal at all.
	let Orphan_Temp = Root.join(".orphan.land-transaction-orphan.tmp");

	let Orphan_Backup = Root.join(".orphan.land-transaction-orphan.bak");

	let Orphan_Marker = Root.join(".land-transaction-orphan.committed");

	for At in [&Orphan_Temp, &Orphan_Backup, &Orphan_Marker] {
		std::fs::write(At, "orphan").expect("write orphan");
	}

	let Report = Recover(&Root);

	assert_eq!(Report.Journals, 2);

	assert_eq!(Report.Rolled_Back, 1);

	assert_eq!(Report.Finalized, 1);

	assert_eq!(Report.Removed_Leftovers, 3);

	assert!(Report.Problems.is_empty(), "{:?}", Report.Problems);

	assert_eq!(Read(&A), "old-a");

	assert!(!A_Temp.exists());

	assert!(!A_Backup.exists());

	assert!(!Prepared_Journal.exists());

	assert_eq!(Read(&B), "new-b");

	assert!(!B_Temp.exists());

	assert!(!B_Backup.exists());

	assert!(!Committed_Journal.exists());

	assert!(!Committed_Marker.exists());

	assert!(Leftovers(&Root).is_empty(), "{:?}", Leftovers(&Root));

	Clean(&Root);
}
