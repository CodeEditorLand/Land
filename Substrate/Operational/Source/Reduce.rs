//! # Operational::Reduce: in-memory reducers over record lists
//!
//! ## Contract
//!
//! - `By_Key` MUST sort and dedup by key; the referrer-count reducer MUST count
//!   distinct referrers excluding the declaring file; both MUST be pure
//!   functions over the given slice.
//! - The same rows MUST always reduce to the same bytes.
//!
//! ## Limits
//!
//! - In-memory only; no I/O.
//! - One generic reducer owns ordering and dedup for every fact.

/// Sort rows by a key and drop adjacent duplicates with the same key.
pub fn By_Key<T, K:Ord + PartialEq, F:Fn(&T) -> K>(
	Row:Vec<T>,

	Key:F,
) -> Vec<T> {

	let mut Out = Row;

	Out.sort_by(|A, B| Key(A).cmp(&Key(B)));

	Out.dedup_by(|A, B| Key(A) == Key(B));

	Out
}

/// How many distinct files in `Files` reference the name, excluding the
/// declaring file itself. The caller selects the file set for a name; the
/// reducer stays independent of the map type the caller uses.
pub fn Referrers<I, S>(Files:I, Own:&str) -> usize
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
