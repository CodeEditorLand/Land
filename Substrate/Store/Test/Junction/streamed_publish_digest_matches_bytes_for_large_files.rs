//! # LibraryStore::Test::Junction::streamed_publish_digest_matches_bytes_for_large_files: streamed publish digest matches bytes for large files
//!
//! ## Contract
//!
//! - `Fn` pins the `streamed_publish_digest_matches_bytes_for_large_files` case
//!   as authored.

#[test]
fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-store-streamed-publish", "tree");

	let Bytes: Vec<u8> =
		(0..(3 * 64 * 1024 + 123)).map(|Index| (Index % 251) as u8).collect();

	let File = Root.join("large.bin");

	std::fs::write(&File, &Bytes).expect("large file");

	let Expected = Hosted::Digest::Bytes::Fn(&Bytes);

	assert_eq!(
		LibraryStore::Runtime::Publish::Digest::Fn(&File).expect("file digest"),
		Expected
	);

	let Tree =
		LibraryStore::Runtime::Publish::Digest::Fn(&Root).expect("tree digest");

	let mut Hasher = Hosted::Digest::Stream::DigestStream::New();

	Hasher.Update(b"large.bin");

	Hasher.Update(&[0]);

	Hasher.Update(Expected.as_bytes());

	Hasher.Update(&[0]);

	assert_eq!(Tree, Hasher.Finish());

	let _ = std::fs::remove_dir_all(&Root);
}
