//! Hosted::Test::StageCache::Sweep::SweepTreesRemovesOnlyOldUnreferencedManifests: old unreferenced manifests swept
//!
//! ## Contract
//!
//! - `Fn`: `Sweep_Trees` keeps referenced and young manifests, removes old
//!   unreferenced manifests and stale temp files, and leaves non-canonical
//!   names untouched.

/// `Sweep_Trees` removes only old unreferenced manifests and temp files.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("sweep-trees");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Trees = Manager.Root().join(Trees_Directory);

	std::fs::create_dir_all(&Trees).expect("trees directory");

	let Referenced_Bytes = b"referenced manifest";

	let Referenced = Hosted::Digest::Bytes::Fn(Referenced_Bytes);

	let Orphan_Bytes = b"orphan manifest";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	let Young_Bytes = b"young manifest";

	let Young = Hosted::Digest::Bytes::Fn(Young_Bytes);

	assert!(Store_Tree_Object(&Manager, &Referenced, Referenced_Bytes));

	assert!(Store_Tree_Object(&Manager, &Orphan, Orphan_Bytes));

	assert!(Store_Tree_Object(&Manager, &Young, Young_Bytes));

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	std::fs::OpenOptions::new()
		.write(true)
		.open(Trees.join(&Orphan))
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Stale_Temp = Trees.join(".stale.123.456.tmp");

	std::fs::write(&Stale_Temp, b"stale").expect("write stale temp");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale_Temp)
		.expect("open stale temp")
		.set_modified(Old)
		.expect("age stale temp");

	let Non_Canonical = Trees.join("not-a-digest");

	std::fs::write(&Non_Canonical, b"other").expect("write non-canonical");

	let mut Referenced_Set = BBTreeSet::new();

	Referenced_Set.insert(Referenced.clone());

	let Removed =
		Sweep_Trees(&Manager, &Referenced_Set, Duration::from_secs(300));

	assert_eq!(2, Removed);

	assert!(Trees.join(&Referenced).is_file());

	assert!(Trees.join(&Young).is_file());

	assert!(!Trees.join(&Orphan).exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use bbtree::unsync::BBTreeSet;

use Hosted::Cache::Manager::Manager;
use Hosted::Stage::Cache::{
	Store_Tree_Object,
	Sweep_Trees,
	Trees_Directory,
};
