//! # LibraryStore::Knowledge::Concept: the store's model concepts, organised as rows
//!
//! ## Contract
//!
//! - `Concept` rows `{ ID, Title, Family, Source, Definition, Status, Digest }`
//!   MUST record one concept; `Status` is `Adopted`, `Partial` or `Planned`;
//!   `Digest` is SHA-256 over `ID|Title|Family|Source|Definition|Status`
//!   checked at write; `For_Family` MUST return one family's concepts;
//!   `Set_Digest` MUST seal the set.
//! - A concept without id, title, family, source or definition, a status
//!   outside the three, or a mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - Each concept has identity, owning family, reference graft, status and
//!   seal.
//! - `Generated/Concepts.rs` materialises the registry like every other table.

Family! {

	Concept,

	Schema: "Land.Knowledge.Concept/dev",

	Table: Tabular::Storage::Table::Model::Schema::Concept::Const,

	Title: "Concepts",

	Projection: "concepts",

	Key_Mode: Summary,

	Field {
		/// The concept id (`Reducer`, `Freeze`, ...).
		ID: String,

		/// The human title.
		Title: String,

		/// The Store family that implements the concept.
		Family: String,

		/// The `Reference` id the concept is grafted to.
		Source: String,

		/// One-line definition in Land's voice.
		Definition: String,

		/// `Adopted` | `Partial` | `Planned`.
		Status: String,

		/// SHA-256 over `ID|Title|Family|Source|Definition|Status`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Title.is_empty()

			|| Each.Family.is_empty()

			|| Each.Source.is_empty()

			|| Each.Definition.is_empty()

		{
			return Err(String::from(
				"a concept needs an id, title, family, source and definition",
			));
		}

		Operational::Seal::One_Of::Fn(
			"concept",

			&Each.ID,

			"status",

			&Each.Status,

			&["Adopted", "Partial", "Planned"],
		)?;

		Operational::Seal::Sealed::Fn(
			"concept",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every concept names its id, title, family, source, definition, status and digest",
}

#[path = "Concept/Digest_For.rs"]
pub mod Digest_For;

#[path = "Concept/Set_Digest.rs"]
pub mod Set_Digest;

#[path = "Concept/For_Family.rs"]
pub mod For_Family;

#[path = "Concept/Families_Without_Concept.rs"]
pub mod Families_Without_Concept;

#[path = "Concept/Fold.rs"]
pub mod Fold;

#[path = "Concept/Seal.rs"]
pub mod Seal;

#[path = "Concept/Defaults_Decl.rs"]
pub mod Defaults_Decl;

