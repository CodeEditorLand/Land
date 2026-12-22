//! # LibraryStore::Spec: what is required of the store itself
//!
//! ## Contract
//!
//! - Each requirement MUST name a subject and a gate and project to
//!   `Substrate/Store/Model/Requirement.md`.
//! - A requirement without a subject or gate MUST be refused by
//!   `Requirement::Write` and this table; a projection no longer matching the
//!   declaration MUST fail `Model::Gate` by name.
//!
//! ## Limits
//!
//! - Helper crates and the build system are dog-fooded by the same loop:
//!   requirement, gate, receipt.
//! - No folklore requirements outside the store.

use std::path::{Path, PathBuf};

use crate::{Model, Requirement};

/// One requirement of the store, declared with its gate.
pub struct Spec {

	pub ID:&'static str,

	pub Subject:&'static str,

	pub Predicate:&'static str,

	pub Expected:&'static str,

	pub Gate:&'static str,
}

/// The store's requirements, each gated by a real test or check.
pub const All:&[Spec] = &[
	Spec {

		Expected:"Write then Read returns the rows",

		Gate:"cargo test -p Store",

		ID:"Service_Roundtrip",

		Predicate:"RoundTrip",

		Subject:"Substrate/Store::Service",
	},

	Spec {

		Expected:"refusal names both majors",

		Gate:"a_record_from_an_older_schema_is_refused",

		ID:"Schema_Refusal",

		Predicate:"Refuses_Older_Schema",

		Subject:"Substrate/Store::Ask",
	},

	Spec {

		Expected:"stale bytes are waiting with digest mismatch",

		Gate:"a_tree_changed_after_publish_does_not_satisfy_a_need",

		ID:"Verify_Before_Use",

		Predicate:"Digest_Verified",

		Subject:"Substrate/Store::Poll",
	},

	Spec {

		Expected:"another projection survives a write",

		Gate:"service_metadata_is_keyed_by_projection",

		ID:"Metadata_Per_Projection",

		Predicate:"Keyed_By_Projection",

		Subject:"Substrate/Store::Metadata",
	},

	Spec {

		Expected:"Services, Claims, Artefacts in one open",

		Gate:"snapshot_loads_every_table_in_one_open",

		ID:"Snapshot_One_Open",

		Predicate:"Loads_All_Tables",

		Subject:"Substrate/Store::Snapshot",
	},

	Spec {

		Expected:"addresses are repo-relative and inside Land",

		Gate:"publishing_an_address_outside_the_land_root_is_refused",

		ID:"Address_Repo_Relative",

		Predicate:"Refuses_Outside_Root",

		Subject:"Substrate/Store::Address",
	},

	Spec {

		Expected:"Capability/<Id> rail exists; a Cfg subscription names its \
		          flag; Reduce is pure and idempotent",

		Gate:"cargo test -p Store",

		ID:"Rail_Coverage",

		Predicate:"Every_Compiled_Capability_Has_Rail_And_Cfg_Subscription",

		Subject:"Substrate/Store::Rail",
	},

	Spec {

		Expected:"Compiled capability absent from a composition => its \
		          tokens, route ids and handler names are forbidden; \
		          Scan_Binary names any hit",

		Gate:"cargo test -p Store",

		ID:"Compiled_Absence",

		Predicate:"Absent_Capability_Is_Forbidden_In_Binary",

		Subject:"Substrate/Store::Manifest",
	},

	Spec {

		Expected:"command -> handler, owner and required capability (empty \
		          when always present)",

		Gate:"cargo test -p Store",

		ID:"Route_Ownership",

		Predicate:"Every_Route_Names_Owner_Handler_Capability",

		Subject:"Substrate/Store::Route",
	},

	Spec {

		Expected:"every transition names a guard; Advance refuses an event \
		          with no transition",

		Gate:"cargo test -p Store",

		ID:"Machines_Declared",

		Predicate:"Transitions_Gated",

		Subject:"Substrate/Store::Machine",
	},

	Spec {

		Expected:"path, before/after digest, the predicate (what the owner \
		          requested), gate and verdict in the Change journal",

		Gate:"store change",

		ID:"Source_Change_Recorded",

		Predicate:"Every_Landed_Edit_Is_A_Row",

		Subject:"Substrate/Store::Change",
	},

	Spec {

		Expected:"no domain-specific decorator or channel grammar in Store \
		          code",

		Gate:"cargo test -p Store",

		ID:"No_Domain_Names",

		Predicate:"No_Domain_Knowledge",

		Subject:"Substrate/Store",
	},
];

/// The requirement records for this declaration.
pub fn Record() -> Vec<Requirement::Type> {

	All.iter()
		.map(|Each| {
			Requirement::Type {
				Element:String::from("Store"),

				Expected:Each.Expected.to_string(),

				Gate:Each.Gate.to_string(),

				ID:Each.ID.to_string(),

				Predicate:Each.Predicate.to_string(),

				Source:String::from("plan:Store:Requirement"),

				Status:String::from("Declared"),

				Subject:Each.Subject.to_string(),
			}
		})
		.collect()
}

/// Render and write `Substrate/Store/Model/Requirement.md`.
pub fn Emit(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {

	let Row = Record();

	Projective::File::Write(
		CrateDir,

		"Requirement.md",

		&Model::Requirement("Store", Revision, &Row),
	)
}
