//! # LibraryStore::Test::Shard: typed knowledge shards over Knowledge.redb
//!
//! ## Contract
//!
//! - `Shard::All` partitions every family in `Family::All` exactly once: each
//!   family resolves through `Shard::Of::Family`, each shard reports its member
//!   count, and every canonical shard name round-trips through
//!   `Shard::Of::Name`; `Shard::Of::Module` maps declaration modules and
//!   `Shard::Of::Derived` maps every derived kind to the `Derived` shard.
//! - Publishing through `Shard::Publish` / `Shard::Publish::Group` commits the
//!   rows and seals the shard manifest in one transaction: `Verify` reports no
//!   mismatch, the manifest digest equals `Shard::Digest`, and a second
//!   identical publish writes no row and leaves the manifest unchanged.
//! - A failed shard publish rolls its rows and manifest back; a group publish
//!   is atomic across its shards.
//! - `Shard::Migrate` adopts shard manifests on a store written without them,
//!   leaves every row unchanged, makes `Verify` clean, and is idempotent.
//! - `Shard::Verify` reports a missing manifest and a changed shard digest;
//!   changing one shard does not change another shard's digest.
//! - `Shard::Merkle` per-shard roots are deterministic and ordered, match
//!   `Root_From_Members`/`Root`, name only the changed shard through
//!   `Changed_Shards`, stay unchanged on a rolled-back publish and sealing, and
//!   change for the `Derived` shard when a derived kind is published.
//!
//! ## Limits
//!
//! - Scratch stores live under the OS temp dir and are removed by each leaf; no
//!   test touches the committed store.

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

/// A fresh scratch store path for one test.
fn Scratch(Name: &str) -> std::path::PathBuf {
	TestSupport::Scratch::File::Fn("land-store", Name, "redb")
}

/// One valid reflected constant row.
fn Constant(Name: &str) -> LibraryStore::Upstream::Constant::Type {
	LibraryStore::Upstream::Constant::Type {
		Name: Name.to_string(),

		Value: String::from("value"),

		Family: String::from("family"),

		Origin: String::from("origin:1"),
	}
}

/// One valid extension point row.
fn Extension_Point(ID: &str) -> LibraryStore::Interface::ExtensionPoint::Type {
	LibraryStore::Interface::ExtensionPoint::Type {
		ID: ID.to_string(),

		Owner: String::from("owner"),

		Module: String::from("module"),

		Line: Some(1),
	}
}

/// One valid lifecycle event row.
fn Event(Name: &str) -> LibraryStore::Lifecycle::Event::Type {
	LibraryStore::Lifecycle::Event::Type {
		Service: String::from("service"),

		Name: Name.to_string(),

		Signature: String::from("()"),

		Module: String::from("module"),

		Line: 1,
	}
}

/// One valid runtime requirement row.
fn Require(Name: &str) -> LibraryStore::Runtime::Require::Type {
	LibraryStore::Runtime::Require::Type {
		Kind: String::from("Binary"),

		Name: Name.to_string(),

		Version: String::from("1"),

		Why: String::from("why"),

		Probe: vec![String::from("probe")],

		Installers: Vec::new(),
	}
}

