//! # Carrier::Ontology::Migration::Rename: manifest-driven rename batch, propagation map, Pin_Upstream exemption and certificate
//!
//! ## Contract
//!
//! - `PropagationMap = Container<PropagationMapSubject>` is one typed rename
//!   propagation row built from a curated `CuratedEntry` row and its resolved
//!   derived `Inventory::DeclarationRow`:
//!   `PropagationMapFields::Struct { OldName, CanonicalName, Crate, Module,
//!   OldPath, NewPath, Renamed, Exempt }`; `Propagation_Map(&Curated, &Snapshot)`
//!   joins the curated rows with the derived inventory.
//! - `PinUpstream = Container<PinUpstreamSubject>` records the explicit
//!   upstream exemption (`File`, `Name`, `Rationale`); upstream declaration
//!   mirrors keep upstream names verbatim and are never renamed. `Is_Pinned`
//!   resolves an exemption.
//! - `RenameBatch = Container<RenameBatchSubject>` summarizes one rename batch:
//!   `Batch`, `Entries`, `Files`, `Tokens`, `Residual`, `Verified`;
//!   `Build_Rename_Batch` fails closed on a non-zero residual, and
//!   `Rename_Coverage` measures resolved tokens over total tokens as
//!   `ContainerCoverage`.
//! - `RenameCertificate = Container<RenameCertificateSubject>` is the typed
//!   rename certificate: `Batch`, `Files`, `Tokens`, `Residual`,
//!   `DeferredVerification`, `Verified`; `Verify_Certificate` refuses a
//!   certificate with residual > 0, Verified false or zero coverage.
//! - One canonical rename registry is the curated migration metadata joined
//!   with the derived inventory; no parallel rename table exists.
//!
//! ## Limits
//!
//! - Typed rows, projections and verification only; AST-aware module-scoped
//!   rename execution and the Maintain Validate gate stay with their owning
//!   tasks.

/// Rename propagation row body fields.
pub mod PropagationMapFields {
	/// One rename propagation row.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Old declared type name.
		pub OldName: String,

		/// Canonical target type name.
		pub CanonicalName: String,

		/// Owning crate name.
		pub Crate: String,

		/// Owning module path.
		pub Module: String,

		/// Source file path.
		pub OldPath: String,

		/// Canonical target path.
		pub NewPath: String,

		/// Whether the canonical name differs from the old name.
		pub Renamed: bool,

		/// Whether the row is an explicit Pin_Upstream exemption (upstream
		/// name kept verbatim).
		pub Exempt: bool,
	}
}

/// Validates one propagation row.
pub fn Validate_Propagation(
	Body: &PropagationMapFields::Struct,
) -> Result<(), String> {
	if Body.OldName.trim().is_empty() || Body.CanonicalName.trim().is_empty() {
		return Err(String::from(
			"rename-propagation: old and canonical names must not be empty",
		));
	}

	Ok(())
}

crate::Define_Container_Kind!(
	PropagationMapSubject,
	"PropagationMap",
	PropagationMapFields::Struct,
	Validate_Propagation
);

/// Typed rename propagation row: `PropagationMap =
/// Container<PropagationMapSubject>`.
pub type PropagationMap = crate::Container<PropagationMapSubject>;

/// Explicit Pin_Upstream exemption row body fields.
pub mod PinUpstreamFields {
	/// One upstream name exemption.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// File where the upstream name appears.
		pub File: String,

		/// Upstream name kept verbatim.
		pub Name: String,

		/// Why the upstream name is preserved.
		pub Rationale: String,
	}
}

/// Validates one Pin_Upstream exemption row.
pub fn Validate_Pin_Upstream(
	Body: &PinUpstreamFields::Struct,
) -> Result<(), String> {
	if Body.File.trim().is_empty() || Body.Name.trim().is_empty() {
		return Err(String::from(
			"pin-upstream: file and name must not be empty",
		));
	}

	Ok(())
}

crate::Define_Container_Kind!(
	PinUpstreamSubject,
	"PinUpstream",
	PinUpstreamFields::Struct,
	Validate_Pin_Upstream
);

/// Typed Pin_Upstream exemption row: `PinUpstream =
/// Container<PinUpstreamSubject>`.
pub type PinUpstream = crate::Container<PinUpstreamSubject>;

