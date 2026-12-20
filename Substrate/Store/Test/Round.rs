//! # Store::Test::Round: publish an artefact, then poll for it
//!
//! ## Contract
//!
//! - `Publish::Fn(<At>, <Element>, <Kind>, <Address>, <Variant>)` MUST record a
//!   repo-relative `At` and a 64-hex content digest, and `Poll::Fn(<At>,
//!   <Needs>)` MUST report `Ready` only when every need is satisfied by current
//!   bytes and variant.
//! - Publishing MUST refuse an absent address and an address outside the Land
//!   root, naming the fault (mechanism: `Result`).
//! - `Publish::Digest(<Address>)` MUST be independent of the address location.
//! - A record from an older schema MUST be refused naming the schema found; a
//!   wrong variant or changed/removed bytes MUST NOT satisfy a need.
//! - Service metadata MUST be keyed by projection and preserve another
//!   projection's metadata under the shared key.
//! - `Round::Advance` MUST settle when a round sees no content change and MUST
//!   NOT settle after an in-place value change; `Snapshot::Load` MUST load
//!   artefacts in one open.
//!
//! ## Limits
//!
//! - Scratch fixtures only; concurrent writers and schema majors beyond `/1`
//!   are not covered.
//! - Variant matching and digest checks are exercised for `Rest/Tree` only.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

mod Support;

use Support::Fixture;

/// A need with no variant constraint.
fn Need(
	From:&'static str,

	Kind:&'static str,

	Variant:&'static str,
) -> Store::Poll::Need<'static> {
	Store::Poll::Need { From, Kind, Variant }
}

#[test]
fn a_published_artefact_satisfies_a_need() {
	let Fixture = Fixture::New("satisfies");

	let Published = Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	assert_eq!(Published.Element, "Rest");

	assert_eq!(Published.Digest.len(), 64, "sha-256 as hex");

	// The consumer's side of the same sentence.
	let Readiness =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(
		Readiness.Ready,
		"the artefact that was just published: {Readiness:?}"
	);

	assert_eq!(Readiness.Published, 1);

	assert!(Readiness.Waiting.is_empty());
}

#[test]
fn an_unpublished_need_is_named_as_waiting() {
	let Fixture = Fixture::New("waiting");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Readiness = Store::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", ""), Need("Sky", "Pages", "")],
	)
	.expect("polls");

	assert!(!Readiness.Ready);

	// The one that exists is not waiting; the one that does not is named.
	assert_eq!(Readiness.Waiting, vec![String::from("Sky/Pages")]);
}

#[test]
fn publishing_an_absent_address_is_refused() {
	let Fixture = Fixture::New("absent");

	let Fault = Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Root.join("nothing-here").display().to_string(),
		"Server",
	)
	.unwrap_err();

	assert!(
		Fault.contains("artefact absent"),
		"expected a refusal naming the address, got: {Fault}"
	);

	// The refusal happened before the transaction: nothing was written.
	let Readiness =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")]);

	assert!(
		Readiness.is_err() || Readiness.unwrap().Published == 0,
		"a refused publish must not leave a record"
	);
}

#[test]
fn the_same_bytes_hash_the_same_wherever_they_sit() {
	let One = Fixture::New("same-a");

	let Two = Fixture::New("same-b");

	let A = Store::Publish::Digest(Path::new(&One.Tree())).expect("a");

	let B = Store::Publish::Digest(Path::new(&Two.Tree())).expect("b");

	// A digest that depended on the location would make two identical trees
	// look different, and every consumer would be right to refuse the second.
	assert_eq!(A, B);
}

