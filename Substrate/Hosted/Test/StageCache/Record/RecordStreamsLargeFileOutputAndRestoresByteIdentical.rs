//! # Hosted::Test::StageCache::Record::RecordStreamsLargeFileOutputAndRestoresByteIdentical: large file output streams and restores byte-identical
//!
//! ## Contract
//!
//! - `Fn`: a 200,000-byte file output is recorded through the streaming object
//!   writer as the exact bytes at `objects/<digest>`, `Probe_Restore` repairs a
//!   missing output from the streamed object, and re-recording heals a corrupt
//!   object from the streamed source.

/// A large file output streams to its object, restores byte-identical and
/// heals corruption.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("large-stream");

	let Work = Root.join("Work");

	std::fs::create_dir_all(&Work).unwrap();

	let At = Work.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 29) % 251) as u8).collect();

	std::fs::write(&At, &Bytes).unwrap();

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/large",
		"input-large",
		"configuration-large",
	);

	let Outputs = vec![crate::Harness::OutputAt::Fn(&At, &Digest)];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs);

	assert!(
		Record(&Manager, &Work, &Identity, &Marker),
		"record large file output"
	);

	let Object = Manager.Root().join(Objects_Directory).join(&Digest);

	assert_eq!(
		std::fs::read(&Object).expect("streamed object"),
		Bytes,
		"the streamed object holds the exact bytes"
	);

	std::fs::remove_file(&At).unwrap();

	let Restored = Probe_Restore(&Manager, &Work, &Identity, |Outputs| {
		Files_Current_At(&Work, Outputs)
	});

	assert!(Restored.Is_Hit(), "the streamed object restores the output");

	assert_eq!(std::fs::read(&At).expect("restored large file"), Bytes);

	// A corrupt object is healed from the streamed source and restores again.
	std::fs::write(&Object, b"poisoned").unwrap();

	assert!(
		Record(&Manager, &Work, &Identity, &Marker),
		"re-record heals the corrupt object from the streamed source"
	);

	assert_eq!(std::fs::read(&Object).expect("healed object"), Bytes);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::Cache::{
		Files_Current_At,
		Identity,
		Marker,
		Objects_Directory,
		Probe_Restore,
		Record,
	},
};
