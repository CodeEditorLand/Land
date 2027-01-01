//! # LibraryStore::Knowledge::Container: one persisted Container<Subject: Kind> row
//!
//! ## Contract
//!
//! - `Container` rows `{ ID, Kind, Body, Status, Authority, Rule, Origin,
//!   Measure, Context, Channel, Link, Ability, View, Store, Layout, Wire,
//!   Shape, Facets, Provenance, SourceDigest }` MUST record one persisted
//!   Container row: the universal `Carrier::Container<Subject: Kind>`
//!   constructor with every canonical typed slot, its closed
//!   `Carrier::NoticeStatus::Enum`, typed facet rows, provenance and optional
//!   source digest.
//! - `ID`, `Kind` and `Provenance` MUST be non-empty; `SourceDigest` MUST be
//!   empty or 64 hex characters; every carried facet row MUST name this
//!   Container as its `Subject` when set and carry an id and a name.
//! - Rows MUST be declared through `Family!` (`Projection: "containers"`); a
//!   row not matching the declared fields MUST be refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - One owner per concept: Carrier owns the Container slots and closed enums;
//!   SurfaceDescriptor, Process and other subjects are projections of
//!   Container, never parallel rows.

Family! {

	Container,

	Schema: "Land.Knowledge.Container/dev",

	Table: Tabular::Storage::Table::Knowledge::Container::Const,

	Title: "Containers",

	Projection: "containers",

	Field {
		/// Stable Container/Notice identity.
		ID: String,

		/// Subject Kind label (`SurfaceDescriptor`, `Process`, ...).
		Kind: String,

		/// Typed body payload of the subject Kind.
		Body: String,

		/// Closed lifecycle status (`Carrier::NoticeStatus`).
		Status: Carrier::NoticeStatus::Enum,

		/// Authority label.
		Authority: String,

		/// Typed Rule slot row.
		Rule: Carrier::RuleFields,

		/// Typed Origin slot row.
		Origin: Carrier::OriginFields,

		/// Typed Measure slot row.
		Measure: Carrier::ContainerMeasure,

		/// Typed Context slot row.
		Context: Carrier::ContextFields,

		/// Typed Channel slot row (route/transport/delivery model).
		Channel: Carrier::Channel,

		/// Typed Link slot row.
		Link: Carrier::LinkFields,

		/// Typed Ability slot row.
		Ability: Carrier::AbilityFields,

		/// Typed View slot row.
		View: Carrier::ViewFields,

		/// Typed Store slot row.
		Store: Carrier::StoreFields,

		/// Typed Layout slot row.
		Layout: Carrier::LayoutFields,

		/// Typed Wire slot row.
		Wire: Carrier::WireFields,

		/// Typed Shape slot row.
		Shape: Carrier::ShapeFields,

		/// Typed canonical facet rows carried by this Container.
		Facets: Vec<Carrier::FacetRow::Struct>,

		/// Producing verb or binary.
		Provenance: String,

		/// SHA-256 of the derivation inputs, or empty.
		SourceDigest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Provenance.is_empty()

		{
			return Err(String::from(
				"a container needs an id, a kind and a provenance",
			));
		}

		if !Each.SourceDigest.is_empty()

			&& (Each.SourceDigest.len() != 64
				|| !Each
					.SourceDigest
					.bytes()
					.all(|Byte| Byte.is_ascii_hexdigit()))

		{
			return Err(format!(
				"container `{}` source digest must be 64 hex characters or empty",

				Each.ID
			));
		}

		for Facet in &Each.Facets {
			if Facet.ID.is_empty() || Facet.Name.is_empty() {
				return Err(format!(
					"container `{}` carries a facet without an id or a name",

					Each.ID
				));
			}

			if !Facet.Subject.is_empty() && Facet.Subject != Each.ID {
				return Err(format!(
					"container `{}` carries facet `{}` for subject `{}`",

					Each.ID, Facet.ID, Facet.Subject
				));
			}
		}

		Ok(())
	},

	Message: "every container names its id, kind, typed slots, closed status, facet rows and provenance",
}

/// Every Container row of one subject Kind label, in key order.
pub fn For_Kind(
	Store: &std::path::Path,

	Kind: &str,
) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?.into_iter().filter(|Each| Each.Kind == Kind).collect())
}
