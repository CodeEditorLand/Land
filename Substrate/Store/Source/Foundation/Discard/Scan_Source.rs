//! # LibraryStore::Foundation::Discard::Scan_Source: count silent nulls and typed acks in Rust source

/// Counts silent null returns and typed null acks in Rust source.
pub fn Fn(Source: &str) -> Result<Scan, String> {
	let File = S!((syn::parse_file(Source)) |> Context("invalid Rust source"))?;

	let mut Counter = Counter::default();

	Counter.visit_file(&File);

	Ok(Scan { Silent: Counter.Silent, Typed: Counter.Typed })
}

use syn::visit::Visit;

use super::{Counter::DiscardCounter as Counter, Scan::DiscardScan as Scan};