/// Builds one Pin_Upstream exemption row.
pub fn Pin_Upstream(File: &str, Name: &str, Rationale: &str) -> PinUpstream {
	PinUpstream::From_Body(
		format!("PinUpstream/{File}/{Name}"),
		PinUpstreamFields::Struct {
			File: File.to_string(),
			Name: Name.to_string(),
			Rationale: Rationale.to_string(),
		},
	)
}

/// Whether an upstream name is explicitly exempt in the given exemption rows.
pub fn Is_Pinned(Pins: &[PinUpstream], File: &str, Name: &str) -> bool {
	Pins.iter().any(|Each| Each.Body.File == File && Each.Body.Name == Name)
}

/// Explicit upstream declaration-mirror exemptions: upstream names stay
/// verbatim.
pub fn Upstream_Pins() -> Vec<PinUpstream> {
	vec![
		Pin_Upstream(
			"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts",
			"UriComponents",
			"Upstream VS Code declaration mirror emitted by Rest Declare; upstream name preserved verbatim",
		),
		Pin_Upstream(
			"Element/Wind/Source/Types/Rest/Generated/base/common/uri.d.ts",
			"UriDto",
			"Upstream VS Code declaration mirror emitted by Rest Declare; upstream name preserved verbatim",
		),
	]
}

/// Deferred verification commands recorded in rename certificates instead of
/// running them.
pub fn Deferred_Verification() -> Vec<String> {
	vec![
		String::from("cargo check -p Carrier --offline -j 2"),
		String::from("cargo check -p Maintain --tests --offline -j 2"),
		String::from("cargo check -p Mountain --offline -j 2"),
		String::from("cargo check -p Rest --offline -j 2"),
		String::from("cargo check -p Air --offline -j 2"),
		String::from("cargo check -p Wind --offline -j 2"),
		String::from("cargo check -p Sky --offline -j 2"),
		String::from("cargo check -p Cocoon --offline -j 2"),
		String::from("cargo test -p Carrier --test Ontology --offline -j 2"),
		String::from(
			"Maintain Codegen regeneration check for CrossLanguage/uri.d.ts/SourceControlManagement.d.ts",
		),
	]
}

/// Verifies propagation rows: non-empty identities, canonical names present,
/// unique identities and exemption parity with Pin_Upstream.
pub fn Verify_Propagation(Rows: &[PropagationMap]) -> Result<(), String> {
	let Pins = Upstream_Pins();

	let mut Seen: Vec<&str> = Vec::new();

	for Row in Rows {
		Row.Validate()?;

		if Row.NoticeID.trim().is_empty() {
			return Err(String::from(
				"rename-propagation: identity must not be empty",
			));
		}

		if Seen.contains(&Row.NoticeID.as_str()) {
			return Err(format!(
				"rename-propagation: duplicate row `{}`",
				Row.NoticeID
			));
		}

		Seen.push(Row.NoticeID.as_str());

		let Pinned = Is_Pinned(&Pins, &Row.Body.OldPath, &Row.Body.OldName);

		if Row.Body.Exempt != Pinned {
			return Err(format!(
				"rename-propagation: row `{}` exemption does not match Pin_Upstream",
				Row.NoticeID
			));
		}

		if Row.Body.Renamed && Row.Body.OldName == Row.Body.CanonicalName {
			return Err(format!(
				"rename-propagation: row `{}` marked renamed with identical names",
				Row.NoticeID
			));
		}
	}

	Ok(())
}

/// Rename batch row body fields.
pub mod RenameBatchFields {
	/// One rename batch summary.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Batch identity.
		pub Batch: String,

		/// Number of manifest entries in the batch.
		pub Entries: u64,

		/// Number of distinct files touched.
		pub Files: u64,

		/// Number of tokens to rewrite.
		pub Tokens: u64,

		/// Residual unrenamed tokens (must be zero for Verified).
		pub Residual: u64,

		/// Whether the batch is verified (residual zero and positive
		/// coverage).
		pub Verified: bool,
	}
}

