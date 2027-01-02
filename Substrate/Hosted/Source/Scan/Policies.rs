//! # Hosted::Scan::Policies: the named skip-directory and file-extension policy tables for shared scans
//!
//! ## Contract
//!
//! - `Policy`: the closed set of named skip-directory scan policies
//!   (`Repository`, `Source_Tree`, `Tree_Digest`, `Rust_Source`,
//!   `TypeScript_Source`, `Strict_Source`, `Built_Output`, `Generated_Source`,
//!   `Generated_And_Dist`, `Rust_Generated_Documentation`,
//!   `Client_Generated_Documentation`, `First_Party_Source`, `Minimal`,
//!   `Carrier_Source`).
//! - `Policy::Skip_Directories`: the exact directory-name skip slice for that
//!   policy; callers keep their own extensions, suffixes, file predicates,
//!   root exclusions and error policy.
//! - `Policy::Name` / `Policy::All`: stable policy names and declaration order.
//! - `Extension_Policy`: the closed set of purpose-named file-extension policies
//!   (`Integrity_Source`, `Client_Source`, `Client_Astro_Source`,
//!   `Client_Runtime_Source`, `Webview_Source`). `Extension_Policy::Extensions`
//!   returns the exact bare extensions (without the leading dot) for
//!   `ScanOptionsRow::Extensions`, matched against the final path extension;
//!   `Extension_Policy::Suffixes` returns the exact dotted file-name suffixes
//!   for `ScanOptionsRow::Suffixes` and validator-local dotted-suffix walk
//!   options, matched with `ends_with`. A policy is expressed in exactly one
//!   representation; the other method returns an empty slice. `Name` / `All`
//!   mirror the skip policy table.
//! - `MUST` preserve the exact skip sets and extension lists callers used before
//!   consolidation; policy names describe scan intent, never a product or
//!   Element name. Extension policies never claim one universal list:
//!   validation, format-integrity scanning, webview scanning, formatter
//!   ownership and language detection are separate facts and keep their own
//!   policies (or stay local when single-consumer); client validation scans
//!   use the dotted `Client_*` policies.
//!
//! ## Limits
//!
//! - Plain policy data only: directory names and extension/suffix patterns.
//!   Filesystem walking, matching semantics (`Extensions` final-extension
//!   equality, `Suffixes` `ends_with` on the file name, both case-sensitive),
//!   filtering order and error policy stay with `Files`, `Options` and each
//!   caller. No cache, gate, ratchet or container algebra lives here.

/// One named directory-skip policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
	Repository,
	Source_Tree,
	Tree_Digest,
	Rust_Source,
	TypeScript_Source,
	Strict_Source,
	Built_Output,
	Generated_Source,
	Generated_And_Dist,
	Rust_Generated_Documentation,
	Client_Generated_Documentation,
	First_Party_Source,
	Minimal,
	Carrier_Source,
}

const REPOSITORY: &[&str] =
	&["Target", "node_modules", ".git", ".turbo", ".astro", "dist", "coverage"];

const SOURCE_TREE: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	"Documentation",
	"dist",
	"build",
];

const TREE_DIGEST: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	"bin",
	"obj",
	"dist",
	"out",
];

const RUST_SOURCE: &[&str] = &[
	"Target",
	"node_modules",
	".git",
	"Generated",
	"dist",
	"Documentation",
	".turbo",
	".astro",
	"coverage",
];

const TYPESCRIPT_SOURCE: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	"vendor",
	"vendored",
	"third_party",
	"Generated",
	"generated",
	"dist",
	"Documentation",
	"coverage",
	".turbo",
	".astro",
	"Dependency",
	"doc",
];

const STRICT_SOURCE: &[&str] = &[
	"Target",
	"node_modules",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
	".ruff_cache",
	".vitest-cache",
	"doc",
];

const BUILT_OUTPUT: &[&str] = &["node_modules", "Target"];

const GENERATED_SOURCE: &[&str] = &["Target", "node_modules", "Generated"];

const GENERATED_AND_DIST: &[&str] =
	&["Target", "node_modules", "Generated", "dist"];

const RUST_GENERATED_DOCUMENTATION: &[&str] =
	&["Target", "node_modules", "Generated", "Documentation"];

const CLIENT_GENERATED_DOCUMENTATION: &[&str] = &[
	"Target",
	"node_modules",
	"Generated",
	"dist",
	"Documentation",
];

const FIRST_PARTY_SOURCE: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	"Generated",
	"generated",
	"Documentation",
	"dist",
	".git",
];

