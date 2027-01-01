//! # Identity::Dependency: the resolution the build was made with
//!
//! ## Contract
//!
//! - `Fn(Schema, Profile, &Inventory::IdentityInventory) ->
//!   Error::Result::ErrorResultType<Coverage::IdentityCoverageEnum>`: read the lockfile text named by
//!   `Inventory.Lock`, resolve the package's own dependency closure from the
//!   lockfile, seal that closure under the `Dependency` question, and return
//!   `Complete` coverage.
//! - `MUST` make the dependency digest package-scoped: the package's own
//!   resolved dependency closure (direct and transitive `[[package]]` rows with
//!   name, version, source and checksum, sorted) is sealed, so an
//!   unrelated-package dependency change in the same workspace lockfile leaves
//!   this package's dependency identity unchanged.
//! - `MUST` fall back to sealing the lockfile's own text when the package name,
//!   the lockfile parse or the package's lock entry cannot be resolved (a
//!   conservative over-invalidation, never a stale hit).
//! - `MUST` derive the namespace from `Domain::Name::Fn` with the `Dependency`
//!   question (mechanism: fixed call).
//! - Refuses a missing `Inventory.Lock`, naming the first probed absent path or
//!   `the package` (mechanism: `Error::IdentityErrorEnum::Refused`).
//! - Refuses an unreadable lockfile (mechanism: `Result` with
//!   `Error::IdentityErrorEnum::IO`).
//!
//! ## Limits
//!
//! - Does not search for the lockfile; `Inventory::Fn` resolved it.
//! - Does not parse Cargo.toml beyond `[package].name` and does not report
//!   per-crate versions.
//! - Does not put a path into the digest; only the resolved closure rows (or
//!   the fallback lockfile text) enter.
//! - A lockfile with no `[[package]]` rows at all (for example a placeholder
//!   `version = 4` lock) seals an empty closure rather than refusing.
//!
//! Because: a build's bytes depend on which versions resolved for this
//! package, and the lockfile is the one file that states the resolution.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

/// The dependency resolution of the package the inventory names.
///
/// # Errors
///
/// Returns `Err` when the inventory declares no lockfile or the lockfile
/// cannot be read.
pub fn Fn(
	Schema: Schema::IdentitySchema,

	Profile: Profile::IdentityProfile,

	Inventory: &Inventory::IdentityInventory,
) -> super::Error::Result::ErrorResultType<Coverage::IdentityCoverageEnum> {

	let At = match &Inventory.Lock {
		Some(Each) => std::path::PathBuf::from(Each),

		None => {
			// The nearest declared absence is the first path that was probed,
			// so the refusal can say where the resolution was looked for.
			let Probe = Inventory
				.Absent
				.first()
				.cloned()
				.unwrap_or_else(|| "the package".to_string());

			return Err(super::Error::IdentityErrorEnum::Refused(format!(
				"no Cargo.lock at {Probe} or above it, so no resolution can \
				 be named"
			)));
		},
	};

	let Text = std::fs::read_to_string(&At).map_err(|Each| {
		super::Error::IdentityErrorEnum::IO(format!("{}: {Each}", At.display()))
	})?;

	let Closure = Package_Name(&Inventory.Package)
		.and_then(|Name| {
			let Packages = Lock_Packages(&Text)?;

			let Rows = Closure_Rows(&Packages, &Name)?;

			let mut Out = String::from("land.identity.dependency-closure/1\n");

			for Row in Rows {
				Out.push_str(&Row);

				Out.push('\n');
			}

			Some(Out)
		})
		.unwrap_or_else(|| Text.clone());

	let Name = Domain::Name::Fn(
		Domain::Question::DomainQuestion::Dependency,

		&Schema,

		Profile,
	);

	Ok(Coverage::IdentityCoverageEnum::Complete(Seal::Fn(
		Profile,

		&Name,

		Closure.as_str(),
	)))
}

/// One `[[package]]` row of the lockfile.
struct Lock_Package {

	Name: String,

	Version: String,

	Source: String,

	Checksum: String,

	Dependencies: Vec<String>,
}

/// The package name from `<Package>/Cargo.toml` (`[package].name`).
fn Package_Name(Package: &str) -> Option<String> {

	let Text = std::fs::read_to_string(
		std::path::Path::new(Package).join("Cargo.toml"),
	)
	.ok()?;

	let Value: toml::Value = toml::from_str(&Text).ok()?;

	Some(Value.get("package")?.get("name")?.as_str()?.to_string())
}

