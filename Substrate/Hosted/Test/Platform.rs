//! # Hosted::Test::Platform: runtime platform compatibility gates
//!
//! ## Contract
//!
//! - `Path_Key::{Fn, Same}` MUST collapse junction/symlink aliases, Windows
//!   case and separator spelling, and `.`/`..` for existing and not-yet-created
//!   paths, while never returning a Windows verbatim prefix.
//! - `Retry_Lock::{Fn, Is_Transient, Policy}` MUST retry only transient lock
//!   errors, stop at the attempt bound and return the final error unchanged.
//! - `Replace::{Fn, Write}` MUST create missing parents, replace existing
//!   files, leave no temporary sibling behind and report a blocked parent.
//! - `Release_Directory::{Read, Release, Remove}` MUST close the listing handle
//!   before removal, move a current directory out of the removed tree and
//!   delete nested contents; removing an absent directory is a no-op.
//! - `Resolve_Alias::{Fn, Same}` MUST resolve existing junction/symlink aliases
//!   to one physical path, return a regular Windows path without a verbatim
//!   prefix when safe, and fail for a missing path.
//! - `Process::Is_Alive` MUST report the current process alive and PID `0`
//!   dead; on Unix it MUST map `EPERM` (a live process owned by another user)
//!   and any unknown probe error to alive while `ESRCH` is the dead negative
//!   control and a reaped child reports dead.
//!
//! ## Limits
//!
//! - Uses OS temporary directories only; the current-directory test restores
//!   the original directory before returning.
//! - The Unix permission-denied gate calls the owner's pure
//!   `Process::Unix_Is_Alive_From_Error` mapping with `EPERM` directly because
//!   a test cannot rely on a foreign-user process existing; live/dead checks
//!   use the real `Process::Is_Alive` probe on this process and a reaped child.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{
	fs,
	io,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

use Hosted::Platform::{
	Path_Key,
	Release_Directory,
	Replace,
	Resolve_Alias,
	Retry_Lock,
};

static NEXT:AtomicU64 = AtomicU64::new(0);

/// A unique temporary directory removed when the test finishes.
struct Scratch(PathBuf);

impl Scratch {

	fn New(Name:&str) -> Self {
		let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

		let At = std::env::temp_dir().join(format!(
			"hosted-platform-{Name}-{}-{Unique}",

			std::process::id()
		));

		let _ = fs::remove_dir_all(&At);

		fs::create_dir_all(&At).expect("create scratch directory");

		Self(At)
	}
}

impl Drop for Scratch {

	fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

/// Creates a directory alias (junction on Windows, symlink elsewhere).
#[cfg(windows)]
fn Link_Directory(Target:&Path, Alias:&Path) {

	let Status = std::process::Command::new("cmd")
		.args(["/C", "mklink", "/J"])
		.arg(Alias)
		.arg(Target)
		.status()
		.expect("run mklink /J");

	assert!(
		Status.success(),

		"junction {} -> {} is created",

		Alias.display(),

		Target.display()
	);
}

#[cfg(unix)]
fn Link_Directory(Target:&Path, Alias:&Path) {

	std::os::unix::fs::symlink(Target, Alias)
		.expect("create directory symlink");
}

#[test]
fn Path_Key_And_Resolve_Alias_Collapse_Directory_Aliases() {

	let Root = Scratch::New("alias");

	let Real = Root.0.join("real");

	fs::create_dir_all(&Real).expect("create real directory");

	fs::write(Real.join("file.txt"), b"x").expect("write real file");

	let Alias = Root.0.join("alias");

	Link_Directory(&Real, &Alias);

	let Real_File = Real.join("file.txt");

	let Alias_File = Alias.join("file.txt");

	let Resolved_Real =
		Resolve_Alias::Fn(&Real_File).expect("resolve real file");

	let Resolved_Alias =
		Resolve_Alias::Fn(&Alias_File).expect("resolve alias file");

	assert_eq!(Resolved_Real, Resolved_Alias);

	assert!(Path_Key::Same(&Real_File, &Alias_File));

	assert!(Resolve_Alias::Same(&Real_File, &Alias_File));

	// A not-yet-created file under an aliased directory resolves through its
	// longest existing ancestor, so future output paths share one key.
	assert!(Path_Key::Same(
		&Alias.join("future.txt"),

		&Real.join("future.txt")
	));

	assert_eq!(
		Path_Key::Fn(&Real.join("nested").join("..").join("file.txt")),

		Path_Key::Fn(&Real_File)
	);

	assert!(
		Resolve_Alias::Fn(&Real.join("absent.txt")).is_err(),

		"missing paths must not silently resolve"
	);

	assert!(!Resolve_Alias::Same(&Real_File, &Real.join("absent.txt")));

	let Key = Path_Key::Fn(&Real_File);

	assert!(!Key.contains('\\'), "key must use `/`: {Key}");

	assert!(!Key.starts_with("//?/"), "key kept a verbatim prefix: {Key}");

	#[cfg(windows)]
	{
		assert_eq!(Key, Key.to_lowercase());

		assert!(
			!Resolved_Real.to_string_lossy().starts_with(r"\\?\"),

			"resolved path kept a verbatim prefix: {}",

			Resolved_Real.display()
		);

		let Upper = Real_File.to_string_lossy().to_uppercase();

		assert!(Path_Key::Same(&Real_File, Path::new(&Upper)));
	}
}

#[test]
fn Retry_Lock_Retries_Only_Transient_Errors_And_Stops_At_The_Bound() {

	let Fast = Retry_Lock::Policy {
		Attempts:4,

		Initial:Duration::ZERO,

		Maximum:Duration::ZERO,
	};

	let mut Calls = 0u32;

	let Recovered = Retry_Lock::Fn(
		|| -> io::Result<&'static str> {
			Calls += 1;

			if Calls < 3 {
				#[cfg(windows)]
				{
					return Err(io::Error::from_raw_os_error(32));
				}

				#[cfg(not(windows))]
				{
					return Err(io::Error::from_raw_os_error(16));
				}
			}

			Ok("done")
		},

		Retry_Lock::Is_Transient,

		Fast,
	);

	assert_eq!(Recovered.expect("third attempt succeeds"), "done");

	assert_eq!(Calls, 3);

	let mut Permanent_Calls = 0u32;

	let Permanent = Retry_Lock::Fn(
		|| -> io::Result<()> {
			Permanent_Calls += 1;

			Err(io::Error::from(io::ErrorKind::NotFound))
		},

		Retry_Lock::Is_Transient,

		Fast,
	);

	assert!(Permanent.is_err());

	assert_eq!(Permanent_Calls, 1, "permanent errors are not retried");

	let mut Exhausted_Calls = 0u32;

	let Exhausted = Retry_Lock::Fn(
		|| -> io::Result<()> {
			Exhausted_Calls += 1;

			Err(io::Error::from(io::ErrorKind::WouldBlock))
		},

		Retry_Lock::Is_Transient,

		Fast,
	);

	assert_eq!(
		Exhausted.expect_err("stays locked").kind(),

		io::ErrorKind::WouldBlock
	);

	assert_eq!(Exhausted_Calls, 4, "attempt bound is total tries");

	let mut Zero_Calls = 0u32;

	let Zero = Retry_Lock::Fn(
		|| -> io::Result<()> {
			Zero_Calls += 1;

			Err(io::Error::from(io::ErrorKind::WouldBlock))
		},

		Retry_Lock::Is_Transient,

		Retry_Lock::Policy {
			Attempts:0,

			Initial:Duration::ZERO,

			Maximum:Duration::ZERO,
		},
	);

	assert!(Zero.is_err());

	assert_eq!(Zero_Calls, 1, "zero attempts still runs once");

	let Default = Retry_Lock::Policy::default();

	assert_eq!(Default.Attempts, 13);

	assert_eq!(Default.Initial, Duration::from_millis(25));

	assert_eq!(Default.Maximum, Duration::from_millis(200));

	assert!(Retry_Lock::Is_Transient(&io::Error::from(
		io::ErrorKind::Interrupted
	)));

	assert!(Retry_Lock::Is_Transient(&io::Error::from(
		io::ErrorKind::WouldBlock
	)));

	assert!(!Retry_Lock::Is_Transient(&io::Error::from(
		io::ErrorKind::NotFound
	)));

	#[cfg(windows)]
	{
		for Code in [5, 32, 33, 1224] {
			assert!(
				Retry_Lock::Is_Transient(&io::Error::from_raw_os_error(Code)),

				"Windows lock error {Code} must be transient"
			);
		}
	}
}

#[test]
fn Replace_Writes_New_And_Existing_Files_Without_Temporary_Leftovers() {

	let Root = Scratch::New("replace");

	let Nested = Root.0.join("a").join("b").join("file.txt");

	Replace::Fn(&Nested, b"first").expect("write through missing parents");

	assert_eq!(fs::read(&Nested).expect("read first"), b"first");

	Replace::Write(&Nested, "second").expect("replace existing file");

	assert_eq!(fs::read_to_string(&Nested).expect("read second"), "second");

	let Siblings:Vec<String> = fs::read_dir(Nested.parent().expect("parent"))
		.expect("list parent")
		.map(|Each| {
			Each.expect("entry").file_name().to_string_lossy().into_owned()
		})
		.collect();

	assert_eq!(Siblings, vec!["file.txt".to_string()]);

	let Blocker = Root.0.join("blocker");

	fs::write(&Blocker, b"not a directory").expect("write blocker");

	let Failed = Replace::Fn(&Blocker.join("child.txt"), b"x");

	let Message = Failed.expect_err("a file parent must refuse the write");

	assert!(
		Message.contains("child.txt") || Message.contains("blocker"),

		"error must name the path: {Message}"
	);
}

#[test]
fn Release_Directory_Reads_Closes_And_Removes_A_Tree() {

	let Root = Scratch::New("release");

	let Nested = Root.0.join("nested");

	fs::create_dir_all(&Nested).expect("create nested directory");

	fs::write(Root.0.join("one.txt"), b"1").expect("write one");

	fs::write(Nested.join("two.txt"), b"2").expect("write two");

	let mut Entries = Release_Directory::Read(&Root.0).expect("read directory");

	Entries.sort();

	assert_eq!(Entries.len(), 2, "one file and one directory: {Entries:?}");

	Release_Directory::Remove(&Root.0).expect("remove tree after read");

	assert!(!Root.0.exists(), "tree is removed");

	// Removing an already absent directory is a no-op.
	Release_Directory::Remove(&Root.0)
		.expect("absent directory is already removed");
}

#[test]
fn Release_Directory_Moves_Current_Directory_Out_Of_Removed_Tree() {

	let Previous = std::env::current_dir().expect("read current directory");

	let Root = Scratch::New("cwd");

	let Inside = Root.0.join("inside");

	fs::create_dir_all(&Inside).expect("create inside directory");

	fs::write(Inside.join("file.txt"), b"x").expect("write inside file");

	std::env::set_current_dir(&Inside).expect("enter inside directory");

	let Removed = Release_Directory::Remove(&Root.0);

	let After =
		std::env::current_dir().expect("read current directory after release");

	std::env::set_current_dir(&Previous)
		.expect("restore original current directory");

	Removed.expect("remove tree that holds the current directory");

	assert!(!Root.0.exists(), "tree is removed");

	assert!(
		!After.starts_with(&Root.0),

		"current directory moved out of removed tree: {}",

		After.display()
	);
}

#[test]
fn Is_Alive_Reports_Self_Alive_And_Zero_Dead() {

	assert!(
		Hosted::Platform::Process::Is_Alive(std::process::id()),

		"the current process is alive"
	);

	assert!(
		!Hosted::Platform::Process::Is_Alive(0),

		"PID 0 is never a live process"
	);
}

#[cfg(unix)]
#[test]
fn Unix_Is_Alive_Maps_EPERM_To_Alive_And_ESRCH_To_Dead() {

	use Hosted::Platform::Process::{Is_Alive, Unix_Is_Alive_From_Error};

	assert!(
		Unix_Is_Alive_From_Error(libc::EPERM),

		"EPERM means the process exists but belongs to another user"
	);

	assert!(
		!Unix_Is_Alive_From_Error(libc::ESRCH),

		"ESRCH is the negative control: no such process"
	);

	assert!(
		Unix_Is_Alive_From_Error(libc::EINVAL),

		"an unknown probe error is conservatively treated as alive"
	);

	let mut Child = std::process::Command::new("sh")
		.args(["-c", "exit 0"])
		.spawn()
		.expect("spawn short-lived child");

	let PID = Child.id();

	let _ = Child.wait();

	assert!(!Is_Alive(PID), "reaped child PID {PID} must report dead");
}
