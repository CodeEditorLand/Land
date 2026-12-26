//! # Operational::Reduce::Referrers: count distinct referrers
//!
//! ## Contract
//!
//! - `Fn(Files, Own) -> usize` MUST count distinct files in `Files` that
//!   reference the name, excluding the declaring file itself.
//!
//! ## Limits
//!
//! - Independent of the map type the caller uses.

/// How many distinct files in `Files` reference the name, excluding the
/// declaring file itself. The caller selects the file set for a name; the
/// reducer stays independent of the map type the caller uses.
pub fn Fn<I, S>(Files:I, Own:&str) -> usize
where
	I: IntoIterator<Item = S>,

	S: AsRef<str>, {

	let mut Seen = std::collections::BTreeSet::new();

	for File in Files {
		let Name = File.as_ref();

		if Name != Own {
			Seen.insert(Name.to_string());
		}
	}

	Seen.len()
}
