//! # Hosted::Digest::Certificate_Rows: SHA-256 of sorted certificate digest rows
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> String`: SHA-256 over the rows sorted by `(Path, Kind,
//!   SHA256, Bytes, Policy)`; the material is `land.stage-rows/1\0` plus, for
//!   each sorted row, `Path` NUL `Kind` NUL `SHA256` NUL `Bytes` big-endian
//!   64-bit NUL `Policy` NUL.
//! - `MUST` keep that exact encoding: it is the certificate section-root fold
//!   behind `Hosted::Certificate::Current_Section_Root::Fn` and no committed
//!   certificate or section identity may change because of it.
//! - `MUST` be order-independent over the input rows: the same row set in any
//!   order produces the same digest.
//!
//! ## Limits
//!
//! - Rows only; row freshness and file/tree/glob digests stay with
//!   `Hosted::Certificate` and `Hosted::Digest::Tree`.

/// SHA-256 of certificate digest rows in sorted order.
pub fn Fn(Rows: &[crate::Certificate::DigestRow]) -> String {
	let mut Sorted: Vec<&crate::Certificate::DigestRow> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| {
		(&Left.Path, &Left.Kind, &Left.SHA256, Left.Bytes, &Left.Policy).cmp(&(
			&Right.Path,
			&Right.Kind,
			&Right.SHA256,
			Right.Bytes,
			&Right.Policy,
		))
	});

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land.stage-rows/1\0");

	for Row in Sorted {
		Material.extend_from_slice(Row.Path.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.Kind.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.SHA256.as_bytes());

		Material.push(0);

		Material.extend_from_slice(&Row.Bytes.to_be_bytes());

		Material.push(0);

		Material.extend_from_slice(Row.Policy.as_bytes());

		Material.push(0);
	}

	super::Bytes::Fn(&Material)
}