/// Validates one rename batch row.
pub fn Validate_Rename_Batch(
	Body: &RenameBatchFields::Struct,
) -> Result<(), String> {
	if Body.Batch.trim().is_empty() {
		return Err(String::from("rename-batch: batch must not be empty"));
	}

	if Body.Residual > Body.Tokens {
		return Err(String::from("rename-batch: residual exceeds tokens"));
	}

	if Body.Verified && Body.Residual != 0 {
		return Err(String::from(
			"rename-batch: verified batch must have zero residual",
		));
	}

	Ok(())
}

crate::Define_Container_Kind!(
	RenameBatchSubject,
	"RenameBatch",
	RenameBatchFields::Struct,
	Validate_Rename_Batch
);

/// Typed rename batch row: `RenameBatch = Container<RenameBatchSubject>`.
pub type RenameBatch = crate::Container<RenameBatchSubject>;

/// Rename certificate row body fields.
pub mod RenameCertificateFields {
	/// One rename certificate.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Batch identity.
		pub Batch: String,

		/// Files touched by the batch.
		pub Files: u64,

		/// Tokens rewritten by the batch.
		pub Tokens: u64,

		/// Residual unrenamed tokens.
		pub Residual: u64,

		/// Deferred verification commands recorded instead of running them.
		pub DeferredVerification: Vec<String>,

		/// Whether the certificate is verified.
		pub Verified: bool,
	}
}

/// Validates one rename certificate row.
pub fn Validate_Rename_Certificate(
	Body: &RenameCertificateFields::Struct,
) -> Result<(), String> {
	if Body.Batch.trim().is_empty() {
		return Err(String::from(
			"rename-certificate: batch must not be empty",
		));
	}

	if Body.Verified && Body.Residual != 0 {
		return Err(String::from(
			"rename-certificate: verified certificate must have zero residual",
		));
	}

	Ok(())
}

crate::Define_Container_Kind!(
	RenameCertificateSubject,
	"RenameCertificate",
	RenameCertificateFields::Struct,
	Validate_Rename_Certificate
);

/// Typed rename certificate row: `RenameCertificate =
/// Container<RenameCertificateSubject>`.
pub type RenameCertificate = crate::Container<RenameCertificateSubject>;

/// Projects one curated row and its resolved derived declaration into a typed
/// propagation row.
pub fn Propagation_Of(
	Entry: &CuratedEntry::Struct,
	Declaration: &Inventory::DeclarationRow::Struct,
) -> PropagationMap {
	let Old_Path = Declaration.Path.as_str();

	let Exempt = Is_Pinned(&Upstream_Pins(), Old_Path, Entry.Old_Name());

	PropagationMap::From_Body(
		format!("Propagation/{}", Entry.ID),
		PropagationMapFields::Struct {
			OldName: Entry.Old_Name().to_string(),
			CanonicalName: Entry.CanonicalName.to_string(),
			Crate: Declaration.Crate.clone(),
			Module: Declaration.Module.clone(),
			OldPath: Declaration.Path.clone(),
			NewPath: Entry
				.NewPath
				.unwrap_or(Old_Path)
				.to_string(),
			Renamed: Entry.Is_Renamed(),
			Exempt,
		},
	)
}

/// Joins the curated rows with one derived inventory snapshot and projects the
/// resolved rows into typed propagation rows. Unresolved Removed/Deprecated rows
/// are omitted; every other unresolved row or pin fails.
pub fn Propagation_Map(
	Curated: &[CuratedEntry::Struct],
	Snapshot: &Inventory::Snapshot::Struct,
) -> Result<Vec<PropagationMap>, String> {
	Snapshot.Validate()?;

	let Resolved = Inventory::Resolve::Fn(Curated, Snapshot)?;

	let mut Out: Vec<PropagationMap> = Vec::new();

	for (Entry, Match) in Curated.iter().zip(Resolved.iter()) {
		if let Some(Index) = Match {
			Out.push(Propagation_Of(Entry, &Snapshot.Declarations[*Index]));
		}
	}

	Ok(Out)
}

