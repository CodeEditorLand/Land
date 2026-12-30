//! # Hosted::Test::Behavior::File::Same_Compares_In_Bounded_Chunks_And_WriteChanged_Large_Bytes: bounded compare and change-gated large writes
//!
//! ## Contract
//!
//! - `File::Same::Fn` MUST prove a large multi-chunk file equal to the same
//!   bytes, detect a differing chunk, a shorter and a longer target, and answer
//!   `false` for a missing path.
//! - `File::WriteChangedBytes::Fn` MUST report `false` for identical large
//!   bytes, report `true` and persist the exact bytes for a differing large
//!   write, and leave no temporary sibling behind.

/// `File::Same::Fn` and `File::WriteChangedBytes::Fn` stay bounded and exact
/// for large multi-chunk targets.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedFileSameLarge");

	let At = Root.join("large.bin");

	let Bytes:Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 17) % 253) as u8).collect();

	std::fs::write(&At, &Bytes).unwrap();

	assert!(
		Hosted::File::Same::Fn(&At, &Bytes),
		"identical large bytes compare equal"
	);

	let mut Differing = Bytes.clone();

	Differing[150_000] ^= 0xFF;

	assert!(
		!Hosted::File::Same::Fn(&At, &Differing),
		"a differing chunk is detected"
	);

	assert!(
		!Hosted::File::Same::Fn(&At, &Bytes[..Bytes.len() - 1]),
		"a longer target is detected"
	);

	let Longer = [Bytes.as_slice(), b"x"].concat();

	assert!(
		!Hosted::File::Same::Fn(&At, &Longer),
		"a shorter target is detected"
	);

	assert!(
		!Hosted::File::Same::Fn(&Root.join("missing.bin"), b"x"),
		"a missing target is not equal"
	);

	assert!(
		!Hosted::File::WriteChangedBytes::Fn(&At, &Bytes)
			.expect("identical large write"),
		"identical large bytes report unchanged"
	);

	assert!(
		Hosted::File::WriteChangedBytes::Fn(&At, &Differing)
			.expect("differing large write"),
		"differing large bytes report changed"
	);

	assert_eq!(std::fs::read(&At).expect("read changed"), Differing);

	let Leftovers:Vec<_> = std::fs::read_dir(&Root)
		.expect("list")
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	let _ = std::fs::remove_dir_all(&Root);
}
