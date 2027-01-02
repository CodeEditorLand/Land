//! Hosted::Test::StageCache::Sweep::SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles: old unreferenced objects and temp files swept
//!
//! ## Contract
//!
//! - `Fn`: `Sweep_Objects` keeps referenced and young objects, removes old
//!   unreferenced objects and stale atomic-write temp files, and leaves
//!   non-canonical names untouched.

/// `Sweep_Objects` removes only old unreferenced canonical objects and temp
/// files.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("sweep-objects");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Objects = Manager.Root().join(Objects_Directory);

	std::fs::create_dir_all(&Objects).expect("objects directory");

	let Referenced_Bytes = b"referenced";

	let Referenced = Hosted::Digest::Bytes::Fn(Referenced_Bytes);

	let Orphan_Bytes = b"orphan";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	let Young_Bytes = b"young";

	let Young = Hosted::Digest::Bytes::Fn(Young_Bytes);

	assert!(Store_Object(&Manager, &Referenced, Referenced_Bytes));

	assert!(Store_Object(&Manager, &Orphan, Orphan_Bytes));

	assert!(Store_Object(&Manager, &Young, Young_Bytes));

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	std::fs::OpenOptions::new()
		.write(true)
		.open(Objects.join(&Orphan))
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Stale_Temp = Objects.join(".stale.123.456.tmp");

	std::fs::write(&Stale_Temp, b"stale").expect("write stale temp");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale_Temp)
		.expect("open stale temp")
		.set_modified(Old)
		.expect("age stale temp");

	let Non_Canonical = Objects.join("not-a-digest");

	std::fs::write(&Non_Canonical, b"other").expect("write non-canonical");

	let mut Referenced_Set = BBTreeSet::new();

	Referenced_Set.insert(Referenced.clone());

	let Removed =
		Sweep_Objects(&Manager, &Referenced_Set, Duration::from_secs(300));

	assert_eq!(2, Removed);

	assert!(Objects.join(&Referenced).is_file());

	assert!(Objects.join(&Young).is_file());

	assert!(!Objects.join(&Orphan).exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use bbtree::unsync::BBTreeSet;

use Hosted::Cache::Manager::Manager;
use Hosted::Stage::Cache::{
	Objects_Directory,
	Store_Object,
	Sweep_Objects,
};
