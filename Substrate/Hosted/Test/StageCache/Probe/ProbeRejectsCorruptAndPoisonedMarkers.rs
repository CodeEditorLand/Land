//! # Hosted::Test::StageCache::Probe::ProbeRejectsCorruptAndPoisonedMarkers:
//! corrupt and poisoned markers are misses
//!
//! ## Contract
//!
//! - `Fn`: corrupt entry bytes, a wrongly typed payload, a foreign schema, a
//!   payload with another identity, a tampered output digest, rewritten output
//!   rows with a consistent digest, an empty output list and a marker with a
//!   mismatched output digest are misses; `Record` refuses empty or
//!   inconsistent markers and heals the slot.

/// Corrupt, poisoned and inconsistent markers are misses that `Record`
/// refuses or heals.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = crate::Harness::Temporary::Fn("poison");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"current").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = crate::Harness::ManagerOf::Fn(&Root);

	let Identity = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	let Outputs = vec![crate::Harness::OutputAt::Fn(&At, &Digest)];

	let Marker = crate::Harness::MarkerOf::Fn(&Identity, Outputs.clone());

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Key = Identity.Key().expect("identity key");

	let Entry = Root.join("cache").join(Key.Relative_Path());

	// 1. Truncated/corrupt entry bytes are a miss, never a hit.
	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"")
		.expect("corrupt entry");

	let Corrupt = Probe(&Manager, &Identity, Files_Current);

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Cache(), Cache_Status::Miss);

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// 2. A valid envelope with a wrongly typed payload is corrupt.
	Manager
		.Write(&Key, &serde_json::json!({"not":"a marker"}))
		.expect("write wrong type");

	let Wrong_Type = Probe(&Manager, &Identity, Files_Current);

	assert!(!Wrong_Type.Is_Hit());

	assert_eq!(Wrong_Type.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 3. A marker carrying a foreign schema is refused.
	let mut Foreign = Marker.clone();

	Foreign.Schema = String::from("land.stage-cache/foreign");

	Manager.Write(&Key, &Foreign).expect("write foreign schema");

	let Foreign_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Foreign_Decision.Is_Hit());

	assert_eq!(Foreign_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Foreign_Decision.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 4. A payload built for another identity written under this key is poison.
	let Other = crate::Harness::IdentityOf::Fn(
		"generator/2",
		"input-a",
		"configuration-a",
	);

	let Poison = crate::Harness::MarkerOf::Fn(&Other, Outputs.clone());

	Manager.Write(&Key, &Poison).expect("write poisoned identity");

	let Poisoned = Probe(&Manager, &Identity, Files_Current);

	assert!(!Poisoned.Is_Hit());

	assert_eq!(Poisoned.Cache(), Cache_Status::Miss);

	assert_eq!(Poisoned.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 5. A tampered recorded output digest is refused.
	let mut Tampered_Digest = Marker.clone();

	Tampered_Digest.Output_Digest = String::from("tampered");

	Manager.Write(&Key, &Tampered_Digest).expect("write tampered digest");

	let Tampered = Probe(&Manager, &Identity, Files_Current);

	assert!(!Tampered.Is_Hit());

	assert_eq!(Tampered.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 6. Rewritten output rows with a self-consistent digest still miss when
	// the recorded digest does not match the current output bytes.
	let mut Rewritten = Marker.clone();

	Rewritten.Outputs[0].Digest = String::from("another-digest");

	Rewritten.Output_Digest = Digest_Outputs(&Rewritten.Outputs);

	Manager.Write(&Key, &Rewritten).expect("write rewritten rows");

	let Rewritten_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Rewritten_Decision.Is_Hit());

	assert_eq!(Rewritten_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Rewritten_Decision.Why(), Why_Rebuilt::Output_Changed);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 7. An empty output list written directly (legacy or poisoned) never hits.
	let Empty =
		Marker::New("Test.Stage", &Identity, &Digest_Outputs(&[]), Vec::new());

	Manager.Write(&Key, &Empty).expect("write empty marker");

	let Empty_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Empty_Decision.Is_Hit());

	assert_eq!(Empty_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Empty_Decision.Why(), Why_Rebuilt::Output_Missing);

	// 8. Record refuses empty outputs and a mismatched output digest.
	assert!(!Record(&Manager, &Root, &Identity, &Empty));

	let Mismatched = Marker::New(
		"Test.Stage",
		&Identity,
		"not-the-output-digest",
		Outputs.clone(),
	);

	assert!(!Record(&Manager, &Root, &Identity, &Mismatched));

	// 9. A valid record heals the slot.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{
	Cache::Manager::Manager,
	Stage::{
		Cache::{
			Digest_Outputs,
			Files_Current,
			Identity,
			Marker,
			Probe,
			Record,
		},
		Cache_Status,
		Why_Rebuilt,
	},
};
