//! # Hosted::Test::Behavior::File::CopyChanged_Streams_Compare_Copy_And_Text_Validation: bounded copy-if-changed and UTF-8 text copy
//!
//! ## Contract
//!
//! - `File::Writes::CopyChanged::Fn` MUST copy a large multi-chunk file
//!   byte-identically to an absent target, report `false` and leave an
//!   identical target untouched (mtime preserved), replace differing bytes
//!   atomically, and report a missing source as `Fault::Read`.
//! - `File::Writes::CopyChanged::Text` MUST copy UTF-8 text byte-identically across a
//!   multi-byte character split at the 64 KiB chunk boundary, report `false`
//!   for identical text, refuse invalid UTF-8 as `Fault::Not_Utf8` while
//!   leaving the existing target untouched, and never normalize newlines.
//! - `Digest::Stream::Read_Into` MUST stream a large file into a caller-owned
//!   stream with the same digest as `Digest::Bytes` over the raw bytes and the
//!   exact byte count.

#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedCopyChanged");

	let Source = Root.join("source.bin");

	let Target = Root.join("nested").join("target.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 13) % 251) as u8).collect();

	std::fs::write(&Source, &Bytes).unwrap();

	assert!(
		Hosted::File::Writes::CopyChanged::Fn(&Source, &Target).expect("first copy"),
		"an absent target is copied"
	);

	assert_eq!(std::fs::read(&Target).expect("target bytes"), Bytes);

	// Age the target so an identical copy would be visible in its mtime.
	let Aged = std::time::SystemTime::UNIX_EPOCH
		+ std::time::Duration::from_secs(1_600_000_000);

	std::fs::File::options()
		.write(true)
		.open(&Target)
		.expect("open for aging")
		.set_modified(Aged)
		.expect("age mtime");

	let Before = std::fs::metadata(&Target).unwrap().modified().unwrap();

	assert!(
		!Hosted::File::Writes::CopyChanged::Fn(&Source, &Target)
			.expect("identical copy"),
		"identical bytes report unchanged"
	);

	assert_eq!(
		std::fs::metadata(&Target).unwrap().modified().unwrap(),
		Before,
		"an identical target is left untouched"
	);

	let mut Changed = Bytes.clone();

	Changed[150_000] ^= 0xFF;

	std::fs::write(&Source, &Changed).unwrap();

	assert!(
		Hosted::File::Writes::CopyChanged::Fn(&Source, &Target).expect("changed copy"),
		"differing bytes report changed"
	);

	assert_eq!(std::fs::read(&Target).expect("changed target"), Changed);

	assert!(matches!(
		Hosted::File::Writes::CopyChanged::Fn(&Root.join("missing.bin"), &Target),
		Err(Hosted::File::Writes::CopyChanged::Fault::Read { .. })
	));

	// Text: a two-byte character split across the 64 KiB chunk boundary.
	let Text_Source = Root.join("text.txt");

	let Text_Target = Root.join("nested").join("text.txt");

	let mut Text_Bytes = vec![b'a'; 65_535];

	Text_Bytes.extend_from_slice("é文😀".as_bytes());

	Text_Bytes.extend(std::iter::repeat(b'z').take(70_000));

	std::fs::write(&Text_Source, &Text_Bytes).unwrap();

	assert!(
		Hosted::File::Writes::CopyChanged::Text(&Text_Source, &Text_Target)
			.expect("text copy"),
		"text is copied"
	);

	assert_eq!(
		std::fs::read(&Text_Target).expect("text target"),
		Text_Bytes,
		"text bytes are copied verbatim across the chunk boundary"
	);

	assert!(
		!Hosted::File::Writes::CopyChanged::Text(&Text_Source, &Text_Target)
			.expect("identical text copy"),
		"identical text reports unchanged"
	);

	let Invalid = Root.join("invalid.bin");

	std::fs::write(&Invalid, [0x61u8, 0xFF, 0xFE]).unwrap();

	let Existing = Root.join("existing.bin");

	std::fs::write(&Existing, b"keep").unwrap();

	match Hosted::File::Writes::CopyChanged::Text(&Invalid, &Existing) {
		Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { Why, .. }) => {
			assert!(Why.contains("invalid utf-8 sequence"), "{Why}");
		},

		Other => panic!("expected Not_Utf8, got {Other:?}"),
	}

	assert_eq!(
		std::fs::read(&Existing).expect("untouched target"),
		b"keep",
		"invalid UTF-8 leaves the target untouched"
	);

	assert!(
		Hosted::File::Writes::CopyChanged::Fn(&Invalid, &Existing).expect("byte copy"),
		"the byte copy accepts any bytes"
	);

	assert_eq!(
		std::fs::read(&Existing).expect("byte target"),
		vec![0x61, 0xFF, 0xFE]
	);

	let Same_Sibling = Root.join("source-copy.bin");

	std::fs::copy(&Source, &Same_Sibling).unwrap();

	assert!(
		Hosted::File::Writes::Same::Files(&Source, &Same_Sibling),
		"identical files compare equal"
	);

	assert!(
		!Hosted::File::Writes::Same::Files(&Source, &Target),
		"differing files are not equal"
	);

	assert!(
		!Hosted::File::Writes::Same::Files(&Source, &Root.join("missing-compare.bin")),
		"a missing side is not equal"
	);

	let mut Stream = Hosted::Digest::Stream::DigestStream::New();

	let Read = Hosted::Digest::Stream::Read_Into(&Source, &mut Stream)
		.expect("read into stream");

	assert_eq!(Read, Changed.len() as u64);

	assert_eq!(Stream.Finish(), Hosted::Digest::Bytes::Fn(&Changed));

	let Leftovers: Vec<_> = std::fs::read_dir(Target.parent().expect("parent"))
		.expect("list")
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[cfg(unix)]
#[test]
fn CopyChanged_New_Target_Inherits_Source_Permissions_And_Existing_Keeps_Target_Permissions()
 {
	use std::os::unix::fs::PermissionsExt;

	let Root = crate::Support::Root::Fn("HostedCopyChangedPermissions");

	let Source = Root.join("script.sh");

	let Target = Root.join("nested").join("out.sh");

	std::fs::write(&Source, b"#!/bin/sh\necho hi\n").unwrap();

	std::fs::set_permissions(&Source, std::fs::Permissions::from_mode(0o755))
		.unwrap();

	assert!(Hosted::File::Writes::CopyChanged::Fn(&Source, &Target).expect("new copy"));

	assert_eq!(
		std::fs::metadata(&Target).unwrap().permissions().mode() & 0o777,
		0o755,
		"a new target inherits the source permissions"
	);

	std::fs::set_permissions(&Target, std::fs::Permissions::from_mode(0o600))
		.unwrap();

	std::fs::write(&Source, b"#!/bin/sh\necho changed\n").unwrap();

	assert!(
		Hosted::File::Writes::CopyChanged::Fn(&Source, &Target).expect("changed copy")
	);

	assert_eq!(
		std::fs::metadata(&Target).unwrap().permissions().mode() & 0o777,
		0o600,
		"an existing target keeps its own permissions"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Text_Refuses_Large_Invalid_Utf8_At_Absolute_Index() {
	let Root = crate::Support::Root::Fn("HostedCopyChangedInvalidLarge");

	let Source = Root.join("large-invalid.bin");

	let Target = Root.join("large-invalid-target.bin");

	let mut Bytes = vec![b'a'; 190_000];

	Bytes.push(0xFF);

	Bytes.extend_from_slice(b"tail");

	std::fs::write(&Source, &Bytes).unwrap();

	std::fs::write(&Target, b"keep").unwrap();

	match Hosted::File::Writes::CopyChanged::Text(&Source, &Target) {
		Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { Why, .. }) => {
			assert!(
				Why.contains("from index 190000"),
				"absolute UTF-8 index must span chunks: {Why}"
			);
		},

		Other => panic!("expected Not_Utf8, got {Other:?}"),
	}

	assert_eq!(std::fs::read(&Target).unwrap(), b"keep");

	let _ = std::fs::remove_dir_all(&Root);
}
