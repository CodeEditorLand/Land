//! # LibraryStore::Produced_By: which tool produced an artefact, under which freeze
//!
//! ## Contract
//!
//! - `Produced_By` rows `{ ID, Artifact, Producer, Profile, Binary_Digest,
//!   Lock_Digest }` MUST record one produced artefact, its producer, profile,
//!   binary digest and lock digest; `For_Artifact` MUST return rows for one
//!   artefact.
//! - A row without id, artefact, producer or profile MUST be refused at write;
//!   a profile other than `debug` or `release` MUST be refused.
//!
//! ## Limits
//!
//! - Visibility is `Internal`: a build-process fact, not a runtime constant.
//! - `Host_Entry` owns placement, `Freeze`/`Lock` constants,
//!   `Artifact`/`Publish` publication; this owns the producer edge.

Family! {

	Produced_By,

	Schema: "Land.Knowledge.ProducedBy/dev",

	Table: Produced_By,

	Title: "ProducedBy",

	Projection: "produced_by",

	Visibility: Internal,

	Key_Mode: Summary,

	Field {
		/// The edge id (`Artifact/Producer`).
		ID: String,

		/// The artefact path (`Host_Entry.From`).
		Artifact: String,

		/// The producing verb or binary (`Rest server`, `Maintain Place`, `Build`).
		Producer: String,

		/// `debug` | `release`.
		Profile: String,

		/// SHA-256 of the producing binary.
		Binary_Digest: String,

		/// SHA-256 of the build variant's `Freeze` lock.
		Lock_Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Artifact.is_empty()

			|| Each.Producer.is_empty()

			|| Each.Profile.is_empty()

		{
			return Err(String::from(
				"a producer edge needs an id, an artefact, a producer and a profile",
			));
		}

		Operational::Seal::One_Of(
			"produced-by",

			&Each.ID,

			"profile",

			&Each.Profile,

			&["debug", "release"],
		)?;

		Ok(())
	},

	Message: "every producer edge names its id, artefact, producer, profile, binary digest and lock digest",
}

/// The producer edges of one artefact, ordered by `ID`.
pub fn For_Artifact(
	Store:&std::path::Path,

	Artifact:&str,
) -> Result<Vec<Type>, String> {

	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Artifact == Artifact)
		.collect();

	crate::Family::Sort_By(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

/// Record one producer edge: digest the producing binary from its bytes and
/// keep the variant's lock digest. The id is `Artifact/Producer`; a second
/// record for the same pair replaces the first, and the other rows survive.
pub fn Record(
	Store:&std::path::Path,

	Artifact:&str,

	Producer:&str,

	Profile:&str,

	Binary:&std::path::Path,

	Lock_Digest:&str,
) -> Result<Type, String> {

	let Digest = crate::Publish::Digest(Binary)?;

	let Row = Type {
		Artifact:Artifact.to_string(),

		Binary_Digest:Digest,

		ID:format!("{Artifact}/{Producer}"),

		Lock_Digest:Lock_Digest.to_string(),

		Producer:Producer.to_string(),

		Profile:Profile.to_string(),
	};

	let mut Rows = match Store.is_file() {
		true => Read(Store)?,

		false => Vec::new(),
	};

	match Rows.iter().position(|Each| Each.ID == Row.ID) {
		Some(At) => {
			Rows[At] = Row.clone();
		},

		None => {
			Rows.push(Row.clone());
		},
	}

	crate::Family::Sort_By(&mut Rows, |Each| Each.ID.clone());

	Write(Store, &Rows)?;

	Ok(Row)
}

/// The freeze lock digest for one variant, or the first non-`Build` lock when
/// the variant is empty, or empty when the store has no lock.
pub fn Lock_Digest(Store:&std::path::Path, Variant:&str) -> String {

	let Locks = S!(crate::Lock::Read(Store) |> Default);

	let Chosen = match Variant.is_empty() {
		true => None,

		false => Locks.iter().find(|Each| Each.Variant == Variant),
	};

	let Chosen = match Chosen {
		Some(Each) => Some(Each),

		None => Locks.iter().find(|Each| Each.Variant != "Build"),
	};

	match Chosen {
		Some(Each) => Each.Digest.clone(),

		None => String::new(),
	}
}
