//! # Hosted::Test::StageCache::Collect::CollectKeepsDirectoryChildrenAndSectionObjects: directory children and section objects retained
//!
//! ## Contract
//!
//! - `Fn`: collection keeps the referenced directory manifest, its child file
//!   objects and section objects while the marker is leased, sweeps an
//!   unreferenced orphan, and removes the manifest, children and section object
//!   once the entry is evicted.

/// Collection keeps directory children and section objects while referenced.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("collect-directory-section");

	let Dir = Root.join("Generated/Tree");

	std::fs::create_dir_all(&Dir).expect("tree directory");

	std::fs::write(Dir.join("A.txt"), b"alpha").expect("write a");

	std::fs::write(Dir.join("B.txt"), b"beta").expect("write b");

	let Dir_Digest =
		Hosted::Digest::Tree::Directory(&Dir).expect("tree digest").0;

	let Section_At = "Target/Knowledge.redb#DerivedStateAuthority";

	let Section_Bytes =
		b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Fixture\n";

	let Section_Digest = Hosted::Digest::Bytes::Fn(Section_Bytes);

	let Limits = Hosted::Cache::Limits::Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: Some(1),

		Temp_Grace: Duration::ZERO,

		..Hosted::Cache::Limits::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(Limits),
	);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Outputs = vec![
		Output {
			At: String::from("Generated/Tree"),

			Digest: Dir_Digest.clone(),
		},
		Output { At: Section_At.to_string(), Digest: Section_Digest.clone() },
	];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == Section_At).then(|| Section_Bytes.to_vec())
	}));

	let Alpha = Hosted::Digest::Bytes::Fn(b"alpha");

	let Beta = Hosted::Digest::Bytes::Fn(b"beta");

	assert!(
		Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").is_file()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(Object_Path(&Manager, Digest).expect("object path").is_file());
	}

	let Key = Identity.Key().expect("identity key");

	let Lease = Manager.Lease(&Key).expect("slot lease");

	// The leased marker keeps its manifest, children and section object while
	// an unreferenced orphan object is swept.
	let Orphan_Bytes = b"orphan";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	assert!(Store_Object(&Manager, &Orphan, Orphan_Bytes));

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(!Object_Path(&Manager, &Orphan).expect("orphan path").exists());

	assert!(
		Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").is_file()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(Object_Path(&Manager, Digest).expect("object path").is_file());
	}

	drop(Lease);

	// Unleased over-cap collection evicts the entry and sweeps its manifest,
	// child objects and section object.
	let Evicted = Collect(&Manager, None);

	assert_eq!(Evicted.Entries, 0);

	assert!(
		!Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").exists()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(!Object_Path(&Manager, Digest).expect("object path").exists());
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use std::time::Duration;

use Hosted::{
	Cache::{Manager::Manager, Policy::CachePolicyRow as Policy},
	Stage::Cache::{
		Collect,
		Identity,
		Marker,
		Object_Path,
		Output,
		Record_With,
		Store_Object,
		Tree_Object_Path,
	},
};
