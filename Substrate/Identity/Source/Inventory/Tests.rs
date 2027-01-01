//! # Identity::Inventory::Tests: inventory, directive and snapshot invalidation tests

/// A scratch git repository with one package under `Element/Demo` and a root
/// lockfile.
struct Fixture {

	Root:std::path::PathBuf,
}

impl Fixture {

	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"land-identity-inventory-{}-{Name}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Element/Demo"))
			.expect("package directory");

		std::fs::write(Root.join("Cargo.lock"), "version = 4\n")
			.expect("lockfile");

		std::fs::write(
			Root.join("Element/Demo/Cargo.toml"),

			"[package]\nname = \"Demo\"\nversion = \"0.0.1\"\n",
		)
		.expect("manifest");

		let Repository =
			git2::Repository::init(&Root).expect("init repository");

		{
			let mut Config = Repository.config().expect("config");

			Config.set_str("user.name", "Land Test").expect("name");

			Config.set_str("user.email", "test@editor.land").expect("email");
		}

		let Signature = git2::Signature::now("Land Test", "test@editor.land")
			.expect("signature");

		let Tree = {
			let mut Index = Repository.index().expect("index");

			for Relative in ["Cargo.lock", "Element/Demo/Cargo.toml"] {
				Index.add_path(std::path::Path::new(Relative)).expect("stage");
			}

			Index.write().expect("write index");

			Repository
				.find_tree(Index.write_tree().expect("write tree"))
				.expect("find tree")
		};

		Repository
			.commit(Some("HEAD"), &Signature, &Signature, "initial", &Tree, &[])
			.expect("commit");

		Self { Root }
	}

	fn Package(&self) -> std::path::PathBuf { self.Root.join("Element/Demo") }

	fn Repository(&self) -> git2::Repository {
		git2::Repository::open(&self.Root).expect("open repository")
	}
}

impl Drop for Fixture {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// The inventory watches the existing revision references (HEAD, refs and a
/// present packed-refs), never the volatile git index, and never a missing
/// path (Cargo treats a watched missing path as stale on every build).
#[test]
fn Inventory_Excludes_Git_Index_And_Watches_Existing_References() {

	let Fixture = Fixture::New("references");

	let Package = Fixture.Package();

	let Inventory = super::Read::Fn(&Package).expect("read inventory");

	let References = &Inventory.References;

	assert_eq!(References.len(), 2, "unexpected references: {References:?}");

	assert!(
		References.iter().any(|Each| Each.ends_with("/HEAD")),

		"missing HEAD in {References:?}"
	);

	assert!(
		References.iter().any(|Each| Each.ends_with("/refs")),

		"missing refs in {References:?}"
	);

	assert!(
		!References.iter().any(|Each| Each.ends_with("/packed-refs")),

		"an absent packed-refs must not be watched: {References:?}"
	);

	assert!(
		!References.iter().any(|Each| Each.ends_with("/index")),

		"the volatile git index must not be watched: {References:?}"
	);

	for Each in References {
		assert!(
			std::path::Path::new(Each).exists(),

			"a watched reference must exist on disk: {Each}"
		);
	}

	let Directive = super::Directive::Fn(&Inventory);

	for Each in References {
		let Expected = format!("cargo:rerun-if-changed={Each}");

		assert!(
			Directive.contains(&Expected),

			"missing directive {Expected} in {Directive:?}"
		);
	}

	assert!(
		!Directive.iter().any(|Each| Each.contains(".git/index")),

		"index directive leaked into {Directive:?}"
	);

	let Lock = Inventory.Lock.clone().expect("root lockfile");

	assert!(Inventory.Files.contains(&Lock));

	assert!(Directive.contains(&format!("cargo:rerun-if-changed={Lock}")));

	// A packed-refs file that exists becomes a watched revision reference.
	std::fs::write(Fixture.Repository().path().join("packed-refs"), "")
		.expect("write packed-refs");

	let Packed = super::Read::Fn(&Package).expect("read packed inventory");

	assert!(
		Packed.References.iter().any(|Each| Each.ends_with("/packed-refs")),

		"a present packed-refs must be watched: {:?}",

		Packed.References
	);

	assert!(
		super::Directive::Fn(&Packed)
			.iter()
			.any(|Each| Each.ends_with("/packed-refs")),

		"a present packed-refs must emit its directive"
	);
}

/// Staging an untracked source writes `.git/index` but changes neither the
/// inventory/directive set nor the snapshot identity value.
#[test]
fn Staging_Only_Does_Not_Change_Inventory_Or_Snapshot() {

	let Fixture = Fixture::New("staging");

	let Package = Fixture.Package();

	let Repository = Fixture.Repository();

	std::fs::write(Package.join("lib.rs"), "pub const Value:u32 = 1;\n")
		.expect("write source");

	let Before = super::Read::Fn(&Package).expect("inventory before");

	let Directive_Before = super::Directive::Fn(&Before);

	let Snapshot_Before =
		crate::Snapshot::Read::Fn(&Before).expect("snapshot before");

	{
		let mut Index = Repository.index().expect("index");

		Index
			.add_path(std::path::Path::new("Element/Demo/lib.rs"))
			.expect("stage");

		Index.write().expect("write index");
	}

	let After = super::Read::Fn(&Package).expect("inventory after");

	let Directive_After = super::Directive::Fn(&After);

	let Snapshot_After =
		crate::Snapshot::Read::Fn(&After).expect("snapshot after");

	assert_eq!(After.References, Before.References);

	assert_eq!(Directive_After, Directive_Before);

	assert_eq!(
		Snapshot_After, Snapshot_Before,

		"staging only the index must not change the identity inputs"
	);
}

/// A new commit moves the revision identity while the reference watch set
/// stays HEAD, refs and packed-refs.
#[test]
fn Revision_Change_Changes_Snapshot_And_Keeps_Revision_Watches() {

	let Fixture = Fixture::New("revision");

	let Package = Fixture.Package();

	let Repository = Fixture.Repository();

	let Before = super::Read::Fn(&Package).expect("inventory before");

	let Snapshot_Before =
		crate::Snapshot::Read::Fn(&Before).expect("snapshot before");

	let Digest_Before = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Snapshot_Before,
	);

