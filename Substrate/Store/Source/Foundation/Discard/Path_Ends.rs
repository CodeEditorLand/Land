//! # LibraryStore::Foundation::Discard::Path_Ends: whether a syn path ends in a tail

/// Whether the path ends with the given segment names.
pub(in super::super) fn Fn(Path: &syn::Path, Tail: &[&str]) -> bool {
	let Count = Path.segments.len();

	if Count < Tail.len() {
		return false;
	}

	Path.segments
		.iter()
		.skip(Count - Tail.len())
		.zip(Tail.iter())
		.all(|(Segment, Name)| Segment.ident.to_string() == *Name)
}