const MINIMAL: &[&str] = &["node_modules", ".git"];

const CARRIER_SOURCE: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	"dist",
	".git",
	".turbo",
	".astro",
	"coverage",
	"Documentation",
	"Generated",
	"Rust",
];

impl Policy {
	/// Every policy in declaration order.
	pub const ALL: &'static [Policy] = &[
		Policy::Repository,
		Policy::Source_Tree,
		Policy::Tree_Digest,
		Policy::Rust_Source,
		Policy::TypeScript_Source,
		Policy::Strict_Source,
		Policy::Built_Output,
		Policy::Generated_Source,
		Policy::Generated_And_Dist,
		Policy::Rust_Generated_Documentation,
		Policy::Client_Generated_Documentation,
		Policy::First_Party_Source,
		Policy::Minimal,
		Policy::Carrier_Source,
	];

	/// Every policy in declaration order.
	pub const fn All() -> &'static [Policy] { Self::ALL }

	/// Stable policy name used in diagnostics and tests.
	pub const fn Name(self) -> &'static str {
		match self {
			Policy::Repository => "repository",
			Policy::Source_Tree => "source-tree",
			Policy::Tree_Digest => "tree-digest",
			Policy::Rust_Source => "rust-source",
			Policy::TypeScript_Source => "typescript-source",
			Policy::Strict_Source => "strict-source",
			Policy::Built_Output => "built-output",
			Policy::Generated_Source => "generated-source",
			Policy::Generated_And_Dist => "generated-and-dist",
			Policy::Rust_Generated_Documentation => "rust-generated-documentation",
			Policy::Client_Generated_Documentation => "client-generated-documentation",
			Policy::First_Party_Source => "first-party-source",
			Policy::Minimal => "minimal",
			Policy::Carrier_Source => "carrier-source",
		}
	}

	/// The exact directory names skipped by this policy.
	pub const fn Skip_Directories(self) -> &'static [&'static str] {
		match self {
			Policy::Repository => REPOSITORY,
			Policy::Source_Tree => SOURCE_TREE,
			Policy::Tree_Digest => TREE_DIGEST,
			Policy::Rust_Source => RUST_SOURCE,
			Policy::TypeScript_Source => TYPESCRIPT_SOURCE,
			Policy::Strict_Source => STRICT_SOURCE,
			Policy::Built_Output => BUILT_OUTPUT,
			Policy::Generated_Source => GENERATED_SOURCE,
			Policy::Generated_And_Dist => GENERATED_AND_DIST,
			Policy::Rust_Generated_Documentation => RUST_GENERATED_DOCUMENTATION,
			Policy::Client_Generated_Documentation => CLIENT_GENERATED_DOCUMENTATION,
			Policy::First_Party_Source => FIRST_PARTY_SOURCE,
			Policy::Minimal => MINIMAL,
			Policy::Carrier_Source => CARRIER_SOURCE,
		}
	}
}

/// One named file-extension policy for shared scans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extension_Policy {
	/// Structural-integrity scan of first-party Rust and TypeScript/JavaScript
	/// source: dotted file-name suffixes for `ScanOptionsRow::Suffixes`.
	Integrity_Source,

	/// Client source trees scanned for compile-time define and environment
	/// constraints (no Astro components): dotted file-name suffixes for
	/// `ScanOptionsRow::Suffixes`.
	Client_Source,

	/// Client source trees that include Astro components, scanned for
	/// compile-time define and environment constraints: dotted file-name
	/// suffixes for `ScanOptionsRow::Suffixes`.
	Client_Astro_Source,

	/// Client runtime modules scanned for forbidden runtime TypeScript
	/// compile/parse APIs, including Astro components: dotted file-name
	/// suffixes for `ScanOptionsRow::Suffixes`.
	Client_Runtime_Source,

	/// Authored source scanned for webview plugin usage: bare exact extensions
	/// for `ScanOptionsRow::Extensions`.
	Webview_Source,
}

const INTEGRITY_SOURCE_SUFFIXES: &[&str] = &[
	".rs", ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs",
];

const CLIENT_SOURCE_SUFFIXES: &[&str] = &[".ts", ".tsx", ".js", ".jsx", ".mjs"];

const CLIENT_ASTRO_SOURCE_SUFFIXES: &[&str] =
	&[".ts", ".tsx", ".js", ".jsx", ".mjs", ".astro"];

const CLIENT_RUNTIME_SOURCE_SUFFIXES: &[&str] = &[
	".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".astro",
];