	std::fs::write(Package.join("lib.rs"), "pub const Value:u32 = 2;\n")
		.expect("write source");

	{
		let Signature = git2::Signature::now("Land Test", "test@editor.land")
			.expect("signature");

		let Tree = {
			let mut Index = Repository.index().expect("index");

			Index
				.add_path(std::path::Path::new("Element/Demo/lib.rs"))
				.expect("stage");

			Index.write().expect("write index");

			Repository
				.find_tree(Index.write_tree().expect("write tree"))
				.expect("find tree")
		};

		let Parent = Repository
			.head()
			.expect("head")
			.peel_to_commit()
			.expect("parent commit");

		Repository
			.commit(
				Some("HEAD"),

				&Signature,

				&Signature,

				"second",

				&Tree,

				&[&Parent],
			)
			.expect("commit");
	}

	let After = super::Read::Fn(&Package).expect("inventory after");

	let Snapshot_After =
		crate::Snapshot::Read::Fn(&After).expect("snapshot after");

	let Digest_After = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Snapshot_After,
	);

	assert_ne!(Snapshot_After.Commit, Snapshot_Before.Commit);

	assert!(
		Digest_After != Digest_Before,

		"a revision change must change the revision identity"
	);

	assert_eq!(After.References, Before.References);

	let Directive = super::Directive::Fn(&After);

	for Each in &After.References {
		let Expected = format!("cargo:rerun-if-changed={Each}");

		assert!(
			Directive.contains(&Expected),

			"missing revision directive {Expected} in {Directive:?}"
		);
	}
}

