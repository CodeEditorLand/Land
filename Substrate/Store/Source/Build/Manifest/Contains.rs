//! # LibraryStore::Build::Manifest::Contains

use super::*;

pub(super) fn Fn(Bytes:&[u8], Needle:&str) -> bool {
	let Needle = Needle.as_bytes();

	!Needle.is_empty() && Bytes.windows(Needle.len()).any(|Each| Each == Needle)
}
