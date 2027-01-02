//! # Hosted::Derivation::Drift::Declaration: what one generator declares about its inputs, outputs, rows and certificate
//!
//! ## Contract
//!
//! - `Struct`: one generator declaration: `Root`, `Generator`, artifact `Label`,
//!   fresh `Outputs`, owned `Scopes`, declared `Inputs`, redb `Rows`,
//!   committed `Certificate` path, fresh `Fresh_Certificate` and derivation error
//!   `Findings`.
//! - `New` and the `With_*` method leaves build one declaration; `Verify`,
//!   `Verify_With`, `Verify_With_Cached` and `Verify_Cached` verify the full
//!   declaration (outputs and scopes, inputs, rows, derivation error findings
//!   and the committed certificate) through the shared `Verify_Pre_Certificate`
//!   helper.
//!
//! ## Limits
//!
//! - Read-only verification; never writes files, rows or certificates.

/// What one generator declares about its inputs, outputs, rows and certificate.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Land root every relative path resolves under.
	pub Root: PathBuf,

	/// Producer identity; `Regen` is the regeneration command on every finding
	/// and `Domain`/`ID` are the certificate authority.
	pub Generator: Generator,

	/// Noun used in artifact findings (for example `asset-table artifact`);
	/// empty means `artifact`.
	pub Label: String,

	/// Fresh rendered artifacts (absolute paths under `Root` + fresh text).
	pub Outputs: Vec<Artifact>,

	/// Root-relative output directories or globs owned by this generator;
	/// files under them that are not declared outputs are `ExtraOutput`.
	pub Scopes: Vec<String>,

	/// Declared input digest rows; re-digested through `Hosted::Digest::Tree`.
	pub Inputs: Vec<DigestRow>,

	/// Declared redb row sets compared with the store rows.
	pub Rows: Vec<RowSet>,

	/// Root-relative committed certificate path to verify structurally and
	/// against `Fresh_Certificate` through `Hosted::Provenance::Emit`.
	pub Certificate: Option<String>,

	/// Fresh engine certificate for the committed certificate comparison.
	pub Fresh_Certificate: Option<Certificate>,

	/// Error-severity findings of the derivation, folded into the report.
	pub Findings: Vec<DerivationFinding>,
}

pub mod Artifact_Label;

pub mod New;

pub mod Verify;

pub mod Verify_Cached;

pub mod Verify_Pre_Certificate;

pub mod Verify_With;

pub mod Verify_With_Cached;

pub mod With_Certificate;

pub mod With_Findings;

pub mod With_Fresh_Certificate;

pub mod With_Inputs;

pub mod With_Label;

pub mod With_Outputs;

pub mod With_Rows;

pub mod With_Scopes;

use std::path::PathBuf;

use crate::{
	Certificate::DigestRow,
	Derivation::{Artifact, Certificate, Finding as DerivationFinding},
	Provenance::Emit::Generator,
};

use super::RowSet::Struct as RowSet;