/// Metadata, documentation, tests, generated/cache trees and platform payload
/// directories are neither watched nor hashed; authored source and
/// configuration stay watched and move the revision.
#[test]
fn Semantic_Inventory_Excludes_Metadata_Docs_Tests_And_Generated_Trees() {

	let Fixture = Fixture::New("semantic");

	let Package = Fixture.Package();

	for Directory in [
		"Documentation",

		"Test",

		"Generated",

		"Target",

		"TypeScript",

		"Model",

		"Temporary",

		"Binary",

		"Candidate",

		"Proposal",

		"x86_64-pc-windows-msvc",

		"node_modules",

		".github",

		".cargo",
	] {
		let Dir = Package.join(Directory);

		std::fs::create_dir_all(&Dir).expect("excluded directory");

		std::fs::write(Dir.join("Value.txt"), "value\n").expect("excluded file");
	}

	for File in [
		"README.md",

		"LICENSE",

		"package.json",

		"tsconfig.json",

		"CHANGELOG.md",

		"tauri.conf.json",

		"tauri.microsoftstore.conf.json",

		"app-icon.svg",
	] {
		std::fs::write(Package.join(File), "metadata\n").expect("excluded root file");
	}

	std::fs::create_dir_all(Package.join("Source")).expect("source dir");

	std::fs::write(Package.join("Source/Value.rs"), "pub const Value:u32 = 1;\n")
		.expect("source file");

	std::fs::create_dir_all(Package.join("Configuration/Source"))
		.expect("configuration dir");

	std::fs::write(
		Package.join("Configuration/Source/Thing.rs"),

		"pub const Thing:u32 = 1;\n",
	)
	.expect("configuration file");

	let Inventory = super::Read::Fn(&Package).expect("read semantic inventory");

	for Expected in ["Source", "Configuration"] {
		assert!(
			Inventory.Directories.iter().any(|Each| Each == Expected),

			"missing semantic directory {Expected} in {:?}",

			Inventory.Directories
		);
	}

	for Excluded in [
		"Documentation",

		"Test",

		"Generated",

		"Target",

		"TypeScript",

		"Model",

		"Temporary",

		"Binary",

		"Candidate",

		"Proposal",

		"x86_64-pc-windows-msvc",

		"node_modules",

		".github",

		".cargo",
	] {
		assert!(
			!Inventory.Directories.iter().any(|Each| Each == Excluded),

			"excluded directory {Excluded} was watched: {:?}",

			Inventory.Directories
		);
	}

	for Excluded in [
		"README.md",

		"LICENSE",

		"package.json",

		"tsconfig.json",

		"CHANGELOG.md",

		"tauri.conf.json",

		"tauri.microsoftstore.conf.json",

		"app-icon.svg",
	] {
		assert!(
			!Inventory.Files.iter().any(|Each| Each == Excluded),

			"excluded file {Excluded} was watched: {:?}",

			Inventory.Files
		);
	}

	let Directive = super::Directive::Fn(&Inventory);

	for Excluded in ["Documentation", "Test", "Generated", "TypeScript"] {
		assert!(
			!Directive.iter().any(|Each| Each.contains(Excluded)),

			"excluded directory {Excluded} leaked a directive: {Directive:?}"
		);
	}

	let Before = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot before");

	std::fs::write(Package.join("Documentation/New.md"), "docs\n")
		.expect("docs write");

	std::fs::write(Package.join("Test/New.rs"), "test\n").expect("test write");

	std::fs::write(Package.join("Generated/New.rs"), "generated\n")
		.expect("generated write");

	let Ignored = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot ignored");

	assert_eq!(
		Ignored, Before,

		"changes outside semantic entries must not move the revision"
	);

	std::fs::write(Package.join("Source/New.rs"), "pub const New:u32 = 2;\n")
		.expect("source write");

	let Changed = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot changed");

	assert!(
		Changed != Before,

		"a semantic source change must move the revision"
	);

	assert!(
		Changed.Changed.iter().any(|Each| Each.Path == "Source/New.rs"),

		"missing Source/New.rs in {:?}",

		Changed.Changed
	);
}

