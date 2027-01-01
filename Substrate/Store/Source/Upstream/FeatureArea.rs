//! # LibraryStore::Upstream::FeatureArea: the upstream feature and capability area taxonomy
//!
//! ## Contract
//!
//! - `FeatureArea` rows MUST record one upstream feature area of the pinned VS
//!   Code tree: `ID`, closed `Kind` (`WorkbenchArea`, `BuiltInExtension`,
//!   `ProductFeature`, `ApiNamespace`), `Name`, `Path`, `Module`, `Extension`,
//!   `ReachableIn`, `Capability`, `Evidence` and `Provenance`.
//! - The row key MUST be `ID` (`workbench:<area>`, `extension:<directory>`,
//!   `product:<key>`, `api:<namespace>`), so every consumer joins a feature to
//!   its contribution rows by provenance (`Module`/`Extension`/`ID`) instead of
//!   a hand map.
//! - A row without an id, with an unknown `Kind`, or without provenance MUST be
//!   refused.
//! - `Capability` carries a FeatureCore capability label only when the upstream
//!   row itself names one; Rest never invents a capability and leaves it empty
//!   for the Maintain classification to fill from the canonical registry.
//!
//! ## Limits
//!
//! - Upstream taxonomy only: ownership classification, per-profile coverage
//!   cells and the generated matrix live in `Maintain.FeatureCoverage`.

Family! {

	FeatureArea,

	Schema: "Land.Knowledge.FeatureArea/dev",

	Table: Tabular::Storage::Table::Upstream::FeatureArea::Const,

	Title: "FeatureAreas",

	Projection: "featureAreas",

	Key_Mode: Summary,

	Field {
		/// Stable feature area identity (`workbench:chat`, `extension:git`, ...).
		ID: String,

		/// Closed kind: `WorkbenchArea`, `BuiltInExtension`, `ProductFeature`
		/// or `ApiNamespace`.
		Kind: String,

		/// Display name (area directory, extension directory or product key).
		Name: String,

		/// Upstream path relative to the Editor root.
		#[serde(default)]
		Path: String,

		/// Workbench module prefix (`vs/workbench/contrib/<area>`) or domain.
		#[serde(default)]
		Module: String,

		/// Extension id or product extension list entry, when the area names one.
		#[serde(default)]
		Extension: String,

		/// Workbench entry sides that reach the area (`common`, `desktop`, `web`).
		#[serde(default)]
		ReachableIn: Vec<String>,

		/// FeatureCore capability label when the upstream row names one.
		#[serde(default)]
		Capability: String,

		/// Upstream evidence key (directory, manifest, product key or d.ts namespace).
		Evidence: String,

		/// Producing owner row (`Rest.Fact.Upstream.FeatureArea`).
		Provenance: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a feature area row needs an id"));
		}

		if !matches!(
			Each.Kind.as_str(),

			"WorkbenchArea" | "BuiltInExtension" | "ProductFeature" | "ApiNamespace"
		) {
			return Err(format!(
				"feature area `{}` has unknown kind `{}`",

				Each.ID, Each.Kind
			));
		}

		if Each.Evidence.is_empty() || Each.Provenance.is_empty() {
			return Err(format!(
				"feature area `{}` needs evidence and provenance",

				Each.ID
			));
		}

		Ok(())
	},

	Message: "every feature area row names its id, closed kind, evidence and provenance",
}

use std::path::Path;

use Tabular::Storage::Table;
