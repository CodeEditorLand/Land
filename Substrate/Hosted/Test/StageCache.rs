//! # StageCache: focused checks for `Hosted::Stage::Cache`
//!
//! Covers the content-addressed identity, cold/hit/output-reason probes, stale
//! classification from the previous marker, and refusal of a mismatched marker.

use std::path::PathBuf;

use Hosted::Stage::Cache::{
	Files_Current,
	Identity,
	Marker,
	Output,
	Probe,
	Record,
};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};

fn Temporary(Name:&str) -> PathBuf {
	let Base = std::env::temp_dir().join(format!(
		"land-stage-cache-{Name}-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Base);

	std::fs::create_dir_all(&Base).expect("create temporary root");

	Base
}

fn Identity_Of(Generator:&str, Input:&str, Configuration:&str) -> Identity {
	Identity::New("test-stage", "slot", Generator)
		.With_Input(Input)
		.With_Configuration(Configuration)
}

#[test]
fn Identity_Key_Changes_With_Generator_Input_And_Configuration() {
	let Base = Identity_Of("generator/1", "input-a", "configuration-a");

	assert!(Base.Valid());

	assert!(Base.Key().is_ok());

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/2", "input-a", "configuration-a")
			.Key()
			.expect("generator key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/1", "input-b", "configuration-a")
			.Key()
			.expect("input key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/1", "input-a", "configuration-b")
			.Key()
			.expect("configuration key")
	);

	assert!(
		Identity::New("test-stage", "slot", "generator/1")
			.With_Input("input-a")
			.Key()
			.is_err()
	);
}

#[test]
fn Probe_Reports_Cold_Then_Hit_Then_Output_Reasons() {
	let Root = Temporary("probe");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Hosted::Cache::Manager::Manager::New(
		Root.join("cache"),
		Hosted::Cache::Policy::Struct::Persistent(),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let First = Probe(&Manager, &Identity, Files_Current);

	assert!(!First.Is_Hit());

	assert_eq!(First.Cache(), Cache_Status::Miss);

	assert_eq!(First.Why(), Why_Rebuilt::Cold);

	let Marker = Marker::New(
		"Test.Stage",
		&Identity,
		"output-digest",
		vec![Output {
			At:At.to_string_lossy().into_owned(),

			Digest:Digest.clone(),
		}],
	);

	assert!(Record(&Manager, &Identity, &Marker));

	let Second = Probe(&Manager, &Identity, Files_Current);

	assert!(Second.Is_Hit());

	assert_eq!(Second.Cache(), Cache_Status::Hit);

	assert_eq!(Second.Why(), Why_Rebuilt::Current);

	std::fs::write(&At, b"second").expect("change output");

	let Third = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Third.Cache(), Cache_Status::Miss);

	assert_eq!(Third.Why(), Why_Rebuilt::Output_Changed);

	std::fs::remove_file(&At).expect("remove output");

	let Fourth = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Fourth.Why(), Why_Rebuilt::Output_Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Explains_Stale_Identity_From_Previous_Marker() {
	let Root = Temporary("stale");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Hosted::Cache::Manager::Manager::New(
		Root.join("cache"),
		Hosted::Cache::Policy::Struct::Persistent(),
	);

	let Base = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker::New(
		"Test.Stage",
		&Base,
		"output-digest",
		vec![Output {
			At:At.to_string_lossy().into_owned(),

			Digest,
		}],
	);

	assert!(Record(&Manager, &Base, &Marker));

	let Input_Changed = Probe(
		&Manager,
		&Identity_Of("generator/1", "input-b", "configuration-a"),
		Files_Current,
	);

	assert_eq!(Input_Changed.Why(), Why_Rebuilt::Input_Changed);

	let Configuration_Changed = Probe(
		&Manager,
		&Identity_Of("generator/1", "input-a", "configuration-b"),
		Files_Current,
	);

	assert_eq!(
		Configuration_Changed.Why(),
		Why_Rebuilt::Configuration_Changed
	);

	let Generator_Changed = Probe(
		&Manager,
		&Identity_Of("generator/2", "input-a", "configuration-a"),
		Files_Current,
	);

	assert_eq!(Generator_Changed.Why(), Why_Rebuilt::Generator_Changed);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Record_Refuses_A_Marker_From_Another_Identity() {
	let Root = Temporary("mismatch");

	let Manager = Hosted::Cache::Manager::Manager::New(
		Root.join("cache"),
		Hosted::Cache::Policy::Struct::Persistent(),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Other = Identity_Of("generator/1", "input-b", "configuration-a");

	let Marker = Marker::New("Test.Stage", &Other, "digest", Vec::new());

	assert!(!Record(&Manager, &Identity, &Marker));

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}