/// A package that is the repository root never watches or hashes `.git`.
#[test]
fn Repository_Root_Inventory_Excludes_Git_Metadata() {

	let Root = std::env::temp_dir().join(format!(
		"land-identity-root-inventory-{}",

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Source")).expect("source directory");

	std::fs::write(Root.join("Cargo.toml"), "[package]\nname = \"Root\"\nversion = \"0.0.1\"\n")
		.expect("manifest");

	std::fs::write(Root.join("Source/Lib.rs"), "pub const Value:u32 = 1;\n")
		.expect("source");

	let Repository = git2::Repository::init(&Root).expect("init repository");

	{
		let mut Config = Repository.config().expect("config");

		Config.set_str("user.name", "Land Test").expect("name");

		Config.set_str("user.email", "test@editor.land").expect("email");
	}

	let Signature =
		git2::Signature::now("Land Test", "test@editor.land").expect("signature");

	let Tree = {
		let mut Index = Repository.index().expect("index");

		for Relative in ["Cargo.toml", "Source/Lib.rs"] {
			Index.add_path(std::path::Path::new(Relative)).expect("stage");
		}

		Index.write().expect("write index");

		Repository
			.find_tree(Index.write_tree().expect("write tree"))
			.expect("find tree")
	};

	Repository
		.commit(Some("HEAD"), &Signature, &Signature, "initial", &Tree, &[])
		.expect("commit");

	let Inventory = super::Read::Fn(&Root).expect("read root inventory");

	assert!(
		!Inventory.Directories.iter().any(|Each| Each == ".git"),

		"the repository metadata directory must not be watched: {:?}",

		Inventory.Directories
	);

	assert!(
		!Inventory.Files.iter().any(|Each| Each == ".git"),

		"the repository metadata file must not be watched: {:?}",

		Inventory.Files
	);

	assert!(Inventory.Directories.iter().any(|Each| Each == "Source"));

	assert!(Inventory.Files.iter().any(|Each| Each == "Cargo.toml"));

	let Directive = super::Directive::Fn(&Inventory);

	assert!(
		!Directive.iter().any(|Each| Each.ends_with("/.git") || Each.ends_with("=.git")),

		"a bare .git directory directive leaked: {Directive:?}"
	);

	assert!(
		!Directive.iter().any(|Each| Each.contains(".git/index")),

		"the volatile git index leaked: {Directive:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// An unrelated-package commit moves the provenance fields (`Reference`,
/// `Commit`) but leaves this package's revision digest unchanged because the
/// digest seals the package-scoped semantic tree only.
#[test]
fn Unrelated_Package_Commit_Leaves_Revision_Digest_Stable() {

	let Fixture = Fixture::New("unrelated-commit");

	let Package = Fixture.Package();

	let Repository = Fixture.Repository();

	std::fs::create_dir_all(Fixture.Root.join("Element/Other"))
		.expect("other package directory");

	std::fs::write(
		Fixture.Root.join("Element/Other/Cargo.toml"),

		"[package]\nname = \"Other\"\nversion = \"0.0.1\"\n",
	)
	.expect("other manifest");

	{
		let Signature = git2::Signature::now("Land Test", "test@editor.land")
			.expect("signature");

		let Tree = {
			let mut Index = Repository.index().expect("index");

			Index
				.add_path(std::path::Path::new("Element/Other/Cargo.toml"))
				.expect("stage other manifest");

			Index.write().expect("write index");

			Repository
				.find_tree(Index.write_tree().expect("write tree"))
				.expect("find tree")
		};

		let Parent = Repository
			.head()
			.expect("head")
			.peel_to_commit()
			.expect("parent commit");

		Repository
			.commit(
				Some("HEAD"),

				&Signature,

				&Signature,

				"unrelated package",

				&Tree,

				&[&Parent],
			)
			.expect("commit");
	}

	let Before = super::Read::Fn(&Package).expect("inventory before");

	let Snapshot_Before =
		crate::Snapshot::Read::Fn(&Before).expect("snapshot before");

	let Digest_Before = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Snapshot_Before,
	);

	let After = super::Read::Fn(&Package).expect("inventory after");

	let Snapshot_After =
		crate::Snapshot::Read::Fn(&After).expect("snapshot after");

	let Digest_After = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Snapshot_After,
	);

	assert_ne!(
		Snapshot_After.Commit, Snapshot_Before.Commit,

		"the unrelated commit must move the provenance commit"
	);

	assert_eq!(
		Snapshot_After.Tree, Snapshot_Before.Tree,

		"the unrelated commit must not change this package's semantic tree"
	);

	assert_eq!(
		Digest_After, Digest_Before,

		"an unrelated-package commit must not move the revision identity"
	);
}

/// This package's content change moves the revision digest while a
/// modification-time-only change keeps it: the tree hashes content, not file
/// metadata.
#[test]
fn Own_Package_Source_Change_Moves_Revision_And_Mtime_Only_Does_Not() {

	let Fixture = Fixture::New("package-scoped-revision");

	let Package = Fixture.Package();

	std::fs::create_dir_all(Package.join("Source")).expect("source dir");

	let Source = Package.join("Source/Value.rs");

	std::fs::write(&Source, "pub const Value:u32 = 1;\n").expect("source");

	let Inventory = super::Read::Fn(&Package).expect("inventory");

	let Before = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot before");

	let Digest_Before = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Before,
	);

	let File = std::fs::OpenOptions::new()
		.write(true)
		.open(&Source)
		.expect("open source");

	File
		.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3600))
		.expect("touch source");

	drop(File);

	let Touched = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot touched");

	let Digest_Touched = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Touched,
	);

	assert_eq!(
		Digest_Before, Digest_Touched,

		"a metadata-only change must not move the revision identity"
	);

	std::fs::write(&Source, "pub const Value:u32 = 2;\n").expect("change source");

	let Changed = crate::Snapshot::Read::Fn(&Inventory).expect("snapshot changed");

	let Digest_Changed = crate::Snapshot::Digest::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		&Changed,
	);

	assert_ne!(
		Digest_Before, Digest_Changed,

		"this package's source change must move the revision identity"
	);
}

