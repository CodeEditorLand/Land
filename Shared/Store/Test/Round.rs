//! The round trip: publish an artefact, then poll for it.
//!
//! This is the loop in miniature. If these three pass, the write half and the
//! read half agree about what an artefact is - which is the whole contract
//! between two Elements that never talk to each other.

use std::path::{Path, PathBuf};

use quote::ToTokens;

use redb::{ReadableDatabase, ReadableTable};

/// A need with no variant constraint.
fn Need(
	From:&'static str,

	Kind:&'static str,

	Variant:&'static str,
) -> Store::Poll::Need<'static> {

	Store::Poll::Need { From, Kind, Variant }
}

/// A scratch tree and store, removed when the test ends.
struct Fixture {

	Root:PathBuf,
}

impl Fixture {

	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-round-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("tree")).expect("tree");

		std::fs::write(Root.join("tree").join("one.js"), "alpha")
			.expect("file");

		Self { Root }
	}

	fn Tree(&self) -> String { self.Root.join("tree").display().to_string() }

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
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
fn a_projection_lands_on_disk_and_in_the_store() {

	let Fixture = Fixture::New("project");

	let Text = Store::Derive::Notice("Rest", &[Need("Rest", "Tree", "")])
		.expect("derives");

	let At = Fixture.Root.join("Notice").join("Rest.rs");

	let Published =
		Store::Project::Fn(&Fixture.Store(), &At, "Rest", "Notice", &Text)
			.expect("projects");

	// The file is what the derivation said, byte for byte.
	assert_eq!(std::fs::read_to_string(&At).expect("file"), Text);

	// And the store holds a record of *those* bytes, addressable by digest.
	assert_eq!(Published.Kind, "Notice");

	assert_eq!(Published.Digest, Store::Publish::Digest(&At).expect("digests"));

	let Held = Store::Ask::Fn(&Fixture.Store()).expect("asks");

	assert_eq!(Held.len(), 1);

	assert_eq!(Held[0].Kind, "Notice");

	assert_eq!(Held[0].Digest, Published.Digest);
}

#[test]
fn a_projection_that_cannot_be_recorded_is_refused() {

	let Fixture = Fixture::New("project-refused");

	let At = Fixture.Root.join("Notice").join("Rest.rs");

	// No trailing newline: every file this workspace writes ends in one, and
	// the difference would show as a spurious diff on each regeneration.
	let Fault = Store::Project::Fn(
		&Fixture.Store(),

		&At,

		"Rest",

		"Notice",

		"no newline",
	)
	.unwrap_err();

	assert!(Fault.contains("newline"), "got: {Fault}");

	// The refusal happened before the write, so nothing landed.
	assert!(!At.exists());

	// An empty address is refused rather than published under a blank name.
	assert!(
		Store::Project::Fn(
			&Fixture.Store(),

			Path::new(""),

			"Rest",

			"Notice",

			"x\n"
		)
		.is_err()
	);
}