#[test]
fn a_record_from_an_older_schema_is_refused() {
	let Fixture = Fixture::New("schema");

	// Write an older-major `/1` record by hand (`/0` was the byte-fold
	// digest; both are older majors).
	//
	// The writer is dropped before the reader opens: redb holds a file lock, so
	// a process cannot read a store it is still writing - which is also why
	// `Poll` is read-only and a build publishes at the end rather than in the
	// middle.
	{
		let Inner = redb::Database::create(Fixture.Store()).expect("store");

		let Write = Inner.begin_write().expect("write");

		{
			let mut At =
				Write.open_table(Tabular::Table::Artefact).expect("table");

			At.insert("Rest/Tree", &br#"{"Schema":"Land.Knowledge.Artefact/1","Element":"Rest","Kind":"Tree","At":"../Rest/Target/Microsoft/VSCode","Digest":"y","Variant":""}"#[..]).expect("insert");
		}

		Write.commit().expect("commit");
	}

	// Its digest was computed under a different definition, so comparing it
	// with one this build writes would be comparing two identities that are not
	// the same thing.
	let Fault = Store::Ask::Fn(&Fixture.Store()).unwrap_err();

	assert!(
		Fault.contains("Land.Knowledge.Artefact/1"),
		"the refusal must name the schema it found, got: {Fault}"
	);
}

#[test]
fn a_wrong_variant_does_not_satisfy_a_need() {
	let Fixture = Fixture::New("variant");

	// The producer shipped a Static tree.
	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Static",
	)
	.expect("publishes");

	// A consumer that asked for Server must not be satisfied by a Static
	// tree: a variant build must not consume another variant's tree.
	let Readiness =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "Server")])
			.expect("polls");

	assert!(
		!Readiness.Ready,
		"a Static tree must not satisfy a Server need: {Readiness:?}"
	);

	// And the refusal names the constraint, not just the kind.
	assert_eq!(
		Readiness.Waiting,
		vec![String::from("Rest/Tree (variant Server)")]
	);

	// The same artefact *does* satisfy an unconstrained need: an empty variant
	// means "any", which is how one tree can serve every flavour.
	let Loose = Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
		.expect("polls");

	assert!(Loose.Ready);
}

#[test]
fn a_record_carries_a_repo_relative_address() {
	let Fixture = Fixture::New("relative");

	let Published = Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	// The address the producer passed was absolute; the record stores it
	// relative to the Land root, because a consumer does not run where the
	// producer ran.
	assert_eq!(Published.At, "tree");

	let Held = Store::Ask::Fn(&Fixture.Store()).expect("asks");

	assert_eq!(Held[0].At, "tree");
}

#[test]
fn publishing_an_address_outside_the_land_root_is_refused() {
	let Fixture = Fixture::New("outside");

	let Beyond = Fixture::New("beyond");

	let Outside = Beyond.Root.clone();

	std::fs::write(Outside.join("one.js"), "alpha").expect("file");

	let Fault = Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Outside.display().to_string(),
		"Server",
	)
	.unwrap_err();

	assert!(
		Fault.contains("outside the Land root"),
		"expected a refusal naming the root, got: {Fault}"
	);
}

#[test]
fn a_tree_changed_after_publish_does_not_satisfy_a_need() {
	let Fixture = Fixture::New("stale");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	// A killed build leaves a half-written tree while the record still names
	// the previous digest: the bytes are what must be checked, not the record's
	// existence.
	std::fs::write(Fixture.Root.join("tree").join("one.js"), "changed")
		.expect("file");

	let Readiness =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "Server")])
			.expect("polls");

	assert!(
		!Readiness.Ready,
		"changed bytes must not satisfy the need: {Readiness:?}"
	);

	assert_eq!(Readiness.Waiting.len(), 1);

	assert!(
		Readiness.Waiting[0].contains("digest mismatch"),
		"the refusal must name the mismatch, got: {:?}",
		Readiness.Waiting
	);

	// Republishing restores the claim: the record is a derivation of the bytes,
	// so the fix is to re-derive, not to patch the record.
	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("republishes");

	let Again =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "Server")])
			.expect("polls");

	assert!(Again.Ready, "republished bytes must satisfy the need: {Again:?}");
}

#[test]
fn a_tree_removed_after_publish_does_not_satisfy_a_need() {
	let Fixture = Fixture::New("gone");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	std::fs::remove_dir_all(Fixture.Root.join("tree")).expect("remove");

	let Readiness =
		Store::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(!Readiness.Ready);

	assert!(
		Readiness.Waiting[0].contains("unreadable"),
		"the refusal must name why, got: {:?}",
		Readiness.Waiting
	);
}

