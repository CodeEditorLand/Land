//! # Store::Requirements: what is required of the store itself
//!
//! ## What this is
//!
//! The store's own requirement declaration: the invariants a consumer relies
//! on, each with the gate that decides it, projected to
//! `Shared/Store/Model/Requirements.md`.
//!
//! ## Why it exists
//!
//! Requirements are not only for Element projections. The helper crates and the
//! build system are dog-fooded by the same loop: a declared requirement, a
//! named gate, a receipt - so what is required of the helpers is a procedural
//! log too, not folklore.
//!
//! ## What it refuses
//!
//! - A requirement without a subject or a gate: `Requirement::Write` and this
//!   table keep every row named and gated.
//! - A projection that no longer matches the declaration: `Model::Gate` fails
//!   by name.

use std::path::{Path, PathBuf};

use crate::{Model, Requirement};

/// One requirement of the store, declared with its gate.
pub struct Spec {

	pub Id:&'static str,

	pub Subject:&'static str,

	pub Predicate:&'static str,

	pub Expected:&'static str,

	pub Gate:&'static str,
}

/// The store's requirements, each gated by a real test or check.
pub const Specs:&[Spec] = &[
	Spec {

		Id:"Service_Roundtrip",

		Subject:"Shared/Store::Service",

		Predicate:"RoundTrip",

		Expected:"Write then Read returns the rows",

		Gate:"cargo test -p Store",
	},

	Spec {

		Id:"Schema_Refusal",

		Subject:"Shared/Store::Ask",

		Predicate:"Refuses_Older_Schema",

		Expected:"refusal names both majors",

		Gate:"a_record_from_an_older_schema_is_refused",
	},

	Spec {

		Id:"Verify_Before_Use",

		Subject:"Shared/Store::Poll",

		Predicate:"Digest_Verified",

		Expected:"stale bytes are waiting with digest mismatch",

		Gate:"a_tree_changed_after_publish_does_not_satisfy_a_need",
	},

	Spec {

		Id:"Metadata_Per_Projection",

		Subject:"Shared/Store::Metadata",

		Predicate:"Keyed_By_Projection",

		Expected:"another projection survives a write",

		Gate:"service_metadata_is_keyed_by_projection",
	},

	Spec {

		Id:"Snapshot_One_Open",

		Subject:"Shared/Store::Snapshot",

		Predicate:"Loads_All_Tables",

		Expected:"Services, Claims, Artefacts in one open",

		Gate:"snapshot_loads_every_table_in_one_open",
	},

	Spec {

		Id:"Address_Repo_Relative",

		Subject:"Shared/Store::Address",

		Predicate:"Refuses_Outside_Root",

		Expected:"addresses are repo-relative and inside Land",

		Gate:"publishing_an_address_outside_the_land_root_is_refused",
	},

	Spec {

		Id:"Single_Emitter",

		Subject:"Shared/Store::Derive",

		Predicate:"One_Emitter",

		Expected:"tokens and text agree",

		Gate:"the_projection_says_what_the_macro_says",
	},

	Spec {

		Id:"Rail_Coverage",

		Subject:"Shared/Store::Rail",

		Predicate:"Every_Compiled_Capability_Has_Rail_And_Cfg_Subscription",

		Expected:"Capability/<Id> rail exists; a Cfg subscription names its \
		          flag; Reduce is pure and idempotent",

		Gate:"cargo test -p Store",
	},

	Spec {

		Id:"Compiled_Absence",

		Subject:"Shared/Store::Manifest",

		Predicate:"Absent_Capability_Is_Forbidden_In_Binary",

		Expected:"Compiled capability absent from a composition => its \
		          tokens, route ids and handler names are forbidden; \
		          Scan_Binary names any hit",

		Gate:"cargo test -p Store",
	},

	Spec {

		Id:"Route_Ownership",

		Subject:"Shared/Store::Route",

		Predicate:"Every_Route_Names_Owner_Handler_Capability",

		Expected:"command -> handler, owner and required capability (empty \
		          when always present)",

		Gate:"cargo test -p Store",
	},

	Spec {

		Id:"Machines_Declared",

		Subject:"Shared/Store::Machine",

		Predicate:"Transitions_Gated",

		Expected:"every transition names a guard; Advance refuses an event \
		          with no transition",

		Gate:"cargo test -p Store",
	},

	Spec {

		Id:"Source_Change_Recorded",

		Subject:"Shared/Store::Change",

		Predicate:"Every_Landed_Edit_Is_A_Row",

		Expected:"path, before/after digest, the predicate (what the owner \
		          requested), gate and verdict in the Change journal",

		Gate:"store change",
	},

	Spec {

		Id:"No_Domain_Names",

		Subject:"Shared/Store",

		Predicate:"No_Domain_Knowledge",

		Expected:"no domain-specific decorator or channel grammar in Store \
		          code",

		Gate:"cargo test -p Store",
	},
];

/// The requirement records for this declaration.
pub fn Records() -> Vec<Requirement::Type> {

	Specs
		.iter()
		.map(|Each| {
			Requirement::Type {
				Element:String::from("Store"),

				Id:Each.Id.to_string(),

				Subject:Each.Subject.to_string(),

				Predicate:Each.Predicate.to_string(),

				Expected:Each.Expected.to_string(),

				Gate:Each.Gate.to_string(),

				Source:String::from("plan:Store:Requirements"),

				Status:String::from("Declared"),
			}
		})
		.collect()
}

/// Render and write `Shared/Store/Model/Requirements.md`.
pub fn Emit(CrateDir:&Path, Revision:&str) -> Result<PathBuf, String> {

	let Rows = Records();

	Model::Write(
		CrateDir,

		"Requirements.md",

		&Model::Requirements("Store", Revision, &Rows),
	)
}