#[test]
fn the_projection_says_what_the_macro_says() {

	// The macro and the derivation must agree: two shapes for one declaration
	// is the duplication this crate exists to remove, so the generated text is
	// parsed and checked against the declaration, not against a formatting
	// habit.
	let Text = Store::Derive::Notice(
		"Rest",

		&[Need("Rest", "Tree", "Server"), Need("Sky", "Pages", "")],
	)
	.expect("derives");

	let File:syn::File =
		syn::parse_str(&Text).expect("the generated Notice parses");

	// ARRT: a generated facade would be a second name for one thing.
	assert!(!Text.contains("pub use"));

	let Module = File
		.items
		.iter()
		.find_map(|Each| {
			match Each {
				syn::Item::Mod(One) if One.ident == "Notice" => Some(One),

				_ => None,
			}
		})
		.expect("a Notice module");

	let Items = &Module.content.as_ref().expect("inline module").1;

	let Const = |Name:&str| -> &syn::ItemConst {
		Items
			.iter()
			.find_map(|Each| {
				match Each {
					syn::Item::Const(One) if One.ident == Name => Some(One),

					_ => None,
				}
			})
			.unwrap_or_else(|| {
				panic!("no const `{Name}` in the generated Notice")
			})
	};

	let Str = |Expr:&syn::Expr| -> String {
		match Expr {
			syn::Expr::Lit(One) => {
				match &One.lit {
					syn::Lit::Str(One) => One.value(),

					_ => panic!("not a string literal: {Expr:?}"),
				}
			},

			_ => panic!("not a literal: {Expr:?}"),
		}
	};

	assert_eq!(Str(&Const("Element").expr), "Rest");

	let Entries = match &*Const("Needs").expr {
		syn::Expr::Reference(One) => {
			match &*One.expr {
				syn::Expr::Array(One) => &One.elems,

				_ => panic!("Needs is not an array"),
			}
		},

		_ => panic!("Needs is not a reference to an array"),
	};

	let Rows:Vec<Vec<String>> = Entries
		.iter()
		.map(|Each| {
			match Each {
				syn::Expr::Struct(One) => {
					["From", "Kind", "Variant"]
						.iter()
						.map(|Name| {
							One.fields
								.iter()
								.find_map(|Field| {
									match &Field.member {
										syn::Member::Named(One)

											if One.to_string() == *Name =>
										{
											Some(Str(&Field.expr))
										},

										_ => None,
									}
								})
								.unwrap_or_else(|| {
									panic!("missing field `{Name}`")
								})
						})
						.collect()
				},

				_ => panic!("a need is not a struct literal"),
			}
		})
		.collect();

	assert_eq!(
		Rows,

		vec![
			vec![
				String::from("Rest"),

				String::from("Tree"),

				String::from("Server")
			],

			vec![String::from("Sky"), String::from("Pages"), String::new()],
		]
	);

	// The generated poller delegates to the one function that reads the store.
	let Poll = Items
		.iter()
		.find_map(|Each| {
			match Each {
				syn::Item::Fn(One) if One.sig.ident == "Poll" => Some(One),

				_ => None,
			}
		})
		.expect("a Poll function");

	let Body:String = Poll
		.block
		.to_token_stream()
		.to_string()
		.chars()
		.filter(|Each| !Each.is_whitespace())
		.collect();

	assert!(
		Body.contains("::Store::Poll::Fn(Store,Needs)"),

		"the poller must delegate, got: {Body}"
	);

	// The same declaration twice produces the same text, or the projection is
	// not a function of the declaration.
	let Again = Store::Derive::Notice(
		"Rest",

		&[Need("Rest", "Tree", "Server"), Need("Sky", "Pages", "")],
	)
	.expect("derives");

	assert_eq!(Text, Again);
}

#[test]
fn a_notice_that_cannot_be_emitted_is_refused() {

	assert!(Store::Derive::Notice("", &[]).unwrap_err().contains("element"));

	// A quote would close the string literal and emit code that does not parse.
	assert!(Store::Derive::Notice("Re\"st", &[]).is_err());

	assert!(Store::Derive::Notice("Rest", &[Need("", "Tree", "")]).is_err());
}

#[test]
fn a_record_from_an_older_schema_is_refused() {

	let Fixture = Fixture::New("schema");

	// Write a `/1` record by hand, the way the producer-relative-address
	// implementation did (`/0` was the byte-fold digest; both are older
	// majors).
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
				Write.open_table(Store::Table::Artefact).expect("table");

			let Bytes = br#"{"Schema":"Land.Knowledge.Artefact/1","Element":"Rest","Kind":"Tree","At":"../Rest/Target/Microsoft/VSCode","Digest":"y","Variant":""}"#;

			At.insert("Rest/Tree", &Bytes[..]).expect("insert");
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

	// A consumer that asked for Server must not be satisfied by it - this is
	// the defect that has already shipped once: a variant build consuming
	// another variant's tree.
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

	let Outside = std::env::temp_dir()
		.join(format!("store-round-beyond-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Outside);

	std::fs::create_dir_all(&Outside).expect("outside");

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

	let _ = std::fs::remove_dir_all(&Outside);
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
		Id:String::from("fileService"),

		Symbol:String::from("IFileService"),

		Module:String::from("vs/platform/files/common/files.ts"),

		Line:Some(26),

		SourceSha256:Some(String::from("abc")),

		Side:String::from("both"),

		Dependents:572,

		Resolution:Store::Service::Resolution {
			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),

			Key:String::from("Id"),

			Evidence:String::from("createDecorator('fileService')"),
		},

		Derivation:String::from("oxc:createDecorator"),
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
				Write.open_table(Store::Table::Metadata).expect("table");

			At.insert(
				Store::Table::MetadataKey,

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

	let At = Read.open_table(Store::Table::Metadata).expect("table");

	let Other = At
		.get(Store::Table::MetadataKey)
		.expect("reads")
		.expect("other projection's metadata survives");

	assert_eq!(Other.value(), br#"{"Schema":"Other/0"}"#);

	assert!(
		At.get(Store::Table::Metadata_For("services").as_str())
			.expect("reads")
			.is_some(),

		"the service projection's metadata is keyed by its projection"
	);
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