#[test]
fn service_metadata_is_keyed_by_projection() {
	let Fixture = Fixture::New("metadata");

	let Row = Store::Service::Type {
		Dependents:572,

		Derivation:String::from("oxc:createDecorator"),

		Id:String::from("fileService"),

		Line:Some(26),

		Module:String::from("vs/platform/files/common/files.ts"),

		Resolution:Store::Service::Resolution {
			Evidence:String::from("createDecorator('fileService')"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("both"),

		SourceSha256:Some(String::from("abc")),

		Symbol:String::from("IFileService"),

		Type:String::new(),
	};

	Store::Service::Write_With(
		&Fixture.Store(),
		&[Row.clone()],
		1,
		0,
		"test",
		"services",
	)
	.expect("writes services");

	// Another projection's metadata, written under the shared single-projection
	// key.
	{
		let Inner = redb::Database::open(Fixture.Store()).expect("opens");

		let Write = Inner.begin_write().expect("write");

		{
			let mut At =
				Write.open_table(Tabular::Table::Metadata).expect("table");

			At.insert(
				Tabular::Table::MetadataKey,
				br#"{"Schema":"Other/0"}"#.as_slice(),
			)
			.expect("insert");
		}

		Write.commit().expect("commit");
	}

	// Writing the service projection again must not overwrite the other
	// projection.
	Store::Service::Write_With(
		&Fixture.Store(),
		&[Row],
		1,
		0,
		"test",
		"services",
	)
	.expect("rewrites services");

	let Inner = redb::Database::open(Fixture.Store()).expect("opens");

	let Read = Inner.begin_read().expect("read");

	let At = Read.open_table(Tabular::Table::Metadata).expect("table");

	let Other = At
		.get(Tabular::Table::MetadataKey)
		.expect("reads")
		.expect("other projection's metadata survives");

	assert_eq!(Other.value(), br#"{"Schema":"Other/0"}"#);

	assert!(
		At.get(Tabular::Table::Metadata_For("services").as_str())
			.expect("reads")
			.is_some(),
		"the service projection's metadata is keyed by its projection"
	);
}

#[test]
fn a_round_settles_when_no_content_changes() {
	let Fixture = Fixture::New("round-settled");

	Store::Rail::Write(
		&Fixture.Store(),
		&[Store::Rail::Type {
			Digest:String::from("d1"),

			Id:String::from("cap/One"),

			Seq:1,

			State:String::from("On"),
		}],
	)
	.expect("write rail");

	let First = Store::Round::Advance(&Fixture.Store()).expect("first round");

	assert_eq!(First.Round, 1);

	assert!(!First.Settled, "the first round has no previous state");

	let Second = Store::Round::Advance(&Fixture.Store()).expect("second round");

	assert_eq!(Second.Round, 2);

	assert!(Second.Settled, "a second round with no content change settles");

	assert_eq!(Second.State, First.State);
}

#[test]
fn a_round_sees_an_in_place_value_change() {
	let Fixture = Fixture::New("round-value");

	let One = Store::Rail::Type {
		Digest:String::from("d1"),

		Id:String::from("cap/One"),

		Seq:1,

		State:String::from("On"),
	};

	Store::Rail::Write(&Fixture.Store(), &[One]).expect("write rail");

	let First = Store::Round::Advance(&Fixture.Store()).expect("first");

	let Second = Store::Round::Advance(&Fixture.Store()).expect("second");

	assert!(Second.Settled, "no change between the first two rounds");

	assert_eq!(Second.State, First.State);

	let Changed = Store::Rail::Type {
		Digest:String::from("d2"),

		Id:String::from("cap/One"),

		Seq:2,

		State:String::from("Off"),
	};

	Store::Rail::Write(&Fixture.Store(), &[Changed]).expect("change rail");

	let Third = Store::Round::Advance(&Fixture.Store()).expect("third");

	assert!(!Third.Settled, "an in-place value change must not look settled");

	assert_ne!(Third.State, Second.State);

	let Fourth = Store::Round::Advance(&Fixture.Store()).expect("fourth");

	assert!(Fourth.Settled, "a repeat with no change settles");

	assert_eq!(Fourth.State, Third.State);
}

#[test]
fn snapshot_loads_every_table_in_one_open() {
	let Fixture = Fixture::New("snapshot");

	Store::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Server",
	)
	.expect("publishes");

	let Snapshot = Store::Snapshot::Load(&Fixture.Store()).expect("loads");

	assert_eq!(Snapshot.Artefacts.len(), 1);

	assert_eq!(Snapshot.Artefacts[0].Element, "Rest");

	assert!(Snapshot.Services.is_empty());

	assert!(Snapshot.Claims.is_empty());
}