#[test]
fn Partition_Covers_Every_Family() {
	let All = Shard::All::Fn();

	assert!(!All.is_empty(), "the shard set is closed and non-empty");

	let Registered = LibraryStore::Foundation::Family::All::Fn();

	assert!(!Registered.is_empty(), "the family registry is non-empty");

	let mut Seen: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	let mut Total = 0usize;

	for One in &All {
		let Name = One.Name();

		assert_eq!(
			Shard::Of::Name(Name),
			Ok(*One),
			"shard name `{Name}` round-trips"
		);

		let Members = Shard::Family::Fn(*One);

		if *One == Knowledge_Shard::Derived {
			assert!(
				Members.is_empty(),
				"the Derived shard has no family descriptors"
			);

			assert_eq!(
				Shard::Member::Count(*One),
				LibraryStore::Derived::Kind::All().len(),
				"the Derived shard counts its derived kinds"
			);

			continue;
		}

		assert!(!Members.is_empty(), "shard `{Name}` has members");

		assert_eq!(Shard::Member::Count(*One), Members.len());

		for Member in &Members {
			assert_eq!(
				Shard::Of::Family(Member),
				Ok(*One),
				"family `{}` belongs to `{Name}`",
				Member.Name()
			);

			assert!(
				Seen.insert(Member.Name()),
				"family `{}` belongs to exactly one shard",
				Member.Name()
			);

			Total += 1;
		}
	}

	assert_eq!(
		Total,
		Registered.len(),
		"every registered family belongs to exactly one domain shard"
	);

	for Descriptor in &Registered {
		assert!(
			Shard::Of::Family(Descriptor).is_ok(),
			"family `{}` resolves to a shard",
			Descriptor.Name()
		);
	}

	assert_eq!(
		Shard::Of::Module("LibraryStore::Upstream::Constant"),
		"Upstream"
	);

	assert_eq!(
		Shard::Of::Module("LibraryStore::Contract::Service"),
		"Contract"
	);

	assert_eq!(Shard::Of::Module("Unknown"), "Unknown");

	assert_eq!(
		Shard::Of::Derived(LibraryStore::Derived::Kind::DecisionPolicy),
		Knowledge_Shard::Derived
	);

	assert!(
		Shard::Of::Name("Missing").is_err(),
		"an unknown shard name is refused"
	);
}