/// The dependency digest seals the package's own resolved closure: an
/// unrelated-package dependency change in the same lockfile keeps it stable,
/// while a direct or transitive dependency change moves it.
#[test]
fn Dependency_Digest_Is_Package_Scoped() {

	let Fixture = Fixture::New("package-scoped-dependency");

	let Package = Fixture.Package();

	let Inventory = super::Read::Fn(&Package).expect("inventory");

	let Lock = Fixture.Root.join("Cargo.lock");

	let Base = [
		"version = 4",

		"",

		"[[package]]",

		"name = \"Demo\"",

		"version = \"0.0.1\"",

		"dependencies = [",

		" \"serde 1.0.0\",",

		"]",

		"",

		"[[package]]",

		"name = \"serde\"",

		"version = \"1.0.0\"",

		"source = \"registry+https://github.com/rust-lang/crates.io-index\"",

		"checksum = \"aaa\"",

		"dependencies = [",

		" \"itoa 1.0.0\",",

		"]",

		"",

		"[[package]]",

		"name = \"itoa\"",

		"version = \"1.0.0\"",

		"source = \"registry+https://github.com/rust-lang/crates.io-index\"",

		"checksum = \"ccc\"",

		"",

		"[[package]]",

		"name = \"Other\"",

		"version = \"0.0.1\"",

		"dependencies = [",

		" \"rand 0.8.0\",",

		"]",

		"",

		"[[package]]",

		"name = \"rand\"",

		"version = \"0.8.0\"",

		"source = \"registry+https://github.com/rust-lang/crates.io-index\"",

		"checksum = \"bbb\"",

		"",
	].join("\n");

	std::fs::write(&Lock, &Base).expect("base lockfile");

	let First = Dependency_Digest(&Inventory);

	// An unrelated package's dependency change leaves Demo's closure unchanged.
	let Unrelated = Base
		.replace("checksum = \"bbb\"", "checksum = \"ddd\"")
		.replace("rand 0.8.0", "rand 0.9.0")
		.replace("name = \"rand\"\nversion = \"0.8.0\"", "name = \"rand\"\nversion = \"0.9.0\"");

	assert_ne!(Base, Unrelated, "the unrelated lockfile fixture changed");

	std::fs::write(&Lock, &Unrelated).expect("unrelated lockfile");

	let Second = Dependency_Digest(&Inventory);

	assert_eq!(
		First, Second,

		"an unrelated-package dependency change must not move the dependency identity"
	);

	// A transitive dependency of Demo moves its closure.
	let Own = Unrelated.replace("checksum = \"ccc\"", "checksum = \"eee\"");

	std::fs::write(&Lock, &Own).expect("own lockfile");

	let Third = Dependency_Digest(&Inventory);

	assert_ne!(
		First, Third,

		"a transitive dependency change must move the dependency identity"
	);

	// A direct dependency change moves it too.
	let Direct = Own.replace("serde 1.0.0", "serde 1.0.1").replace(
		"name = \"serde\"\nversion = \"1.0.0\"",

		"name = \"serde\"\nversion = \"1.0.1\"",
	);

	std::fs::write(&Lock, &Direct).expect("direct lockfile");

	let Fourth = Dependency_Digest(&Inventory);

	assert_ne!(
		Third, Fourth,

		"a direct dependency change must move the dependency identity"
	);
}

/// The dependency digest of one inventory, requiring complete coverage.
fn Dependency_Digest(Inventory:&super::IdentityInventory) -> crate::Digest::IdentityDigest {

	match crate::Dependency::Fn(
		crate::Schema::IdentitySchema::Current,

		crate::Profile::IdentityProfile::Declared,

		Inventory,
	)
	.expect("the dependency resolution is readable")

	{
		crate::Coverage::IdentityCoverageEnum::Complete(Digest) => Digest,

		_ => panic!("the dependency coverage must be complete"),
	}
}

/// Contract law rows: closed Carrier families consumed by the inventory tests.
#[test]
fn Emit_Held_Law_Rows_For_Closed_Inventory_Families() {

	assert!(Carrier::Assert_Contract_Coverage().Validate().is_ok());
}

