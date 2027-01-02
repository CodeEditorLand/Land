//! # Hosted::Test::StageCache::Record::RecordStoresSectionBytesAndProbeRestoreUsesSectionHook: section bytes stored and restored through a hook
//!
//! ## Contract
//!
//! - `Fn`: a `Target/Knowledge.redb#...` section output is stored as verified
//!   canonical bytes; `Probe_Restore` never restores sections without a hook;
//!   `Probe_Restore_With` passes the verified bytes to the section hook and
//!   hits only when the hook restores the section; corrupt objects skip the
//!   hook, mismatched reader bytes store nothing, and virtual derivation
//!   identity rows are never read, stored or restored.

/// Section outputs store canonical bytes and restore only through the section
/// hook.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("section");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let At = "Target/Knowledge.redb#DerivedStateAuthority";

	let Bytes = b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Fixture\n";

	let Digest = Hosted::Digest::Bytes::Fn(Bytes);

	let Marker = crate::Harness::MarkerOf::Fn(
		&Identity,
		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == At).then(|| Bytes.to_vec())
	}));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),
		Some(Bytes.as_slice())
	);

	let Present = std::cell::Cell::new(true);

	let Restored = std::cell::Cell::new(false);

	let Current = |_Outputs: &[Output]| {
		match Present.get() {
			true => Output_State::Current,

			false => Output_State::Missing,
		}
	};

	let Hook = |Output: &Output, Verified: &[u8]| {
		assert_eq!(Output.At, At);

		assert_eq!(Verified, Bytes.as_slice());

		Restored.set(true);

		Present.set(true);

		true
	};

	assert!(
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	assert!(!Restored.get());

	Present.set(false);

	assert_eq!(
		Probe(&Manager, &Identity, &Current).Why(),
		Why_Rebuilt::Output_Missing
	);

	// Without a section hook `Probe_Restore` never restores a section row.
	assert!(!Probe_Restore(&Manager, &Root, &Identity, &Current).Is_Hit());

	assert!(!Present.get());

	assert!(!Restored.get());

	let Restored_Decision =
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook);

	assert!(Restored_Decision.Is_Hit());

	assert!(Restored.get());

	// A corrupt object skips the hook and keeps the miss.
	Present.set(false);

	Restored.set(false);

	std::fs::write(
		Object_Path(&Manager, &Digest).expect("object path"),
		b"poisoned",
	)
	.expect("corrupt section");

	assert!(
		!Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	assert!(!Restored.get());

	assert!(!Present.get());

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == At).then(|| Bytes.to_vec())
	}));

	assert!(
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	// A reader whose bytes do not hash to the recorded digest stores nothing.
	let Other_Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-b",
		"configuration-a",
	);

	std::fs::remove_file(Object_Path(&Manager, &Digest).expect("object path"))
		.expect("remove section object");

	let Bad_Marker = crate::Harness::MarkerOf::Fn(
		&Other_Identity,
		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record_With(&Manager, &Root, &Other_Identity, &Bad_Marker, |_| {
		Some(b"other".to_vec())
	}));

	assert_eq!(Read_Object(&Manager, &Digest), None);

	// Virtual derivation identity rows are never read, stored or restored.
	let Virtual_At = "derivation:Test.Domain#Output";

	let Virtual_Digest = Hosted::Digest::Bytes::Fn(b"virtual output");

	let Virtual_Marker = crate::Harness::MarkerOf::Fn(
		&Other_Identity,
		vec![Output {
			At: Virtual_At.to_string(),

			Digest: Virtual_Digest.clone(),
		}],
	);

	let Read_Called = std::cell::Cell::new(false);

	assert!(Record_With(
		&Manager,
		&Root,
		&Other_Identity,
		&Virtual_Marker,
		|_| {
			Read_Called.set(true);

			Some(b"virtual output".to_vec())
		}
	));

	assert!(!Read_Called.get());

	assert_eq!(Read_Object(&Manager, &Virtual_Digest), None);

	assert_eq!(
		Outputs_Current_At(&Root, &Virtual_Marker.Outputs),
		Output_State::Missing
	);

	let Virtual_Hook_Called = std::cell::Cell::new(false);

	let _ = Probe_Restore_With(
		&Manager,
		&Root,
		&Other_Identity,
		|_| Output_State::Missing,
		|_, _| {
			Virtual_Hook_Called.set(true);

			true
		},
	);

	assert!(!Virtual_Hook_Called.get());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{
			Identity,
			Marker,
			Object_Path,
			Output,
			Output_State,
			Outputs_Current_At,
			Probe,
			Probe_Restore,
			Probe_Restore_With,
			Read_Object,
			Record_With,
		},
		Why_Rebuilt,
	},
};
