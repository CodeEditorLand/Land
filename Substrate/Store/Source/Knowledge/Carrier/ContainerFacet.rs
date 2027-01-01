//! # LibraryStore::Knowledge::ContainerFacet: one persisted canonical FacetRow
//!
//! ## Contract
//!
//! - `ContainerFacet` rows `{ Facet }` MUST record one canonical
//!   `Carrier::FacetRow::Struct`: identity, closed `NoticeFacet` family,
//!   subject Container, name, value, source, provenance and portable weight;
//!   the row key is `Facet.ID`.
//! - `Facet.ID`, `Facet.Subject`, `Facet.Name` and `Facet.Provenance` MUST be
//!   non-empty.
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_facets"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - One canonical facet model: Carrier owns `FacetRow`; no parallel facet
//!   descriptor, facet table or facet cache exists.

Family! {

	ContainerFacet,

	Schema: "Land.Knowledge.ContainerFacet/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerFacet::Const,

	Title: "ContainerFacets",

	Projection: "container_facets",

	Field {
		/// Canonical typed facet row (closed NoticeFacet family).
		Facet: Carrier::FacetRow::Struct,
	},

	Key: |Each: &Type| Each.Facet.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Facet.ID.is_empty()

			|| Each.Facet.Subject.is_empty()

			|| Each.Facet.Name.is_empty()

			|| Each.Facet.Provenance.is_empty()

		{
			return Err(String::from(
				"a container facet needs an id, subject, name and provenance",
			));
		}

		Ok(())
	},

	Message: "every container facet names its id, closed facet family, subject, name, value, source, provenance and weight",
}
