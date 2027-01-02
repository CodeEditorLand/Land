//! # Hosted::Test::Behavior::File::Same_Compares_In_Bounded_Chunks_And_WriteChanged_Large_Bytes: bounded compare and change-gated large writes
//!
//! ## Contract
//!
//! - `File::Writes::Same::Fn` MUST prove a large multi-chunk file equal to the same
//!   bytes, detect a differing chunk, a shorter and a longer target, and answer
//!   `false` for a missing path.
//! - `File::Writes::WriteChangedBytes::Fn` MUST report `false` for identical large
//!   bytes, report `true` and persist the exact bytes for a differing large
//!   write, and leave no temporary sibling behind.
//! - `File::Writes::Same::Text` MUST stream valid UTF-8 text equality for large text,
//!   detect differing/shorter/longer text, return `NotFound` for a missing
//!   path, and refuse invalid UTF-8 with `InvalidData`.

/// `File::Writes::Same::Fn` and `File::Writes::WriteChangedBytes::Fn` stay bounded and exact
/// for large multi-chunk targets.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedFileSameLarge");

	let At = Root.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 17) % 253) as u8).collect();

	std::fs::write(&At, &Bytes).unwrap();

	assert!(
		Hosted::File::Writes::Same::Fn(&At, &Bytes),
		"identical large bytes compare equal"
	);

	let mut Differing = Bytes.clone();

	Differing[150_000] ^= 0xFF;

	assert!(
		!Hosted::File::Writes::Same::Fn(&At, &Differing),
		"a differing chunk is detected"
	);

	assert!(
		!Hosted::File::Writes::Same::Fn(&At, &Bytes[..Bytes.len() - 1]),
		"a longer target is detected"
	);

	let Longer = [Bytes.as_slice(), b"x"].concat();

	assert!(
		!Hosted::File::Writes::Same::Fn(&At, &Longer),
		"a shorter target is detected"
	);

	assert!(
		!Hosted::File::Writes::Same::Fn(&Root.join("missing.bin"), b"x"),
		"a missing target is not equal"
	);

	assert!(
		!Hosted::File::Writes::WriteChangedBytes::Fn(&At, &Bytes)
			.expect("identical large write"),
		"identical large bytes report unchanged"
	);

	assert!(
		Hosted::File::Writes::WriteChangedBytes::Fn(&At, &Differing)
			.expect("differing large write"),
		"differing large bytes report changed"
	);

	assert_eq!(std::fs::read(&At).expect("read changed"), Differing);

	let Leftovers: Vec<_> = std::fs::read_dir(&Root)
		.expect("list")
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// `File::Writes::Same::Text` streams valid UTF-8 text equality and refuses invalid
/// UTF-8 with the same error kind as `read_to_string`.
#[test]
fn Text() {
	let Root = crate::Support::Root::Fn("HostedFileSameText");

	let At = Root.join("large.txt");

	let Text = "éü😀abc\n".repeat(30_000);

	std::fs::write(&At, &Text).unwrap();

	assert!(
		Hosted::File::Writes::Same::Text(&At, &Text).expect("equal text"),
		"identical large text compares equal"
	);

	let Differing = Text.replacen("abc", "abd", 1);

	assert!(
		!Hosted::File::Writes::Same::Text(&At, &Differing).expect("differing text"),
		"differing text is detected"
	);

	assert!(
		!Hosted::File::Writes::Same::Text(&At, &Text[..Text.len() - 1])
			.expect("shorter text"),
		"a longer target is detected"
	);

	assert!(
		!Hosted::File::Writes::Same::Text(&At, &format!("{Text}x"))
			.expect("longer text"),
		"a shorter target is detected"
	);

	let Missing = Hosted::File::Writes::Same::Text(&Root.join("missing.txt"), &Text)
		.expect_err("missing text error");

	assert_eq!(Missing.kind(), std::io::ErrorKind::NotFound);

	let Invalid = Root.join("invalid.txt");

	let mut Bad = vec![b'a'; 190_000];

	Bad.push(0xFF);

	std::fs::write(&Invalid, &Bad).unwrap();

	let Error = Hosted::File::Writes::Same::Text(&Invalid, &Text)
		.expect_err("invalid UTF-8 refused");

	assert_eq!(Error.kind(), std::io::ErrorKind::InvalidData);

	assert!(Error.to_string().contains("valid UTF-8"));

	TestSupport::Scratch::Clean::Fn(&Root);
}
