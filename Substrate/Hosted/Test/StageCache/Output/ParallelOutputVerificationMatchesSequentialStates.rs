//! # Hosted::Test::StageCache::Output::ParallelOutputVerificationMatchesSequentialStates: parallel output verification matches sequential states
//!
//! ## Contract
//!
//! - `Fn`: thread-scope parallel `Files_Current_At` verifications equal the
//!   sequential `Changed` state, `Missing` and `Current` states are reported
//!   for the matching rows, and `Files_Current(&[])` is `Missing`.

/// Parallel output verification equals the sequential states.
#[test]
fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-stage-verify-parallel", "root");

	let Fresh_Path = Root.join("Fresh.txt");

	let Changed_Path = Root.join("Changed.txt");

	std::fs::write(&Fresh_Path, "fresh\n").expect("write fresh");

	std::fs::write(&Changed_Path, "changed\n").expect("write changed");

	let Outputs = vec![
		Output {
			At: String::from("Fresh.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"fresh\n"),
		},
		Output {
			At: String::from("Changed.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"original\n"),
		},
	];

	let Sequential_Current = Files_Current_At(&Root, &Outputs);

	assert_eq!(Sequential_Current, Output_State::Changed);

	let Concurrent: Vec<Output_State> = std::thread::scope(|Scope| {
		let Handles: Vec<_> = (0..4)
			.map(|_| Scope.spawn(|| Files_Current_At(&Root, &Outputs)))
			.collect();

		Handles
			.into_iter()
			.map(|Handle| Handle.join().expect("verify worker"))
			.collect()
	});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential_Current,
			"concurrent output verification equals the sequential state"
		);
	}

	let Mutated = vec![
		Output {
			At: String::from("Changed.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"original\n"),
		},
		Output {
			At: String::from("Missing.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"absent\n"),
		},
	];

	assert_eq!(Files_Current_At(&Root, &Mutated), Output_State::Missing);

	assert_eq!(Files_Current_At(&Root, &Outputs[..1]), Output_State::Current);

	assert_eq!(Outputs_Current_At(&Root, &Outputs[..1]), Output_State::Current);

	assert_eq!(Files_Current(&[]), Output_State::Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Cache::{
	Files_Current,
	Files_Current_At,
	Output,
	Output_State,
	Outputs_Current_At,
};