const WEBVIEW_SOURCE_EXTENSIONS: &[&str] = &[
	"ts", "tsx", "cts", "js", "mjs", "cjs", "astro", "html", "vue", "svelte",
];

impl Extension_Policy {
	/// Every extension policy in declaration order.
	pub const ALL: &'static [Extension_Policy] = &[
		Extension_Policy::Integrity_Source,
		Extension_Policy::Client_Source,
		Extension_Policy::Client_Astro_Source,
		Extension_Policy::Client_Runtime_Source,
		Extension_Policy::Webview_Source,
	];

	/// Every extension policy in declaration order.
	pub const fn All() -> &'static [Extension_Policy] { Self::ALL }

	/// Stable policy name used in diagnostics and tests.
	pub const fn Name(self) -> &'static str {
		match self {
			Extension_Policy::Integrity_Source => "integrity-source",
			Extension_Policy::Client_Source => "client-source",
			Extension_Policy::Client_Astro_Source => "client-astro-source",
			Extension_Policy::Client_Runtime_Source => "client-runtime-source",
			Extension_Policy::Webview_Source => "webview-source",
		}
	}

	/// The exact bare file extensions (without the leading dot) for
	/// `ScanOptionsRow::Extensions`; empty when the policy is expressed as
	/// dotted suffixes only.
	pub const fn Extensions(self) -> &'static [&'static str] {
		match self {
			Extension_Policy::Integrity_Source => &[],
			Extension_Policy::Client_Source => &[],
			Extension_Policy::Client_Astro_Source => &[],
			Extension_Policy::Client_Runtime_Source => &[],
			Extension_Policy::Webview_Source => WEBVIEW_SOURCE_EXTENSIONS,
		}
	}

	/// The exact dotted file-name suffixes for `ScanOptionsRow::Suffixes`;
	/// empty when the policy is expressed as bare extensions only.
	pub const fn Suffixes(self) -> &'static [&'static str] {
		match self {
			Extension_Policy::Integrity_Source => INTEGRITY_SOURCE_SUFFIXES,
			Extension_Policy::Client_Source => CLIENT_SOURCE_SUFFIXES,
			Extension_Policy::Client_Astro_Source => CLIENT_ASTRO_SOURCE_SUFFIXES,
			Extension_Policy::Client_Runtime_Source => {
				CLIENT_RUNTIME_SOURCE_SUFFIXES
			},
			Extension_Policy::Webview_Source => &[],
		}
	}
}

#[cfg(test)]
mod Test {
	use super::{Extension_Policy, Policy};

	use crate::Scan;

	fn Contains(Policy: Policy, Name: &str) -> bool {
		Policy.Skip_Directories().iter().any(|Each| *Each == Name)
	}

	#[test]
	fn Policies_AreUniqueAndNonEmpty() {
		let mut Names: Vec<&'static str> = Vec::new();

		for Each in Policy::All() {
			assert!(!Each.Name().is_empty());

			assert!(!Names.contains(&Each.Name()), "duplicate {}", Each.Name());

			Names.push(Each.Name());

			let Dirs = Each.Skip_Directories();

			assert!(!Dirs.is_empty(), "{}", Each.Name());

			let mut Seen: Vec<&str> = Vec::new();

			for &Dir in Dirs {
				assert!(!Dir.is_empty(), "{}", Each.Name());

				assert!(!Seen.contains(&Dir), "{} repeats {Dir}", Each.Name());

				Seen.push(Dir);
			}
		}
	}

	#[test]
	fn Policies_PreserveExpectedSkipMembers() {
		assert!(Contains(Policy::Repository, ".turbo"));
		assert!(!Contains(Policy::Repository, "Generated"));
		assert!(Contains(Policy::Source_Tree, "build"));
		assert!(!Contains(Policy::Source_Tree, "Generated"));
		assert!(Contains(Policy::Tree_Digest, "bin"));
		assert!(Contains(Policy::Tree_Digest, "out"));
		assert!(!Contains(Policy::Tree_Digest, "Documentation"));
		assert!(Contains(Policy::Rust_Source, "Generated"));
		assert!(Contains(Policy::Rust_Source, ".astro"));
		assert!(Contains(Policy::TypeScript_Source, "third_party"));
		assert!(Contains(Policy::TypeScript_Source, "Dependency"));
		assert!(Contains(Policy::Strict_Source, ".vitest-cache"));
		assert_eq!(Policy::Built_Output.Skip_Directories(), &["node_modules", "Target"][..]);
		assert!(Contains(Policy::Generated_Source, "Generated"));
		assert!(!Contains(Policy::Generated_Source, "dist"));
		assert!(Contains(Policy::Generated_And_Dist, "dist"));
		assert!(!Contains(Policy::Generated_And_Dist, "Documentation"));
		assert!(Contains(Policy::Rust_Generated_Documentation, "Documentation"));
		assert!(!Contains(Policy::Rust_Generated_Documentation, "dist"));
		assert!(Contains(Policy::Client_Generated_Documentation, "dist"));
		assert!(Contains(Policy::First_Party_Source, "generated"));
		assert!(!Contains(Policy::First_Party_Source, "build"));
		assert_eq!(Policy::Minimal.Skip_Directories(), &["node_modules", ".git"][..]);
		assert!(Contains(Policy::Carrier_Source, "Rust"));
	}

