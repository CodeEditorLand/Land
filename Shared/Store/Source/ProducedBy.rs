//! # Store::Produced_By: which tool produced an artefact, under which freeze
//!
//! ## What this is
//!
//! `Produced_By` rows: `{ Id, Artifact, Producer, Profile, Binary_Digest,
//! Lock_Digest }` - one record per produced artefact: the artefact path
//! (matching a `Host_Entry.From`), the producer verb or binary (`Rest server`,
//! `Maintain Place`, `Build`), the profile (`debug` | `release`), the digest of
//! the producing binary, and the `Lock` digest of the build variant it ran
//! under. `For_Artifact(Store, Artifact)` returns the rows for one artefact.
//!
//! ## Why it exists
//!
//! `Host_Entry` says where each artefact goes in the product; `Freeze`/`Lock`
//! say what constants a variant froze; `Artifact`/`Publish` say what was
//! published. The missing edge was the producer: which binary built
//! `Element/Rest/Target/Microsoft/VSCode/out/vs` or `Sky/Target/product.json`,
//! at which profile, and under which freeze lock. A ready `.app` can then
//! answer for each dependency "which code produced this, under which lock, and
//! do the bytes match" (artifact digest + placement + lock + commitlog).
//! Visibility is `Internal`: a build-process fact, not a runtime constant.
//!
//! ## What it refuses
//!
//! - A row without id, artefact, producer or profile: refused at write.
//! - A profile other than `debug` or `release`: refused at write.

Family! {

	Produced_By,

	Schema: "Land.Knowledge.ProducedBy/dev",

	Table: Produced_By,

	Title: "ProducedBy",

	Projection: "produced_by",

	Visibility: Internal,

	Keys: Summary,

	Fields {
		/// The edge id (`Artifact/Producer`).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Artifact.is_empty()

			|| Each.Producer.is_empty()

			|| Each.Profile.is_empty()

		{
			return Err(String::from(
				"a producer edge needs an id, an artefact, a producer and a profile",
			));
		}

		if !matches!(Each.Profile.as_str(), "debug" | "release") {
			return Err(format!(
				"a producer profile is debug or release (got `{}`)",

				Each.Profile
			));
		}

		Ok(())
	},

	Message: "every producer edge names its id, artefact, producer, profile, binary digest and lock digest",
}

/// The producer edges of one artefact, ordered by `Id`.
pub fn For_Artifact(
	Store:&std::path::Path,

	Artifact:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Artifact == Artifact)
		.collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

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
		Id:format!("{Artifact}/{Producer}"),

		Artifact:Artifact.to_string(),

		Producer:Producer.to_string(),

		Profile:Profile.to_string(),

		Binary_Digest:Digest,

		Lock_Digest:Lock_Digest.to_string(),
	};

	let mut Rows = match Store.is_file() {
		true => Read(Store)?,

		false => Vec::new(),
	};

	match Rows.iter().position(|Each| Each.Id == Row.Id) {
		Some(At) => {
			Rows[At] = Row.clone();
		},

		None => {
			Rows.push(Row.clone());
		},
	}

	Rows.sort_by(|A, B| A.Id.cmp(&B.Id));

	Write(Store, &Rows)?;

	Ok(Row)
}

/// The freeze lock digest for one variant, or the first non-`Build` lock when
/// the variant is empty, or empty when the store has no lock.
pub fn Lock_Digest(Store:&std::path::Path, Variant:&str) -> String {
	let Locks = crate::Lock::Read(Store).unwrap_or_default();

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