/// Parse the lockfile's `[[package]]` rows; `None` when the lockfile is not
/// valid TOML or its package table is malformed. A lockfile with no package
/// rows yields an empty list.
fn Lock_Packages(Text: &str) -> Option<Vec<Lock_Package>> {

	let Value: toml::Value = toml::from_str(Text).ok()?;

	let Packages = match Value.get("package") {
		Some(toml::Value::Array(Each)) => Each,

		None => return Some(Vec::new()),

		Some(_) => return None,
	};

	let mut Out: Vec<Lock_Package> = Vec::with_capacity(Packages.len());

	for Each in Packages {
		let Table = Each.as_table()?;

		let Name = Table.get("name")?.as_str()?.to_string();

		let Version = Table.get("version")?.as_str()?.to_string();

		let Source = Table
			.get("source")
			.and_then(|Each| Each.as_str())
			.unwrap_or("")
			.to_string();

		let Checksum = Table
			.get("checksum")
			.and_then(|Each| Each.as_str())
			.unwrap_or("")
			.to_string();

		let Dependencies: Vec<String> = match Table.get("dependencies") {
			Some(toml::Value::Array(List)) => {
				List.iter()
					.filter_map(|Each| Each.as_str().map(str::to_string))
					.collect()
			},

			None => Vec::new(),

			Some(_) => return None,
		};

		Out.push(Lock_Package {
			Checksum,
			Dependencies,
			Name,
			Source,
			Version,
		});
	}

	Some(Out)
}

/// The canonical sorted closure rows of `Root_Name`'s resolved dependencies, or
/// `None` when the root package cannot be resolved unambiguously (the caller
/// then falls back to the whole lockfile text).
fn Closure_Rows(
	Packages: &[Lock_Package],

	Root_Name: &str,
) -> Option<Vec<String>> {

	let mut Roots: Vec<usize> = Packages
		.iter()
		.enumerate()
		.filter(|(_, Each)| Each.Name == Root_Name && Each.Source.is_empty())
		.map(|(Index, _)| Index)
		.collect();

	if Roots.is_empty() {
		Roots = Packages
			.iter()
			.enumerate()
			.filter(|(_, Each)| Each.Name == Root_Name)
			.map(|(Index, _)| Index)
			.collect();
	}

	if Roots.is_empty() {
		return match Packages.is_empty() {
			true => Some(Vec::new()),

			false => None,
		};
	}

	let mut Visited: bbtree::unsync::BBTreeSet<usize> =
		bbtree::unsync::BBTreeSet::new();

	let mut Pending: Vec<usize> = Roots.clone();

	while let Some(Index) = Pending.pop() {
		if !Visited.insert(Index) {
			continue;
		}

		for Dependency in &Packages[Index].Dependencies {
			for Target in Resolve(Packages, Dependency) {
				Pending.push(Target);
			}
		}
	}

	let mut Rows: Vec<String> = Visited
		.into_iter()
		.filter(|Index| !Roots.contains(Index))
		.map(|Index| {
			let Each = &Packages[Index];

			format!(
				"{}\t{}\t{}\t{}",

				Each.Name, Each.Version, Each.Source, Each.Checksum
			)
		})
		.collect();

	Rows.sort();

	Rows.dedup();

	Some(Rows)
}

/// Resolve one lockfile dependency string (`name`, `name version` or
/// `name version (source)`) to matching package indices.
fn Resolve(Packages: &[Lock_Package], Dependency: &str) -> Vec<usize> {

	let Tokens: Vec<&str> = Dependency.split_whitespace().collect();

	let Some(Name) = Tokens.first().copied() else {
		return Vec::new();
	};

	let mut Version: Option<&str> = None;

	let mut Source: Option<&str> = None;

	for Token in &Tokens[1..] {
		if let Some(Inner) = Token.strip_prefix('(') {
			Source = Some(Inner.strip_suffix(')').unwrap_or(Inner));
		} else if Version.is_none() {
			Version = Some(Token);
		}
	}

	Packages
		.iter()
		.enumerate()
		.filter(|(_, Each)| {
			Each.Name == Name
				&& Version.is_none_or(|Expected| Each.Version == Expected)

				&& Source.is_none_or(|Expected| Each.Source == Expected)
		})
		.map(|(Index, _)| Index)
		.collect()
}

use super::{Coverage, Digest, Domain, Inventory, Profile, Schema, Seal};