	#[test]
	fn Extension_Policies_AreUniqueAndRepresentedOnce() {
		let mut Names: Vec<&'static str> = Vec::new();

		for Each in Extension_Policy::All() {
			assert!(!Each.Name().is_empty());

			assert!(!Names.contains(&Each.Name()), "duplicate {}", Each.Name());

			Names.push(Each.Name());

			let Extensions = Each.Extensions();

			let Suffixes = Each.Suffixes();

			assert_ne!(
				Extensions.is_empty(),
				Suffixes.is_empty(),
				"{} must use exactly one representation",
				Each.Name()
			);

			let Patterns: &[&str] = if Extensions.is_empty() {
				Suffixes
			} else {
				Extensions
			};

			let mut Seen: Vec<&str> = Vec::new();

			for &Pattern in Patterns {
				assert!(!Pattern.is_empty(), "{}", Each.Name());

				assert!(!Seen.contains(&Pattern), "{} repeats {Pattern}", Each.Name());

				Seen.push(Pattern);
			}
		}
	}

	#[test]
	fn Extension_Policies_PreserveExactPatterns() {
		assert_eq!(
			Extension_Policy::Integrity_Source.Suffixes(),
			&[
				".rs", ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs",
				".cjs",
			][..]
		);

		assert!(Extension_Policy::Integrity_Source.Extensions().is_empty());

		assert!(
			Extension_Policy::Integrity_Source
				.Suffixes()
				.iter()
				.all(|Each| Each.starts_with('.') && Each.len() > 1)
		);

		assert_eq!(
			Extension_Policy::Client_Source.Suffixes(),
			&[".ts", ".tsx", ".js", ".jsx", ".mjs"][..]
		);

		assert!(Extension_Policy::Client_Source.Extensions().is_empty());

		assert!(
			Extension_Policy::Client_Source
				.Suffixes()
				.iter()
				.all(|Each| Each.starts_with('.') && Each.len() > 1)
		);

		assert_eq!(
			Extension_Policy::Client_Astro_Source.Suffixes(),
			&[".ts", ".tsx", ".js", ".jsx", ".mjs", ".astro"][..]
		);

		assert!(
			Extension_Policy::Client_Astro_Source
				.Extensions()
				.is_empty()
		);

		assert!(
			Extension_Policy::Client_Astro_Source
				.Suffixes()
				.iter()
				.all(|Each| Each.starts_with('.') && Each.len() > 1)
		);

		assert_eq!(
			Extension_Policy::Client_Runtime_Source.Suffixes(),
			&[".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".astro"][..]
		);

		assert!(
			Extension_Policy::Client_Runtime_Source
				.Extensions()
				.is_empty()
		);

		assert!(
			Extension_Policy::Client_Runtime_Source
				.Suffixes()
				.iter()
				.all(|Each| Each.starts_with('.') && Each.len() > 1)
		);

		assert_eq!(
			Extension_Policy::Webview_Source.Extensions(),
			&[
				"ts", "tsx", "cts", "js", "mjs", "cjs", "astro", "html",
				"vue", "svelte",
			][..]
		);

		assert!(Extension_Policy::Webview_Source.Suffixes().is_empty());

		assert!(
			Extension_Policy::Webview_Source
				.Extensions()
				.iter()
				.all(|Each| !Each.starts_with('.'))
		);
	}

	#[test]
	fn Extension_Policies_FilterMatchingFiles() {
		let Root = std::env::temp_dir().join(format!(
			"hosted-scan-extension-policies-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.expect("clock")
				.as_nanos()
		));

		std::fs::create_dir_all(&Root).expect("dir");

		for Name in [
			"a.rs", "b.ts", "c.mts", "d.astro", "e.html", "f.md", "g.txt",
			"h.cjs", "i.jsx", "j.mjs",
		] {
			std::fs::write(Root.join(Name), "x").expect("file");
		}

		fn Names(
			Directory: &std::path::Path,
			Options: &Scan::Options::ScanOptionsRow<'_>,
		) -> Vec<String> {
			let mut Names: Vec<String> = Scan::Files::Try(Directory, Options)
				.expect("scan")
				.into_iter()
				.map(|Each| {
					Each.file_name()
						.expect("name")
						.to_string_lossy()
						.to_string()
				})
				.collect();

			Names.sort();

			Names
		}

		let Integrity = Names(
			&Root,
			&Scan::Options::ScanOptionsRow {
				Suffixes: Extension_Policy::Integrity_Source.Suffixes(),
				..Scan::Options::ScanOptionsRow::default()
			},
		);

		assert_eq!(
			Integrity,
			vec!["a.rs", "b.ts", "c.mts", "h.cjs", "i.jsx", "j.mjs"]
		);

		let Webview = Names(
			&Root,
			&Scan::Options::ScanOptionsRow {
				Extensions: Extension_Policy::Webview_Source.Extensions(),
				..Scan::Options::ScanOptionsRow::default()
			},
		);

		assert_eq!(
			Webview,
			vec!["b.ts", "d.astro", "e.html", "h.cjs", "j.mjs"]
		);

		let Client = Names(
			&Root,
			&Scan::Options::ScanOptionsRow {
				Suffixes: Extension_Policy::Client_Source.Suffixes(),
				..Scan::Options::ScanOptionsRow::default()
			},
		);

		assert_eq!(Client, vec!["b.ts", "i.jsx", "j.mjs"]);

		let Client_Astro = Names(
			&Root,
			&Scan::Options::ScanOptionsRow {
				Suffixes: Extension_Policy::Client_Astro_Source.Suffixes(),
				..Scan::Options::ScanOptionsRow::default()
			},
		);

		assert_eq!(
			Client_Astro,
			vec!["b.ts", "d.astro", "i.jsx", "j.mjs"]
		);

		let Client_Runtime = Names(
			&Root,
			&Scan::Options::ScanOptionsRow {
				Suffixes: Extension_Policy::Client_Runtime_Source.Suffixes(),
				..Scan::Options::ScanOptionsRow::default()
			},
		);

		assert_eq!(
			Client_Runtime,
			vec!["b.ts", "d.astro", "h.cjs", "i.jsx", "j.mjs"]
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Policies_FilterRealDirectoriesAndKeepIncludedSiblings() {
		let Root = std::env::temp_dir().join(format!(
			"hosted-scan-policies-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.expect("clock")
				.as_nanos()
		));

		for Dir in [
			"src",
			"build",
			"Target",
			"Generated",
			"generated",
			"Documentation",
			"dist",
			"node_modules",
			".git",
			".turbo",
		] {
			std::fs::create_dir_all(Root.join(Dir)).expect("dir");

			std::fs::write(Root.join(Dir).join("x.rs"), "x").expect("file");
		}

		fn Scan_With(Root: &std::path::Path, Dirs: &[&str]) -> Vec<std::path::PathBuf> {
			Scan::Files::Try(
				Root,
				&Scan::Options::ScanOptionsRow {
					Extensions: &["rs"],
					Skip_Directories: Dirs,
					Follow_Links: true,
					Refuse_Errors: true,
					..Scan::Options::ScanOptionsRow::default()
				},
			)
			.expect("scan")
		}

		fn Roots(Files: Vec<std::path::PathBuf>) -> Vec<String> {
			let mut Names: Vec<String> = Files
				.into_iter()
				.map(|Each| {
					Each.parent()
						.expect("parent")
						.file_name()
						.expect("name")
						.to_string_lossy()
						.to_string()
				})
				.collect();

			Names.sort();

			Names
		}

		let First = Roots(Scan_With(&Root, Policy::First_Party_Source.Skip_Directories()));

		assert_eq!(First, vec![".turbo", "build", "src"]);

		let Source = Roots(Scan_With(&Root, Policy::Source_Tree.Skip_Directories()));

		assert_eq!(Source, vec![".turbo", "Generated", "generated", "src"]);

		let Generated = Roots(Scan_With(&Root, Policy::Generated_Source.Skip_Directories()));

		assert_eq!(
			Generated,
			vec![".git", ".turbo", "Documentation", "build", "dist", "generated", "src"]
		);

		let All = Roots(Scan_With(&Root, &[]));

		assert_eq!(All.len(), 10);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
