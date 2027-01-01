//! # LibraryStore::Upstream::EffectClaimSnapshot: parity snapshot of the Land effect-claim policy
//!
//! ## Contract
//!
//! - `EffectClaimSnapshot` rows MUST record one published snapshot of the Land
//!   wire/domain-policy EffectClaim table: its stable `Key`
//!   (`Rest.Fact.EffectClaims`), the upstream `Version`/`Digest` provenance it
//!   was classified against, the `SourceDigest` of the policy inputs, the
//!   stable `RowDigest` of the sorted claim row lines, the parity counts
//!   (`Total`, `Exact`, `MainThread`) and the origin counts (`ProtocolMethod`,
//!   `ApiDeclaration`, `LandPolicy`, `Unknown`), plus the classification
//!   `Findings` observed for the snapshot.
//! - The row key MUST be `Key`.
//! - A row without a key MUST be refused.
//!
//! ## Limits
//!
//! - A summary/provenance projection only; the claim rows stay in
//!   `Store::Upstream::EffectClaim` and no claim list is duplicated here.

/// One parity/classification finding recorded in an effect-claim snapshot.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct EffectClaimSnapshotFinding {
	/// Finding code (`effect-claim-unclassified`, ...).
	pub Code: String,

	/// Finding subject (`<domain>:<method>`).
	pub Subject: String,

	/// Finding detail text.
	pub Detail: String,
}

Family! {

	EffectClaimSnapshot,

	Schema: "Land.Knowledge.EffectClaimSnapshot/dev",

	Table: Tabular::Storage::Table::Upstream::EffectClaimSnapshot::Const,

	Title: "EffectClaimSnapshots",

	Projection: "effectClaimSnapshot",

	Key_Mode: Summary,

	Field {
		/// Stable metadata key (`Rest.Fact.EffectClaims`).
		Key: String,

		/// Upstream product version the snapshot was classified against.
		Version: String,

		/// Upstream source tree digest the snapshot was classified against.
		Digest: String,

		/// Semantic digest of the declared Land policy inputs.
		SourceDigest: String,

		/// Stable digest of the sorted claim row lines.
		RowDigest: String,

		/// Total claim rows.
		Total: usize,

		/// Exact claim rows.
		Exact: usize,

		/// Rows of the `MainThread` domain.
		MainThread: usize,

		/// Rows whose authoritative origin is a protocol method.
		ProtocolMethod: usize,

		/// Rows whose authoritative origin is a declared vscode API.
		ApiDeclaration: usize,

		/// Rows whose authoritative origin is Land policy or a resolved wire.
		LandPolicy: usize,

		/// Exact rows that match no upstream fact and no wire.
		Unknown: usize,

		/// Classification findings observed for the snapshot.
		#[serde(default)]
		Findings: Vec<EffectClaimSnapshotFinding>,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from(
				"an effect-claim snapshot needs a key",
			));
		}

		Ok(())
	},

	Message: "every effect-claim snapshot names its key, upstream provenance, row digest and parity counts",
}

/// Active snapshot row key.
pub const Active_Key: &str = "Rest.Fact.EffectClaims";

/// Read the active effect-claim snapshot row.
///
/// # Errors
///
/// Returns a message when the snapshot row is absent or the table cannot be
/// read.
pub fn Read_Current(Store: &std::path::Path) -> Result<Type, String> {
	let Rows = Read(Store)?;

	Rows
		.into_iter()
		.find(|Each| Each.Key == Active_Key)
		.ok_or_else(|| {
			String::from(
				"effect-claim snapshot row is absent from the store; run `Rest Inspect Fact`",
			)
		})
}

use std::path::Path;

use Tabular::Storage::Table;
