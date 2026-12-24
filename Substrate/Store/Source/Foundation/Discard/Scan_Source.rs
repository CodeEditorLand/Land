//! # LibraryStore::Foundation::Discard::Scan_Source: count silent nulls and typed acks in Rust source

use syn::visit::Visit;

use super::Counter::Struct as Counter;
use super::Scan::Struct as Scan;

/// Counts silent null returns and typed null acks in Rust source.
pub fn Fn(Source:&str) -> Result<Scan, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("invalid Rust source: {}", Error))?;

	let mut Counter = Counter::default();

	Counter.visit_file(&File);

	Ok(Scan { Silent:Counter.Silent, Typed:Counter.Typed })
}