/// Builds one rename batch summary over propagation rows; fails closed on a
/// non-zero residual.
pub fn Build_Rename_Batch(
	Batch: &str,
	Rows: &[PropagationMap],
	Tokens: u64,
	Residual: u64,
) -> Result<RenameBatch, String> {
	if Residual > 0 {
		return Err(format!(
			"rename-batch: batch `{Batch}` has residual {Residual}"
		));
	}

	let mut Files: Vec<&str> = Vec::new();

	for Row in Rows {
		if Row.Validate().is_err() {
			return Err(format!(
				"rename-batch: invalid propagation row `{}`: {}",
				Row.NoticeID,
				Row.Validate().err().unwrap_or_default()
			));
		}
		if !Files.contains(&Row.Body.OldPath.as_str()) {
			Files.push(&Row.Body.OldPath);
		}
	}

	let Row = RenameBatch::From_Body(
		format!("RenameBatch/{Batch}"),
		RenameBatchFields::Struct {
			Batch: Batch.to_string(),
			Entries: Rows.len() as u64,
			Files: Files.len() as u64,
			Tokens,
			Residual,
			Verified: Residual == 0 && Tokens > 0,
		},
	);

	Row.Validate()?;

	Ok(Row)
}

/// Coverage of resolved rename tokens over total tokens as canonical
/// ContainerCoverage.
pub fn Rename_Coverage(
	Batch: &RenameBatch,
) -> Result<crate::ContainerCoverage, crate::ContainerMeasureError> {
	let Total = if Batch.Body.Tokens == 0 { 1 } else { Batch.Body.Tokens };

	let Resolved = Batch.Body.Tokens.saturating_sub(Batch.Body.Residual);

	crate::New_Coverage(
		"Rename:Coverage",
		crate::ContainerCount::New(Resolved),
		crate::ContainerCount::New(Total),
	)
}

/// Builds the typed rename certificate from a verified batch and its deferred
/// verification commands.
pub fn Rename_Certificate(
	Batch: &RenameBatch,
	Deferred: Vec<String>,
) -> RenameCertificate {
	RenameCertificate::From_Body(
		format!("RenameCertificate/{}", Batch.Body.Batch),
		RenameCertificateFields::Struct {
			Batch: Batch.Body.Batch.clone(),
			Files: Batch.Body.Files,
			Tokens: Batch.Body.Tokens,
			Residual: Batch.Body.Residual,
			DeferredVerification: Deferred,
			Verified: Batch.Body.Verified,
		},
	)
}

/// Verifies one rename certificate; fails closed on residual tokens, unverified
/// state or zero coverage.
pub fn Verify_Certificate(
	Certificate: &RenameCertificate,
) -> Result<(), String> {
	Certificate.Validate()?;

	if !Certificate.Body.Verified {
		return Err(format!(
			"rename-certificate: batch `{}` is not verified",
			Certificate.Body.Batch
		));
	}

	if Certificate.Body.Residual != 0 {
		return Err(format!(
			"rename-certificate: batch `{}` has residual {}",
			Certificate.Body.Batch, Certificate.Body.Residual
		));
	}

	if Certificate.Body.Tokens == 0 {
		return Err(format!(
			"rename-certificate: batch `{}` has zero tokens",
			Certificate.Body.Batch
		));
	}

	Ok(())
}

/// Manifest-driven rename batch over supplied propagation rows: verifies
/// propagation rows and fails closed on residual.
pub fn Generate_Rename_Batch(
	Batch: &str,
	Rows: &[PropagationMap],
	Tokens: u64,
	Residual: u64,
) -> Result<RenameBatch, String> {
	Verify_Propagation(Rows)?;

	Build_Rename_Batch(Batch, Rows, Tokens, Residual)
}

/// Manifest-driven rename certificate over supplied propagation rows: builds a
/// verified batch, records deferred verification and checks coverage.
pub fn Generate_Rename_Certificate(
	Batch: &str,
	Rows: &[PropagationMap],
	Tokens: u64,
	Residual: u64,
) -> Result<RenameCertificate, String> {
	let Batch = Generate_Rename_Batch(Batch, Rows, Tokens, Residual)?;

	let Certificate = Rename_Certificate(&Batch, Deferred_Verification());

	Verify_Certificate(&Certificate)?;

	if Rename_Coverage(&Batch).is_err() {
		return Err(String::from("rename-coverage: failed"));
	}

	Ok(Certificate)
}

use super::CuratedEntry;
use super::Inventory;