#[test]
fn Publish_Seals_And_Verifies() {
	let At = Scratch("shard-publish");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Upstream, || {
		LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])
	})
	.expect("publish upstream shard");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Interface, || {
		LibraryStore::Interface::ExtensionPoint::Write(
			&At,
			&[Extension_Point("ep.a")],
		)
	})
	.expect("publish interface shard");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Lifecycle, || {
		LibraryStore::Lifecycle::Event::Write(&At, &[Event("onDidA")])
	})
	.expect("publish lifecycle shard");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Runtime, || {
		LibraryStore::Runtime::Require::Write(&At, &[Require("git")])
	})
	.expect("publish runtime shard");

	let Sealed = LibraryStore::Shard::Seal::All::Fn(&At).expect("seal all");

	assert!(Sealed > 0, "the remaining shards are sealed");

	assert!(
		LibraryStore::Shard::Verify::Fn(&At).expect("verify").is_empty(),
		"every shard manifest matches its content digest"
	);

	let Manifest =
		LibraryStore::Shard::Manifest::Read::Fn(&At, Knowledge_Shard::Upstream)
			.expect("read manifest")
			.expect("upstream manifest exists");

	assert_eq!(Manifest.Shard, "Upstream");

	assert_eq!(Manifest.Schema, "Land.Store.Shard/1");

	assert_eq!(
		Manifest.Families,
		LibraryStore::Shard::Family::Fn(Knowledge_Shard::Upstream).len()
	);

	assert_eq!(
		Manifest.Digest,
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("content digest")
	);

	assert_eq!(
		LibraryStore::Shard::Seal::All::Fn(&At).expect("reseal"),
		0,
		"a sealed store writes no manifest"
	);

	assert!(LibraryStore::Shard::Verify::Fn(&At).expect("verify").is_empty());

	let Derived =
		LibraryStore::Shard::Manifest::Read::Fn(&At, Knowledge_Shard::Derived)
			.expect("read derived manifest")
			.expect("derived manifest exists");

	assert_eq!(Derived.Families, LibraryStore::Derived::Kind::All().len());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Incremental_Publish_Updates_Only_Changed_Shard() {
	let At = Scratch("shard-incremental");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Upstream, || {
		LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])
	})
	.expect("publish upstream");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Interface, || {
		LibraryStore::Interface::ExtensionPoint::Write(
			&At,
			&[Extension_Point("ep.a")],
		)
	})
	.expect("publish interface");

	LibraryStore::Shard::Seal::All::Fn(&At).expect("seal all");

	let Upstream_Before =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest");

	let Interface_Before =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest");

	let Written = LibraryStore::Shard::Publish::Fn(
		&At,
		Knowledge_Shard::Upstream,
		|| {
			LibraryStore::Upstream::Constant::Write(
				&At,
				&[Constant("A"), Constant("B")],
			)
		},
	)
	.expect("republish upstream");

	assert_eq!(Written, 1, "only the added row is written");

	assert_ne!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest"),
		Upstream_Before,
		"the changed shard digest changes"
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest"),
		Interface_Before,
		"another shard digest is unchanged"
	);

	let Upstream_After =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest");

	let Manifest =
		LibraryStore::Shard::Manifest::Read::Fn(&At, Knowledge_Shard::Upstream)
			.expect("read manifest")
			.expect("manifest exists");

	assert_eq!(Manifest.Digest, Upstream_After);

	assert!(LibraryStore::Shard::Verify::Fn(&At).expect("verify").is_empty());

	let Identical = LibraryStore::Shard::Publish::Fn(
		&At,
		Knowledge_Shard::Upstream,
		|| {
			LibraryStore::Upstream::Constant::Write(
				&At,
				&[Constant("A"), Constant("B")],
			)
		},
	)
	.expect("identical republish");

	assert_eq!(Identical, 0, "an identical shard publish writes no row");

	assert_eq!(
		LibraryStore::Shard::Manifest::Read::Fn(&At, Knowledge_Shard::Upstream)
			.expect("read manifest")
			.expect("manifest exists")
			.Digest,
		Upstream_After,
		"an identical publish leaves the manifest unchanged"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Rollback_Leaves_Shard_Unchanged() {
	let At = Scratch("shard-rollback");

	LibraryStore::Shard::Publish::Fn(&At, Knowledge_Shard::Upstream, || {
		LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])
	})
	.expect("publish upstream");

	let Before =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("digest before");

	let Failed = LibraryStore::Shard::Publish::Fn(
		&At,
		Knowledge_Shard::Upstream,
		|| {
			LibraryStore::Upstream::Constant::Write(&At, &[Constant("B")])?;

			Err::<usize, String>(String::from("boom"))
		},
	);

	assert!(Failed.is_err(), "the failing shard publish is refused");

	assert_eq!(
		LibraryStore::Upstream::Constant::Read(&At)
			.expect("read constants")
			.len(),
		1,
		"the failed shard publish wrote no row"
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("digest after"),
		Before,
		"the failed shard publish left the digest unchanged"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Group_Publish_Is_Atomic_Across_Shards() {
	let At = Scratch("shard-group");

	let Count = LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream, Knowledge_Shard::Interface],
		|| {
			LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])?;

			LibraryStore::Interface::ExtensionPoint::Write(
				&At,
				&[Extension_Point("ep.a")],
			)?;

			Ok(2usize)
		},
	)
	.expect("group publish");

	assert_eq!(Count, 2);

	LibraryStore::Shard::Seal::All::Fn(&At).expect("seal remaining shards");

	assert!(
		LibraryStore::Shard::Verify::Fn(&At).expect("verify").is_empty(),
		"the group publish seals every named shard"
	);

	let Upstream =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest");

	let Interface =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest");

	let Failed = LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream, Knowledge_Shard::Interface],
		|| {
			LibraryStore::Upstream::Constant::Write(&At, &[Constant("B")])?;

			LibraryStore::Interface::ExtensionPoint::Write(
				&At,
				&[Extension_Point("ep.b")],
			)?;

			Err::<usize, String>(String::from("boom"))
		},
	);

	assert!(Failed.is_err(), "the failing group publish is refused");

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest"),
		Upstream,
		"the failed group publish rolled the upstream shard back"
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest"),
		Interface,
		"the failed group publish rolled the interface shard back"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Nested_Publish_Defers_Seals_And_Unions_Shards() {
	let At = Scratch("shard-nested-group");

	// The outer group lists only Upstream; the nested Interface publish and a
	// nested group's Runtime publish join the same transaction and their seals
	// are deferred to the outer group's single seal pass.
	let Count = LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream],
		|| {
			LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Upstream,
				|| {
					LibraryStore::Upstream::Constant::Write(
						&At,
						&[Constant("A")],
					)
				},
			)?;

			LibraryStore::Shard::Publish::Group::Fn(
				&At,
				&[Knowledge_Shard::Interface],
				|| {
					LibraryStore::Shard::Publish::Fn(
						&At,
						Knowledge_Shard::Interface,
						|| {
							LibraryStore::Interface::ExtensionPoint::Write(
								&At,
								&[Extension_Point("ep.a")],
							)
						},
					)?;

					LibraryStore::Shard::Publish::Fn(
						&At,
						Knowledge_Shard::Runtime,
						|| {
							LibraryStore::Runtime::Require::Write(
								&At,
								&[Require("git")],
							)
						},
					)?;

					Ok(1usize)
				},
			)?;

			Ok(2usize)
		},
	)
	.expect("nested group publish");

	assert_eq!(Count, 2);

	// Every touched shard (listed, nested Publish and nested Group) is sealed
	// in the one commit; an untouched shard still has no manifest.
	assert!(
		!LibraryStore::Shard::Seal::Fn(&At, Knowledge_Shard::Upstream)
			.expect("seal upstream")
	);

	assert!(
		!LibraryStore::Shard::Seal::Fn(&At, Knowledge_Shard::Interface)
			.expect("seal interface")
	);

	assert!(
		!LibraryStore::Shard::Seal::Fn(&At, Knowledge_Shard::Runtime)
			.expect("seal runtime")
	);

	assert!(
		LibraryStore::Shard::Seal::Fn(&At, Knowledge_Shard::Lifecycle)
			.expect("seal lifecycle")
	);

	let Upstream =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest");

	let Interface =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest");

	let Runtime =
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Runtime)
			.expect("runtime digest");

	// Repeating the nested publish is idempotent: every nested write returns 0
	// changed rows and the shard digests stay unchanged.
	let Repeated = LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream],
		|| {
			let One = LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Upstream,
				|| {
					LibraryStore::Upstream::Constant::Write(
						&At,
						&[Constant("A")],
					)
				},
			)?;

			let Two = LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Interface,
				|| {
					LibraryStore::Interface::ExtensionPoint::Write(
						&At,
						&[Extension_Point("ep.a")],
					)
				},
			)?;

			let Three = LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Runtime,
				|| {
					LibraryStore::Runtime::Require::Write(
						&At,
						&[Require("git")],
					)
				},
			)?;

			Ok(One + Two + Three)
		},
	)
	.expect("repeated nested publish");

	assert_eq!(Repeated, 0, "an identical nested publish writes no row");

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest"),
		Upstream
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest"),
		Interface
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Runtime)
			.expect("runtime digest"),
		Runtime
	);

	// A nested failure rolls the whole group back, including the shards that
	// succeeded before it and their deferred manifests.
	let Failed = LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream],
		|| {
			LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Upstream,
				|| {
					LibraryStore::Upstream::Constant::Write(
						&At,
						&[Constant("B")],
					)
				},
			)?;

			LibraryStore::Shard::Publish::Fn(
				&At,
				Knowledge_Shard::Interface,
				|| {
					LibraryStore::Interface::ExtensionPoint::Write(
						&At,
						&[Extension_Point("ep.b")],
					)?;

					Err::<usize, String>(String::from("nested boom"))
				},
			)?;

			Ok(1usize)
		},
	);

	assert!(Failed.is_err(), "a nested failure refuses the group");

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Upstream)
			.expect("upstream digest"),
		Upstream,
		"the failed nested group rolled the upstream shard back"
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Interface)
			.expect("interface digest"),
		Interface,
		"the failed nested group rolled the interface shard back"
	);

	assert_eq!(
		LibraryStore::Shard::Digest::Fn(&At, Knowledge_Shard::Runtime)
			.expect("runtime digest"),
		Runtime,
		"the failed nested group left the runtime shard unchanged"
	);

	assert!(
		LibraryStore::Upstream::Constant::Read(&At)
			.expect("read constants")
			.iter()
			.all(|Each| Each.Name != "B"),
		"the failed nested group left no new constant row"
	);

	let _ = std::fs::remove_file(&At);
}
#[test]
fn Migration_Seals_Legacy_Store() {
	let At = Scratch("shard-migration");

	// A legacy store: rows written directly, no shard manifest rows.
	LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])
		.expect("write constant");

	LibraryStore::Lifecycle::Event::Write(&At, &[Event("onDidA")])
		.expect("write event");

	let Mismatches =
		LibraryStore::Shard::Verify::Fn(&At).expect("verify legacy");

	assert!(
		Mismatches.iter().any(|Each| {
			Each.Shard == "Upstream"
				&& Each.Reason.contains("missing shard manifest")
		}),
		"a legacy store has no shard manifest"
	);

	let Migrated = LibraryStore::Shard::Migrate::Fn(&At).expect("migrate");

	assert_eq!(
		Migrated,
		LibraryStore::Shard::All::Fn().len(),
		"migration seals every shard"
	);

	assert!(
		LibraryStore::Shard::Verify::Fn(&At)
			.expect("verify migrated")
			.is_empty(),
		"the migrated store verifies clean"
	);

	assert_eq!(
		LibraryStore::Upstream::Constant::Read(&At)
			.expect("read constants")
			.len(),
		1,
		"migration rewrites no row"
	);

	assert_eq!(
		LibraryStore::Shard::Migrate::Fn(&At).expect("migrate again"),
		0,
		"migration is idempotent"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Publish_Equals_Direct_Write() {
	let Published = Scratch("shard-equivalence-published");

	let Direct = Scratch("shard-equivalence-direct");

	LibraryStore::Shard::Publish::Group::Fn(
		&Published,
		&[Knowledge_Shard::Upstream, Knowledge_Shard::Lifecycle],
		|| {
			LibraryStore::Upstream::Constant::Write(
				&Published,
				&[Constant("A"), Constant("B")],
			)?;

			LibraryStore::Lifecycle::Event::Write(
				&Published,
				&[Event("onDidA")],
			)?;

			Ok(0usize)
		},
	)
	.expect("sharded publish");

	LibraryStore::Shard::Seal::All::Fn(&Published).expect("seal remaining");

	LibraryStore::Upstream::Constant::Write(
		&Direct,
		&[Constant("A"), Constant("B")],
	)
	.expect("direct constants");

	LibraryStore::Lifecycle::Event::Write(&Direct, &[Event("onDidA")])
		.expect("direct event");

	LibraryStore::Shard::Seal::All::Fn(&Direct).expect("direct seal");

	assert_eq!(
		LibraryStore::Upstream::Constant::Read(&Published)
			.expect("published constants"),
		LibraryStore::Upstream::Constant::Read(&Direct)
			.expect("direct constants")
	);

	assert_eq!(
		LibraryStore::Lifecycle::Event::Read(&Published)
			.expect("published events"),
		LibraryStore::Lifecycle::Event::Read(&Direct).expect("direct events")
	);

	for One in LibraryStore::Shard::All::Fn() {
		assert_eq!(
			LibraryStore::Shard::Digest::Fn(&Published, One)
				.expect("published digest"),
			LibraryStore::Shard::Digest::Fn(&Direct, One)
				.expect("direct digest"),
			"shard `{}` digest matches direct writes",
			One.Name()
		);
	}

	assert!(
		LibraryStore::Shard::Verify::Fn(&Published)
			.expect("verify published")
			.is_empty()
	);

	assert!(
		LibraryStore::Shard::Verify::Fn(&Direct)
			.expect("verify direct")
			.is_empty()
	);

	let _ = std::fs::remove_file(&Published);

	let _ = std::fs::remove_file(&Direct);
}

#[test]
fn Verify_Detects_Drift_Only_In_Changed_Shard() {
	let At = Scratch("shard-drift");

	LibraryStore::Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream, Knowledge_Shard::Interface],
		|| {
			LibraryStore::Upstream::Constant::Write(&At, &[Constant("A")])?;

			LibraryStore::Interface::ExtensionPoint::Write(
				&At,
				&[Extension_Point("ep.a")],
			)?;

			Ok(0usize)
		},
	)
	.expect("publish");

	LibraryStore::Shard::Seal::All::Fn(&At).expect("seal all");

	// A direct write changes the table without resealing the shard manifest.
	LibraryStore::Upstream::Constant::Write(
		&At,
		&[Constant("A"), Constant("B")],
	)
	.expect("direct write");

	let Mismatches =
		LibraryStore::Shard::Verify::Fn(&At).expect("verify drift");

	assert!(
		Mismatches.iter().any(|Each| {
			Each.Shard == "Upstream" && Each.Reason.starts_with("sealed=")
		}),
		"the changed shard is reported"
	);

	assert!(
		!Mismatches.iter().any(|Each| Each.Shard == "Interface"),
		"another shard stays valid"
	);

	assert_eq!(
		LibraryStore::Shard::Seal::All::Fn(&At).expect("reseal"),
		1,
		"only the changed shard manifest is rewritten"
	);

	assert!(
		LibraryStore::Shard::Verify::Fn(&At)
			.expect("verify resealed")
			.is_empty()
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Merkle_Roots_Are_Deterministic_Per_Shard_And_Match_Full_Verify() {
	let At = Scratch("shard-merkle");

	Shard::Publish::Group::Fn(
		&At,
		&[Knowledge_Shard::Upstream, Knowledge_Shard::Interface],
		|| {
			LibraryStore::Upstream::Constant::Write(
				&At,
				&[Constant("A"), Constant("B")],
			)?;

			LibraryStore::Interface::ExtensionPoint::Write(
				&At,
				&[Extension_Point("ep.a")],
			)?;

			Ok(0usize)
		},
	)
	.expect("publish");

	Shard::Seal::All::Fn(&At).expect("seal all");

	let Roots = Shard::Merkle::Roots(&At).expect("roots");

	assert_eq!(
		Roots.iter().map(|(Name, _)| Name.clone()).collect::<Vec<_>>(),
		Shard::All::Fn()
			.into_iter()
			.map(|Each| Each.Name().to_string())
			.collect::<Vec<_>>(),
		"roots follow Shard::All order"
	);

	assert_eq!(Roots, Shard::Merkle::Roots(&At).expect("repeated roots"));

	let Root_All = Shard::Merkle::Root_All(&At).expect("store root");

	assert_eq!(
		Root_All,
		Shard::Merkle::Root_All(&At).expect("repeated store root")
	);

	assert_eq!(Root_All, Shard::Merkle::Root_All_From_Roots(&Roots));

	let Upstream_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Upstream")
		.expect("upstream root")
		.1
		.clone();

	let Interface_Root = Roots
		.iter()
		.find(|(Name, _)| Name == "Interface")
		.expect("interface root")
		.1
		.clone();

	assert_ne!(Upstream_Root, Interface_Root);

	let Members = Shard::Merkle::Members(&At, Knowledge_Shard::Upstream)
		.expect("upstream members");

	assert_eq!(Upstream_Root, Shard::Merkle::Root_From_Members(&Members));

	assert_eq!(
		Upstream_Root,
		Shard::Merkle::Root(&At, Knowledge_Shard::Upstream).expect("root")
	);

	let Leaf = Shard::Merkle::Leaf("Constant", "digest");

	assert_eq!(Leaf, Shard::Merkle::Leaf("Constant", "digest"));

	assert_ne!(Leaf, Shard::Merkle::Leaf("Constant", "other"));

	assert!(
		Shard::Verify::Fn(&At).expect("verify").is_empty(),
		"a sealed store verifies clean"
	);

	// A direct write changes only the touched shard's Merkle root.
	LibraryStore::Upstream::Constant::Write(
		&At,
		&[Constant("A"), Constant("B"), Constant("C")],
	)
	.expect("direct write");

	let Changed_Roots = Shard::Merkle::Roots(&At).expect("changed roots");

	assert_eq!(
		Shard::Merkle::Changed_Shards(&Roots, &Changed_Roots),
		vec!["Upstream"]
	);

	assert_eq!(
		Changed_Roots
			.iter()
			.find(|(Name, _)| Name == "Interface")
			.expect("interface root")
			.1
			.clone(),
		Interface_Root,
		"another shard keeps its exact root"
	);

	// Negative control: full Verify reports the changed shard while the
	// per-shard Merkle comparison names it without reading manifests.
	let Mismatches = Shard::Verify::Fn(&At).expect("verify drift");

	assert!(
		Mismatches.iter().any(|Each| {
			Each.Shard == "Upstream" && Each.Reason.starts_with("sealed=")
		}),
		"the changed shard is reported"
	);

	// Rollback/atomicity: a failed shard publish leaves every Merkle root
	// unchanged.
	let Before_Failed =
		Shard::Merkle::Roots(&At).expect("roots before failed publish");

	let Failed = Shard::Publish::Fn(&At, Knowledge_Shard::Upstream, || {
		LibraryStore::Upstream::Constant::Write(&At, &[Constant("Z")])?;

		Err::<usize, String>(String::from("boom"))
	});

	assert!(Failed.is_err());

	assert_eq!(
		Shard::Merkle::Roots(&At).expect("roots after failed publish"),
		Before_Failed,
		"a rolled-back publish changes no shard root"
	);

	// Sealing writes manifests only: the content roots stay identical and the
	// store verifies clean again.
	Shard::Seal::All::Fn(&At).expect("reseal");

	assert_eq!(
		Shard::Merkle::Roots(&At).expect("roots after reseal"),
		Changed_Roots
	);

	assert!(Shard::Verify::Fn(&At).expect("verify resealed").is_empty());

	// Derived shard: publishing a derived kind changes the Derived root (and
	// therefore the store root) without touching any domain shard root.
	let Derived_Before = Shard::Merkle::Root(&At, Knowledge_Shard::Derived)
		.expect("derived root");

	LibraryStore::Derived::Publish::Fn(
		&At,
		&[LibraryStore::Derived::Row::DerivedRowType {
			Kind: LibraryStore::Derived::Kind::DerivedKindEnum::DecisionPolicy,

			Key: String::from("z.method"),

			Values: vec![
				LibraryStore::Derived::Column::DerivedColumn {
					Name: String::from("Kind"),

					Value: LibraryStore::Derived::Value::DerivedValueEnum::Text(
						String::from("OperationClass"),
					),
				},
				LibraryStore::Derived::Column::DerivedColumn {
					Name: String::from("Key"),

					Value: LibraryStore::Derived::Value::DerivedValueEnum::Text(
						String::from("z.method"),
					),
				},
				LibraryStore::Derived::Column::DerivedColumn {
					Name: String::from("Value"),

					Value: LibraryStore::Derived::Value::DerivedValueEnum::Text(
						String::from("TimeoutMs=1"),
					),
				},
				LibraryStore::Derived::Column::DerivedColumn {
					Name: String::from("Reason"),

					Value: LibraryStore::Derived::Value::DerivedValueEnum::Text(
						String::from("sample"),
					),
				},
			],

			Provenance: String::from(
				"Maintain.DecisionPolicy@decision-policy/1",
			),

			Source_Digest: "a".repeat(64),
		}],
	)
	.expect("publish derived");

	let Derived_After = Shard::Merkle::Root(&At, Knowledge_Shard::Derived)
		.expect("derived root after");

	assert_ne!(Derived_Before, Derived_After);

	let Roots_After_Derived =
		Shard::Merkle::Roots(&At).expect("roots after derived");

	assert_eq!(
		Shard::Merkle::Changed_Shards(&Changed_Roots, &Roots_After_Derived),

		vec!["Derived"]
	);

	assert_ne!(
		Shard::Merkle::Root_All(&At).expect("store root after derived"),

		Root_All
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::{Shard, Shard::Enum::StoreShardEnum as Knowledge_Shard};
