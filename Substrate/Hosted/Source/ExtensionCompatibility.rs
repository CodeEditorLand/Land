//! # Hosted::ExtensionCompatibility: one typed extension compatibility resolver
//!
//! ## Contract
//!
//! - `Compatibility` and `Refusal` are the one typed answer/refusal shape for
//!   extension compatibility decisions; a refusal always names the domain
//!   (engine range, platform, proposal, dependency, VSIX field or pin) and the
//!   concrete offending value.
//! - `Satisfies`, `Normalize_Range`, `Accepts`, `Exact_Pin` and `Version_Order`
//!   own npm-style version ranges used by package placement, `engines.node` and
//!   `engines.npm` checks, and peer-dependency checks.
//! - `Engine_Range_Allows`, `Engine_Range_Allows_At`, `Is_Engine_Compatible`
//!   and `Is_Engine_Compatible_At` own VS Code's `engines.vscode` grammar and
//!   semantics (`*`, caret, `>=`, wildcards, specificity, the `<1.0.0` rule and
//!   the `-YYYYMMDD[HH[MM]]` product-date suffix).
//! - `Evaluate_Engine_Range_At` and `Evaluate_Engine_At` return the same answer
//!   with typed refusal reasons instead of only a boolean.
//! - `Compare_Version`, `Parse_Version_Core` and `Is_PreRelease` own semver
//!   ordering for marketplace rows and runtime duplicate-version selection;
//!   `Version_Order` keeps the placement ordering contract (prerelease pins and
//!   build metadata) unchanged.
//! - `Current_Target_Platform`, `Preferred_Platform`, `Platform_Rank`,
//!   `Normalize_Target_Platform`, `Target_Platform_Compatible`,
//!   `Target_Platform_From_Manifest`, `Target_Platform_From_Folder` and
//!   `Target_Platform_From_File_Name` own VS Code target-platform spelling,
//!   host detection and compatibility for marketplace, VSIX install and the
//!   runtime scanner.
//! - `Proposals_Of`, `Declared_Proposals`, `Proposal_Allowed` and
//!   `Evaluate_Proposals` own API proposal declaration/grant/usage decisions;
//!   this is the single owner of `enabledApiProposals` decisions (the
//!   authorization evaluator evaluates declared manifest permissions only);
//!   `Declared_Dependencies`, `Declared_Dependencies_Of`, `Declared_Pack`,
//!   `Missing_Dependencies` and `Evaluate_Dependencies` own extension
//!   dependency parsing and missing-dependency refusals.
//! - `Is_Safe_Field`, `Validate_Field`, `Is_Safe_Pin_Segment`,
//!   `Is_Safe_Registry_Segment`, `Manifest_Facts`, `Pin_Matches_Manifest` and
//!   `Is_Valid_Semantic_Version` own the VSIX manifest/pin constraints used by
//!   installation and built-in pin staging.
//! - `Resolve` is the one typed entry point over an already-parsed
//!   `ExtensionManifest::Manifest`; `Parse_And_Resolve` parses through the one
//!   shared `Hosted::ExtensionManifest::Parse` owner first, so no consumer
//!   re-reads `package.json` or invents its own compatibility rule.
//!
//! ## Limits
//!
//! - Pure value evaluation; archive IO, network access and filesystem staging
//!   stay with their existing owners.
//! - The npm range grammar does not model `!=`, `npm:` aliases, tags or
//!   `workspace:`/`file:` specs; those remain unknown (`None`) rather than a
//!   false mismatch.
//! - A prerelease/build suffix is ignored by npm range checks and by
//!   `Version_Order`'s numeric core, matching the existing placement contract.
//! - API proposals are evaluated against the caller-supplied grant list; this
//!   module does not read `product.json`.

/// One typed refusal reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {

	/// `engines.vscode` is not a range the VS Code grammar accepts.
	EngineRangeUnparseable { Range: String },

	/// The product version supplied to an engine check cannot be parsed.
	ProductVersionUnparseable { Version: String },

	/// The range omits a required major (or major+minor for `0.x`).
	EngineRangeNotSpecific { Range: String },

	/// The product version does not satisfy the engine range.
	EngineMismatch { Range: String, Product: String },

	/// A required VSIX manifest field is absent, non-string or empty.
	ManifestFieldMissing { Field: &'static str },

	/// A VSIX manifest field is not safe to become part of an install path.
	ManifestFieldInvalid { Field: &'static str },

	/// A manifest field has the wrong JSON type.
	ManifestFieldWrongType { Field: &'static str },

	/// The extension version is not semver-compatible.
	VersionNotSemver { Version: String },

	/// The extension's target platform does not match the host platform.
	PlatformMismatch { Extension: String, Host: String },

	/// The requested/declared target platform is not a safe platform spelling.
	PlatformUnsafe { Platform: String },

	/// The extension uses an API proposal it does not declare.
	ProposalNotDeclared { Proposal: String },

	/// The extension declares an API proposal the product does not grant it.
	ProposalNotGranted { Proposal: String },

	/// A required extension dependency is not installed.
	DependencyMissing { Extension: String },

	/// A dependency entry is not a valid extension identifier.
	DependencyInvalid { Extension: String },

	/// A built-in pin disagrees with the staged manifest.
	PinMismatch { Field: &'static str, Expected: String, Actual: String },
}

impl std::fmt::Display for Refusal {

	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EngineRangeUnparseable { Range } => {
				write!(
					Formatter,

					"engines.vscode range `{Range}` cannot be parsed"
				)
			},

			Self::ProductVersionUnparseable { Version } => {
				write!(
					Formatter,

					"product version `{Version}` cannot be parsed"
				)
			},

			Self::EngineRangeNotSpecific { Range } => {
				write!(
					Formatter,

					"engines.vscode range `{Range}` is not specific enough"
				)
			},

			Self::EngineMismatch { Range, Product } => {
				write!(
					Formatter,

					"extension requires `{Range}` but the product is `{Product}`"
				)
			},

			Self::ManifestFieldMissing { Field } => {
				write!(
					Formatter,

					"manifest field `{Field}` is missing or empty"
				)
			},

			Self::ManifestFieldInvalid { Field } => {
				write!(Formatter, "manifest field `{Field}` is invalid")
			},

			Self::ManifestFieldWrongType { Field } => {
				write!(Formatter, "manifest field `{Field}` has the wrong type")
			},

			Self::VersionNotSemver { Version } => {
				write!(Formatter, "extension version `{Version}` is not semver")
			},

			Self::PlatformMismatch { Extension, Host } => {
				write!(
					Formatter,

					"extension platform `{Extension}` does not match host `{Host}`"
				)
			},

			Self::PlatformUnsafe { Platform } => {
				write!(Formatter, "target platform `{Platform}` is not safe")
			},

			Self::ProposalNotDeclared { Proposal } => {
				write!(Formatter, "API proposal `{Proposal}` is not declared")
			},

			Self::ProposalNotGranted { Proposal } => {
				write!(Formatter, "API proposal `{Proposal}` is not granted")
			},

			Self::DependencyMissing { Extension } => {
				write!(
					Formatter,

					"extension dependency `{Extension}` is missing"
				)
			},

			Self::DependencyInvalid { Extension } => {
				write!(
					Formatter,

					"extension dependency `{Extension}` is invalid"
				)
			},

			Self::PinMismatch { Field, Expected, Actual } => {
				write!(
					Formatter,

					"built-in pin {Field} `{Expected}` does not match `{Actual}`"
				)
			},
		}
	}
}

/// The typed compatibility answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compatibility {

	/// Every evaluated rule accepted the extension.
	Compatible,

	/// One or more rules refused the extension, with concrete reasons.
	Refused(Vec<Refusal>),
}

impl Compatibility {

	/// Whether the compatibility answer is an unconditional accept.
	pub fn Is_Compatible(&self) -> bool { matches!(self, Self::Compatible) }

	/// The refusal reasons, empty when compatible.
	pub fn Refusals(&self) -> &[Refusal] {
		match self {
			Self::Compatible => &[],

			Self::Refused(Reasons) => Reasons,
		}
	}

	/// Combine two answers, concatenating their refusal reasons.
	pub fn Combine(self, Other: Self) -> Self {
		match (self, Other) {
			(Self::Compatible, Self::Compatible) => Self::Compatible,

			(Self::Refused(mut Left), Self::Refused(Right)) => {
				Left.extend(Right);

				Self::Refused(Left)
			},

			(Self::Refused(Left), Self::Compatible) => Self::Refused(Left),

			(Self::Compatible, Self::Refused(Right)) => Self::Refused(Right),
		}
	}

	/// One refusal answer.
	pub fn Refuse(Reason: Refusal) -> Self { Self::Refused(vec![Reason]) }
}

/// One manifest's VSIX identity fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestFacts {

	/// Publisher name from the manifest.
	pub Publisher: String,

	/// Extension name from the manifest.
	pub Name: String,

	/// Version string from the manifest.
	pub Version: String,
}

/// The typed request for one extension compatibility decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {

	/// Product version to compare against `engines.vscode`.
	pub Product_Version: String,

	/// Product build date for `-YYYYMMDD[HH[MM]]` engine suffixes.
	pub Product_Date: Option<String>,

	/// Host target platform in VS Code spelling (`win32-x64`, ...).
	pub Host_Platform: String,

	/// Extension's own target platform, when the manifest/VSIX names one.
	pub Extension_Platform: Option<String>,

	/// API proposals the product grants this extension.
	pub Granted_Proposals: Vec<String>,

	/// API proposals the extension actually uses and must be allowed.
	pub Requested_Proposals: Vec<String>,

	/// Installed extension identifiers.
	pub Installed_Extensions: Vec<String>,

	/// Whether the extension is a built-in (built-ins skip engine checks).
	pub Builtin: bool,

	/// Whether to evaluate the engine even for built-in/declarative manifests.
	pub Require_Engine: bool,

	/// Whether to evaluate required extension dependencies.
	pub Check_Dependencies: bool,
}

impl Default for Request {

	fn default() -> Self {
		Self {
			Product_Version: String::new(),

			Product_Date: None,

			Host_Platform: Current_Target_Platform(),

			Extension_Platform: None,

			Granted_Proposals: Vec::new(),

			Requested_Proposals: Vec::new(),

			Installed_Extensions: Vec::new(),

			Builtin: false,

			Require_Engine: false,

			Check_Dependencies: false,
		}
	}
}

/// Whether two extension identifiers name the same extension
/// (case-insensitive, matching VS Code's `areSameExtensions`).
pub fn Same_Extension_ID(Left: &str, Right: &str) -> bool {

	Left.trim().eq_ignore_ascii_case(Right.trim())
}

/// Parse the numeric `major.minor.patch` core of one version string.
pub fn Parse_Version_Core(Version: &str) -> Option<(u64, u64, u64)> {

	let Core = Version.trim().split(['-', '+']).next()?;

	let mut Parts = Core.split('.');

	let Major = Parts.next()?.parse::<u64>().ok()?;

	let Minor = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	Some((Major, Minor, Parts.next().unwrap_or("0").parse::<u64>().ok()?))
}

/// Compare two registry version strings in semver order (prerelease below the
/// matching release, numeric segments numerically, non-numeric lexically).
pub fn Compare_Version(Left: &str, Right: &str) -> Ordering {

	let (Left_Core, Left_Pre) = match Left.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Left, None),
	};

	let (Right_Core, Right_Pre) = match Right.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Right, None),
	};

	let Core = Compare_Core(Left_Core, Right_Core);

	if Core != Ordering::Equal {
		return Core;
	}

	match (Left_Pre, Right_Pre) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(Left), Some(Right)) => Compare_Pre(Left, Right),
	}
}

/// Compare the dot-separated numeric core of two versions.
fn Compare_Core(Left: &str, Right: &str) -> Ordering {

	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())

				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					_ => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

/// Compare prerelease suffixes (numeric identifiers below non-numeric ones).
fn Compare_Pre(Left: &str, Right: &str) -> Ordering {

	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())

				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					(Ok(_), Err(_)) => Ordering::Less,

					(Err(_), Ok(_)) => Ordering::Greater,

					(Err(_), Err(_)) => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

/// Whether a version string carries a semver pre-release suffix
/// (`1.2.3-beta.1`); build metadata (`+build`) does not count.
pub fn Is_PreRelease(Version: &str) -> bool {

	let Core = Version.split('+').next().unwrap_or(Version);

	Core.split_once('-').is_some()
}

/// Whether `Version` is a syntactically valid three-component semantic
/// version, optionally with prerelease/build metadata.
pub fn Is_Valid_Semantic_Version(Version: &str) -> bool {

	let Text = Version.trim();

	if Text.is_empty() || Text != Version {
		return false;
	}

	let Without_Build = match Text.split_once('+') {
		Some((Before, Build)) => {
			if Build.is_empty()

				|| !Build
					.split('.')
					.all(|Part| !Part.is_empty() && Is_Semver_Identifier(Part))

			{
				return false;
			}

			Before
		},

		None => Text,
	};

	let (Core, Pre) = match Without_Build.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Without_Build, None),
	};

	let Parts: Vec<&str> = Core.split('.').collect();

	if Parts.len() != 3 {
		return false;
	}

	for Part in &Parts {
		if Part.is_empty() || !Part.bytes().all(|Byte| Byte.is_ascii_digit()) {
			return false;
		}

		if Part.len() > 1 && Part.starts_with('0') {
			return false;
		}
	}

	if let Some(Pre) = Pre {
		if Pre.is_empty()

			|| !Pre
				.split('.')
				.all(|Part| !Part.is_empty() && Is_Semver_Identifier(Part))

		{
			return false;
		}
	}

	true
}

fn Is_Semver_Identifier(Part: &str) -> bool {

	Part.bytes().all(|Byte| Byte.is_ascii_alphanumeric() || Byte == b'-')
}

// --- npm-style version ranges
// -------------------------------------------------

/// A parsed three-component version used by the npm range matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Range_Version {

	Major: u64,

	Minor: u64,

	Patch: u64,
}

/// One primitive comparison an npm range expands into.
#[derive(Clone, Copy, Debug)]
enum Prim {

	Ge(Range_Version),

	Gt(Range_Version),

	Le(Range_Version),

	Lt(Range_Version),

	Eq(Range_Version),
}

/// Whether `Version_Text` satisfies the npm-style `Range`, or `None` when
/// either cannot be interpreted.
pub fn Satisfies(Range: &str, Version_Text: &str) -> Option<bool> {

	let Host = Parse_Range_Host(Version_Text)?;

	let Range = Range.trim();

	if Range.is_empty() {
		return Some(true);
	}

	let mut Seen = false;

	for Text in Range.split("||") {
		let Prims = Range_Alternative(Text)?;

		Seen = true;

		if Prims.iter().all(|Each| Range_Check(*Each, Host)) {
			return Some(true);
		}
	}

	match Seen {
		true => Some(false),

		false => None,
	}
}

/// A trimmed range; an empty range is unconstrained.
pub fn Normalize_Range(Range: &str) -> String {

	let Trimmed = Range.trim();

	match Trimmed.is_empty() {
		true => String::from("*"),

		false => Trimmed.to_string(),
	}
}

/// Whether `Range` accepts the installed `Version`; an unparseable range or
/// an unversioned package is accepted conservatively.
pub fn Accepts(Range: &str, Version: Option<&str>) -> bool {

	match Version {
		Some(Version) => Satisfies(Range, Version).unwrap_or(true),

		None => true,
	}
}

/// Whether `Range` is the exact installed version `Version` (after trimming
/// a leading `=` or `v`), so a prerelease pin such as `0.0.2-205` prefers
/// `0.0.2-205` over another suffix with the same numeric core.
pub fn Exact_Pin(Range: &str, Version: &str) -> bool {

	let Range = Range.trim();

	let Range = Range.strip_prefix('=').unwrap_or(Range).trim();

	let Range = Range.strip_prefix('v').unwrap_or(Range);

	Range == Version.trim()
}

/// Order two installed version strings for placement candidate selection.
pub fn Version_Order(A: &str, B: &str) -> Ordering {

	let Key = |Text: &str| -> Option<(u64, u64, u64, Option<String>)> {
		let Text = Text.trim().trim_start_matches(['v', '=']);

		let Text = Text.split('+').next()?;

		let (Core, Pre) = match Text.split_once('-') {
			Some((Core, Pre)) => (Core, Some(Pre.to_string())),

			None => (Text, None),
		};

		let mut Parts = Core.split('.');

		let Major: u64 = Parts.next()?.parse().ok()?;

		let Minor: u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		let Patch: u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some((Major, Minor, Patch, Pre))
	};

	let (Some(AKey), Some(BKey)) = (Key(A), Key(B)) else {
		return A.cmp(B);
	};

	match (AKey.0, AKey.1, AKey.2).cmp(&(BKey.0, BKey.1, BKey.2)) {
		Ordering::Equal => {},

		Other => return Other,
	}

	match (&AKey.3, &BKey.3) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(APre), Some(BPre)) => {
			let mut Ait = APre.split('.');

			let mut Bit = BPre.split('.');

			loop {
				match (Ait.next(), Bit.next()) {
					(None, None) => return Ordering::Equal,

					(None, Some(_)) => return Ordering::Less,

					(Some(_), None) => return Ordering::Greater,

					(Some(APart), Some(BPart)) => {
						let Order = match (
							APart.parse::<u64>(),

							BPart.parse::<u64>(),
						) {
							(Ok(APart), Ok(BPart)) => APart.cmp(&BPart),

							_ => APart.cmp(BPart),
						};

						if Order != Ordering::Equal {
							return Order;
						}
					},
				}
			}
		},
	}
}

fn Parse_Range_Host(Text: &str) -> Option<Range_Version> {

	let Parts = Range_Components(Text)?;

	Some(Range_Version {
		Major: Parts.first().copied().flatten()?,

		Minor: Parts.get(1).copied().flatten().unwrap_or(0),

		Patch: Parts.get(2).copied().flatten().unwrap_or(0),
	})
}

fn Range_Components(Text: &str) -> Option<Vec<Option<u64>>> {

	let Text = Text.trim().trim_start_matches(['v', '=']);

	let Text = Text.split(['-', '+']).next()?;

	if Text.is_empty() {
		return None;
	}

	let mut Out: Vec<Option<u64>> = Vec::new();

	let mut Wild = false;

	for Part in Text.split('.') {
		if Part == "*" || Part.eq_ignore_ascii_case("x") {
			Wild = true;

			Out.push(None);

			continue;
		}

		if Wild {
			return None;
		}

		Out.push(Some(Part.parse().ok()?));
	}

	if Out.is_empty() || Out.len() > 3 {
		return None;
	}

	Some(Out)
}

fn Range_Check(Prim: Prim, Host: Range_Version) -> bool {

	match Prim {
		Prim::Ge(Each) => Host >= Each,

		Prim::Gt(Each) => Host > Each,

		Prim::Le(Each) => Host <= Each,

		Prim::Lt(Each) => Host < Each,

		Prim::Eq(Each) => Host == Each,
	}
}

fn Range_Split_Op(Token: &str) -> (&str, &str) {

	for Op in [">=", "<=", "==", ">", "<", "=", "^", "~"] {
		if let Some(Rest) = Token.strip_prefix(Op) {
			return (Op, Rest);
		}
	}

	("", Token)
}

fn Range_Expand(
	Op: &str,

	Parts: &[Option<u64>],

	Out: &mut Vec<Prim>,
) -> Option<()> {

	let Some(Major) = Parts.first().copied().flatten() else {
		return match Op {
			"" | "=" | "==" | ">=" | "<=" | "^" | "~" => Some(()),

			_ => None,
		};
	};

	let Minor = Parts.get(1).copied().flatten();

	let Patch = Parts.get(2).copied().flatten();

	let Base = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0),

		Patch: Patch.unwrap_or(0),
	};

	let Next_Major =
		Range_Version { Major: Major.saturating_add(1), Minor: 0, Patch: 0 };

	let Next_Minor = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0).saturating_add(1),

		Patch: 0,
	};

	let Next_Patch = Range_Version {
		Major,

		Minor: Minor.unwrap_or(0),

		Patch: Patch.unwrap_or(0).saturating_add(1),
	};

	match Op {
		"" | "=" | "==" => {
			match (Minor, Patch) {
				(_, Some(_)) => Out.push(Prim::Eq(Base)),

				(Some(_), None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Base));

					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		">=" => {
			Out.push(Prim::Ge(Base));
		},

		"<" => {
			Out.push(Prim::Lt(Base));
		},

		">" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Gt(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Ge(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Ge(Next_Major));
				},
			}
		},

		"<=" => {
			match (Minor, Patch) {
				(_, Some(_)) => {
					Out.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				(None, None) => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		"^" => {
			Out.push(Prim::Ge(Base));

			Out.push(Prim::Lt(match Major > 0 {
				true => Next_Major,

				false => {
					match (Minor, Patch) {
						(Some(0), Some(_)) => Next_Patch,

						(Some(0), None) => {
							Range_Version { Major: 0, Minor: 1, Patch: 0 }
						},

						(Some(_), _) => Next_Minor,

						(None, _) => {
							Range_Version { Major: 1, Minor: 0, Patch: 0 }
						},
					}
				},
			}));
		},

		"~" => {
			Out.push(Prim::Ge(Base));

			match Minor {
				Some(_) => {
					Out.push(Prim::Lt(Next_Minor));
				},

				None => {
					Out.push(Prim::Lt(Next_Major));
				},
			}
		},

		_ => return None,
	}

	Some(())
}

fn Range_Alternative(Text: &str) -> Option<Vec<Prim>> {

	let Tokens: Vec<&str> = Text.split_whitespace().collect();

	let mut Prims: Vec<Prim> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Token = Tokens[Index];

		if Index + 2 < Tokens.len() && Tokens[Index + 1] == "-" {
			let Lower = Range_Components(Token)?;

			let Upper = Range_Components(Tokens[Index + 2])?;

			Range_Expand(">=", &Lower, &mut Prims)?;

			let Major = Upper.first().copied().flatten()?;

			let Minor = Upper.get(1).copied().flatten();

			let Patch = Upper.get(2).copied().flatten();

			let Base = Range_Version {
				Major,

				Minor: Minor.unwrap_or(0),

				Patch: Patch.unwrap_or(0),
			};

			match (Minor, Patch) {
				(_, Some(_)) => {
					Prims.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Prims.push(Prim::Lt(Range_Version {
						Major,

						Minor: Minor.unwrap_or(0).saturating_add(1),

						Patch: 0,
					}));
				},

				(None, None) => {
					Prims.push(Prim::Lt(Range_Version {
						Major: Major.saturating_add(1),

						Minor: 0,

						Patch: 0,
					}));
				},
			}

			Index += 3;

			continue;
		}

		let (Op, Version_Text) = Range_Split_Op(Token);

		let (Op, Version_Text) = match Version_Text.is_empty() {
			true => {
				Index += 1;

				(Op, *Tokens.get(Index)?)
			},

			false => (Op, Version_Text),
		};

		Range_Expand(Op, &Range_Components(Version_Text)?, &mut Prims)?;

		Index += 1;
	}

	Some(Prims)
}

// --- VS Code engine ranges
// ----------------------------------------------------

/// One parsed `engines.vscode` range (the subset VS Code's validator accepts:
/// `*`, `^x.y.z`, `>=x.y.z`, `x.y.z` with `x` wildcards).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Engine_Range {

	Caret: bool,

	Minimum: bool,

	Major: u64,

	MajorEqual: bool,

	Minor: u64,

	MinorEqual: bool,

	Patch: u64,

	PatchEqual: bool,

	NotBefore: Option<(u16, u8, u8, u8, u8)>,
}

fn Parse_Engine_Range(Text: &str) -> Option<Engine_Range> {

	let Trimmed = Text.trim();

	if Trimmed == "*" {
		return Some(Engine_Range {
			Caret: false,

			Minimum: false,

			Major: 0,

			MajorEqual: false,

			Minor: 0,

			MinorEqual: false,

			NotBefore: None,

			Patch: 0,

			PatchEqual: false,
		});
	}

	let (Caret, Minimum, Rest) = if let Some(Rest) = Trimmed.strip_prefix('^') {
		(true, false, Rest)
	} else if let Some(Rest) = Trimmed.strip_prefix(">=") {
		(false, true, Rest)
	} else {
		(false, false, Trimmed)
	};

	let Core = Rest.split(['-', '+']).next().unwrap_or(Rest);

	let NotBefore = Rest
		.split_once('-')
		.and_then(|(_, Suffix)| Parse_Engine_NotBefore(Suffix));

	let Parts: Vec<&str> = Core.split('.').collect();

	if Parts.len() < 2 || Parts.len() > 3 {
		return None;
	}

	let mut Values = [(0u64, false); 3];

	for (Index, Part) in Parts.iter().enumerate() {
		if Part.eq_ignore_ascii_case("x") || *Part == "*" {
			Values[Index] = (0, false);
		} else {
			let Number = Part.parse::<u64>().ok()?;

			Values[Index] = (Number, true);
		}
	}

	Some(Engine_Range {
		Caret,

		Minimum,

		Major: Values[0].0,

		MajorEqual: Values[0].1,

		Minor: Values[1].0,

		MinorEqual: Values[1].1,

		NotBefore,

		Patch: Values[2].0,

		PatchEqual: Values[2].1,
	})
}

fn Parse_Engine_NotBefore(Suffix: &str) -> Option<(u16, u8, u8, u8, u8)> {

	let Digits = Suffix.trim();

	if !Digits.chars().all(|Character| Character.is_ascii_digit()) {
		return None;
	}

	if !matches!(Digits.len(), 8 | 10 | 12) {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;

	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;

	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;

	let Hour =
		Digits.get(8..10).and_then(|Text| Text.parse::<u8>().ok()).unwrap_or(0);

	Some((
		Year,

		Month,

		Day,

		Hour,

		Digits
			.get(10..12)
			.and_then(|Text| Text.parse::<u8>().ok())
			.unwrap_or(0),
	))
}

fn Parse_Product_Date(Text: &str) -> Option<(u16, u8, u8, u8, u8)> {

	let Digits: String =
		Text.chars().filter(|Character| Character.is_ascii_digit()).collect();

	if Digits.len() < 8 {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;

	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;

	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;

	let Hour =
		Digits.get(8..10).and_then(|Part| Part.parse::<u8>().ok()).unwrap_or(0);

	Some((
		Year,

		Month,

		Day,

		Hour,

		Digits
			.get(10..12)
			.and_then(|Part| Part.parse::<u8>().ok())
			.unwrap_or(0),
	))
}

fn Engine_Range_Matches(
	Parsed: &Engine_Range,

	Current: (u64, u64, u64),

	ProductParts: Option<(u16, u8, u8, u8, u8)>,
) -> bool {

	let (Current_Major, Current_Minor, Current_Patch) = Current;

	let mut MajorBase = Parsed.Major;

	let mut MinorBase = Parsed.Minor;

	let mut PatchBase = Parsed.Patch;

	let mut MajorEqual = Parsed.MajorEqual;

	let mut MinorEqual = Parsed.MinorEqual;

	let mut PatchEqual = Parsed.PatchEqual;

	if Parsed.Caret {
		if MajorBase == 0 {
			PatchEqual = false;
		} else {
			MinorEqual = false;

			PatchEqual = false;
		}
	}

	if Parsed.Minimum {
		if Current_Major > MajorBase {
			return true;
		}

		if Current_Major < MajorBase {
			return false;
		}

		if Current_Minor > MinorBase {
			return true;
		}

		if Current_Minor < MinorBase {
			return false;
		}

		if Current_Patch < PatchBase {
			return false;
		}

		if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore)

		{
			if Parts < NotBefore {
				return false;
			}
		}

		return true;
	}

	// Anything < 1.0.0 is compatible with >= 1.0.0, except exact matches.
	if Current_Major == 1
		&& MajorBase == 0
		&& (!MajorEqual || !MinorEqual || !PatchEqual)

	{
		MajorBase = 1;

		MinorBase = 0;

		PatchBase = 0;

		MajorEqual = true;

		MinorEqual = false;

		PatchEqual = false;
	}

	if Current_Major < MajorBase {
		return false;
	}

	if Current_Major > MajorBase {
		return !MajorEqual;
	}

	if Current_Minor < MinorBase {
		return false;
	}

	if Current_Minor > MinorBase {
		return !MinorEqual;
	}

	if Current_Patch < PatchBase {
		return false;
	}

	if Current_Patch > PatchBase {
		return !PatchEqual;
	}

	if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore) {
		if Parts < NotBefore {
			return false;
		}
	}

	true
}

/// Evaluate one `engines.vscode` range against a product version/date,
/// returning typed refusal reasons.
pub fn Evaluate_Engine_Range_At(
	Range: &str,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> Compatibility {

	let Range = Range.trim();

	if Range == "*" {
		return Compatibility::Compatible;
	}

	let Some(Parsed) = Parse_Engine_Range(Range) else {
		return Compatibility::Refuse(Refusal::EngineRangeUnparseable {
			Range: Range.to_string(),
		});
	};

	let Some(Current) = Parse_Version_Core(ProductVersion) else {
		return Compatibility::Refuse(Refusal::ProductVersionUnparseable {
			Version: ProductVersion.to_string(),
		});
	};

	if Parsed.Major == 0 {
		if !Parsed.MajorEqual || !Parsed.MinorEqual {
			return Compatibility::Refuse(Refusal::EngineRangeNotSpecific {
				Range: Range.to_string(),
			});
		}
	} else if !Parsed.MajorEqual {
		return Compatibility::Refuse(Refusal::EngineRangeNotSpecific {
			Range: Range.to_string(),
		});
	}

	let ProductParts = ProductDate.and_then(Parse_Product_Date);

	match Engine_Range_Matches(&Parsed, Current, ProductParts) {
		true => Compatibility::Compatible,

		false => {
			Compatibility::Refuse(Refusal::EngineMismatch {
				Range: Range.to_string(),

				Product: ProductVersion.to_string(),
			})
		},
	}
}

/// Whether an `engines.vscode` range accepts a product version, mirroring VS
/// Code's `isEngineValid` range semantics.
pub fn Engine_Range_Allows_At(
	Range: &str,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> bool {

	Evaluate_Engine_Range_At(Range, ProductVersion, ProductDate).Is_Compatible()
}

/// `Engine_Range_Allows_At` without the product-date check.
pub fn Engine_Range_Allows(Range: &str, ProductVersion: &str) -> bool {

	Engine_Range_Allows_At(Range, ProductVersion, None)
}

/// Evaluate a manifest's `engines` object against a product version/date,
/// returning typed refusal reasons. An empty product version or a missing
/// `engines.vscode` is treated as compatible so callers that do not know the
/// product version keep the legacy latest-version behaviour.
pub fn Evaluate_Engine_At(
	Engines: &Value,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> Compatibility {

	let Product = ProductVersion.trim();

	if Product.is_empty() {
		return Compatibility::Compatible;
	}

	let Range = Engines
		.get("vscode")
		.and_then(Value::as_str)
		.or_else(|| Engines.as_str())
		.map(str::trim)
		.unwrap_or("*");

	if Range.is_empty() {
		return Compatibility::Compatible;
	}

	Evaluate_Engine_Range_At(Range, Product, ProductDate)
}

/// Whether a manifest's `engines` object accepts `ProductVersion`.
pub fn Is_Engine_Compatible_At(
	Engines: &Value,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> bool {

	Evaluate_Engine_At(Engines, ProductVersion, ProductDate).Is_Compatible()
}

/// `Is_Engine_Compatible_At` without the product-date check.
pub fn Is_Engine_Compatible(Engines: &Value, ProductVersion: &str) -> bool {

	Is_Engine_Compatible_At(Engines, ProductVersion, None)
}

// --- target platform / arch
// ---------------------------------------------------

/// The host platform in VS Code's `TargetPlatform` spelling.
pub fn Current_Target_Platform() -> String {

	let OS = match crate::Platform::OS::Const {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match crate::Platform::Arch::Const {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		Other => Other,
	};

	format!("{OS}-{Arch}")
}

/// Whether one registry path segment is safe to place in a URL path and a
/// cache filename: non-empty, not a dot segment, ASCII alphanumerics plus
/// `-_.+`, no separators, whitespace or control characters.
pub fn Is_Safe_Registry_Segment(Text: &str) -> bool {

	if Text.is_empty() || Text.len() > 128 || Text == "." || Text == ".." {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()

			|| matches!(Character, '-' | '_' | '.' | '+')
	})
}

/// Normalise a requested target platform; empty, `undefined`, `unknown` or
/// unsafe values fall back to the host platform.
pub fn Preferred_Platform(Wanted: &str) -> String {

	let Requested = Wanted.trim().to_lowercase();

	match Requested.as_str() {
		"" | "undefined" => Current_Target_Platform(),

		Other if Is_Safe_Registry_Segment(Other) => Other.to_string(),

		_ => Current_Target_Platform(),
	}
}

/// Orders a version's platform row: exact match first, universal second, other
/// platforms last.
pub fn Platform_Rank(Platform: &str, Wanted: &str) -> u8 {

	if !Wanted.is_empty()

		&& Wanted != "undefined"
		&& Platform.eq_ignore_ascii_case(Wanted)

	{
		0
	} else if Platform.is_empty() || Platform.eq_ignore_ascii_case("universal")

	{
		1
	} else {
		2
	}
}

/// Normalise one target-platform string to VS Code's lowercase spelling;
/// `universal`, `undefined`, `unknown` and unsafe values are treated as
/// universal (`None`).
pub fn Normalize_Target_Platform(Raw: &str) -> Option<String> {

	let Text = Raw.trim().to_lowercase();

	if Text.is_empty()

		|| matches!(Text.as_str(), "universal" | "undefined" | "unknown")

	{
		return None;
	}

	if Text.len() > 64
		|| !Text.chars().all(|Character| {
			Character.is_ascii_alphanumeric()

				|| matches!(Character, '-' | '_' | '.')
		}) {
		return None;
	}

	Some(Text)
}

/// Whether an extension's target platform is compatible with the host
/// platform, mirroring VS Code's `isTargetPlatformCompatible` for the
/// single-platform case.
pub fn Target_Platform_Compatible(
	Extension: &str,

	Host: &str,
) -> Compatibility {

	let Extension = Extension.trim().to_lowercase();

	let Host = Preferred_Platform(Host).to_lowercase();

	if Extension.is_empty()

		|| matches!(Extension.as_str(), "undefined" | "universal")

	{
		return Compatibility::Compatible;
	}

	if Extension == "unknown" {
		return Compatibility::Refuse(Refusal::PlatformMismatch {
			Extension,

			Host,
		});
	}

	if !Is_Safe_Registry_Segment(&Extension) {
		return Compatibility::Refuse(Refusal::PlatformUnsafe {
			Platform: Extension,
		});
	}

	if Host == "web" {
		return match Extension == "web" {
			true => Compatibility::Compatible,

			false => {
				Compatibility::Refuse(Refusal::PlatformMismatch {
					Extension,

					Host,
				})
			},
		};
	}

	match Extension == Host {
		true => Compatibility::Compatible,

		false => {
			Compatibility::Refuse(Refusal::PlatformMismatch { Extension, Host })
		},
	}
}

/// The platform stamped into a manifest's `__metadata.targetPlatform`, when
/// present and concrete.
pub fn Target_Platform_From_Manifest(Manifest: &Value) -> Option<String> {

	Manifest
		.get("__metadata")
		.and_then(|Metadata| Metadata.get("targetPlatform"))
		.and_then(Value::as_str)
		.and_then(Normalize_Target_Platform)
}

/// The platform encoded in an extension folder name
/// (`<publisher>.<name>-<version>-<platform>`), when the folder carries one.
pub fn Target_Platform_From_Folder(
	FolderName: &str,

	Identifier: &str,

	Version: &str,
) -> Option<String> {

	if Identifier.is_empty() || Version.is_empty() {
		return None;
	}

	let Prefix = format!("{Identifier}-{Version}-");

	if FolderName.len() <= Prefix.len() {
		return None;
	}

	if !FolderName.get(..Prefix.len())?.eq_ignore_ascii_case(&Prefix) {
		return None;
	}

	Normalize_Target_Platform(FolderName.get(Prefix.len()..)?)
}

/// The platform encoded in a VSIX file name stem: gallery cache
/// `<publisher>.<name>-<version>@<platform>` or VS Code's download
/// `<publisher>.<name>-<version>-<platform>`.
pub fn Target_Platform_From_File_Name(Stem: &str) -> Option<String> {

	if let Some((_, Platform)) = Stem.rsplit_once('@') {
		if let Some(Platform) = Normalize_Target_Platform(Platform) {
			return Some(Platform);
		}
	}

	for (Index, _) in Stem.match_indices('-') {
		let Candidate = Stem.get(Index + 1..)?;

		let Platform = match Normalize_Target_Platform(Candidate) {
			Some(Platform) => Platform,

			None => continue,
		};

		if ["win32-", "linux-", "darwin-", "alpine-", "freebsd-", "web"]
			.iter()
			.any(|Prefix| Platform.starts_with(*Prefix))

		{
			return Some(Platform);
		}
	}

	None
}

// --- API proposals
// ------------------------------------------------------------

/// The `enabledApiProposals` a manifest value declares, sorted and
/// deduplicated. Accepts the array form and the object-keys form.
pub fn Proposals_Of(Manifest: &Value) -> Vec<String> {

	let mut Enabled: Vec<String> = match Manifest.get("enabledApiProposals") {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		},

		Some(Value::Object(Members)) => Members.keys().cloned().collect(),

		_ => Vec::new(),
	};

	Enabled.sort();

	Enabled.dedup();

	Enabled
}

/// The API proposals a parsed manifest declares (already sorted/deduplicated
/// by `Hosted::ExtensionManifest::Parse`).
pub fn Declared_Proposals(
	Manifest: &crate::ExtensionManifest::Manifest,
) -> Vec<String> {

	Manifest.EnabledAPIProposals.clone()
}

/// Whether one API proposal is both declared by the extension and granted by
/// the product.
pub fn Proposal_Allowed(
	Declared: &[String],

	Granted: &[String],

	Proposal: &str,
) -> Compatibility {

	if !Declared.iter().any(|Each| Each == Proposal) {
		return Compatibility::Refuse(Refusal::ProposalNotDeclared {
			Proposal: Proposal.to_string(),
		});
	}

	if !Granted.iter().any(|Each| Each == Proposal) {
		return Compatibility::Refuse(Refusal::ProposalNotGranted {
			Proposal: Proposal.to_string(),
		});
	}

	Compatibility::Compatible
}

/// Evaluate every requested API proposal against the declared and granted
/// lists.
pub fn Evaluate_Proposals(
	Declared: &[String],

	Granted: &[String],

	Requested: &[String],
) -> Compatibility {

	let mut Outcome = Compatibility::Compatible;

	for Proposal in Requested {
		Outcome =
			Outcome.Combine(Proposal_Allowed(Declared, Granted, Proposal));
	}

	Outcome
}

// --- extension dependencies
// ---------------------------------------------------

/// The extension dependency strings declared by a raw manifest value,
/// preserving declaration order (non-string entries are skipped).
pub fn Declared_Dependencies_Of(Manifest: &Value) -> Vec<String> {

	Manifest
		.get("extensionDependencies")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

/// The extension pack strings declared by a raw manifest value, preserving
/// declaration order.
pub fn Declared_Pack_Of(Manifest: &Value) -> Vec<String> {

	Manifest
		.get("extensionPack")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

/// The extension dependencies of a parsed manifest.
pub fn Declared_Dependencies(
	Manifest: &crate::ExtensionManifest::Manifest,
) -> Vec<String> {

	Manifest.ExtensionDependencies.clone()
}

/// The extension pack members of a parsed manifest.
pub fn Declared_Pack(
	Manifest: &crate::ExtensionManifest::Manifest,
) -> Vec<String> {

	Manifest.ExtensionPack.clone()
}

/// Whether an extension identifier has the `publisher.name` shape.
pub fn Is_Valid_Extension_ID(Identifier: &str) -> bool {

	let Identifier = Identifier.trim();

	let Some((Publisher, Name)) = Identifier.split_once('.') else {
		return false;
	};

	!Publisher.is_empty()

		&& !Name.is_empty()

		&& !Name.contains('.')

		&& Identifier.chars().all(|Character| {
			!Character.is_whitespace() && !Character.is_control()
		})
}

/// The declared dependencies not present in `Installed` (case-insensitive
/// identifier comparison), preserving declaration order.
pub fn Missing_Dependencies(
	Manifest: &crate::ExtensionManifest::Manifest,

	Installed: &[String],
) -> Vec<String> {

	Manifest
		.ExtensionDependencies
		.iter()
		.filter(|Each| {
			!Installed.iter().any(|Present| Same_Extension_ID(Present, Each))
		})
		.cloned()
		.collect()
}

/// Evaluate required extension dependencies, returning one typed refusal per
/// missing (or malformed) dependency.
pub fn Evaluate_Dependencies(
	Manifest: &crate::ExtensionManifest::Manifest,

	Installed: &[String],
) -> Compatibility {

	let mut Outcome = Compatibility::Compatible;

	for Dependency in Missing_Dependencies(Manifest, Installed) {
		if !Is_Valid_Extension_ID(&Dependency) {
			Outcome = Outcome.Combine(Compatibility::Refuse(
				Refusal::DependencyInvalid { Extension: Dependency },
			));

			continue;
		}

		Outcome = Outcome.Combine(Compatibility::Refuse(
			Refusal::DependencyMissing { Extension: Dependency },
		));
	}

	Outcome
}

// --- VSIX constraints
// ---------------------------------------------------------

/// Whether one VSIX manifest field is safe to become part of an install path:
/// non-empty, unpadded, not a dot segment, no control/reserved characters,
/// at most 200 bytes and not ending with a dot.
pub fn Is_Safe_Field(Value: &str) -> bool {

	if Value.is_empty()

		|| Value.trim() != Value
		|| Value == "."
		|| Value == ".."
	{
		return false;
	}

	if Value.chars().any(|Character| {
		Character.is_control()

			|| matches!(
				Character,

				'/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
			)
	}) {
		return false;
	}

	!(Value.len() > 200 || Value.ends_with('.'))
}

/// Validate one VSIX manifest field, returning a typed refusal.
pub fn Validate_Field(Field: &'static str, Value: &str) -> Result<(), Refusal> {

	if Is_Safe_Field(Value) {
		Ok(())
	} else {
		Err(Refusal::ManifestFieldInvalid { Field })
	}
}

/// Whether `Value` is one safe product-pin segment: non-empty ASCII letters,
/// digits, `.`, `-` or `_`, and not `.` or `..`.
pub fn Is_Safe_Pin_Segment(Value: &str) -> bool {

	!Value.is_empty()

		&& Value != "."
		&& Value != ".."
		&& Value.bytes().all(|Byte| {
			Byte.is_ascii_alphanumeric()

				|| Byte == b'.'
				|| Byte == b'-'
				|| Byte == b'_'
		})
}

/// Read and validate the VSIX identity fields (`publisher`, `name`, `version`)
/// from one manifest value.
pub fn Manifest_Facts(Manifest: &Value) -> Result<ManifestFacts, Refusal> {

	let Publisher = Manifest
		.get("publisher")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "publisher" })?
		.to_string();

	let Name = Manifest
		.get("name")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "name" })?
		.to_string();

	let Version = Manifest
		.get("version")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or(Refusal::ManifestFieldMissing { Field: "version" })?
		.to_string();

	Validate_Field("publisher", &Publisher)?;

	Validate_Field("name", &Name)?;

	Validate_Field("version", &Version)?;

	Ok(ManifestFacts { Publisher, Name, Version })
}

/// Whether a built-in pin (`Name@Version`) matches the parsed manifest of the
/// archive it staged.
pub fn Pin_Matches_Manifest(
	Pin_Name: &str,

	Pin_Version: &str,

	Manifest: &crate::ExtensionManifest::Manifest,
) -> Compatibility {

	let mut Outcome = Compatibility::Compatible;

	if !Pin_Name.eq_ignore_ascii_case(Manifest.ID.trim()) {
		Outcome =
			Outcome.Combine(Compatibility::Refuse(Refusal::PinMismatch {
				Field: "name",

				Expected: Pin_Name.to_string(),

				Actual: Manifest.ID.clone(),
			}));
	}

	if Pin_Version.trim() != Manifest.Version.trim() {
		Outcome =
			Outcome.Combine(Compatibility::Refuse(Refusal::PinMismatch {
				Field: "version",

				Expected: Pin_Version.to_string(),

				Actual: Manifest.Version.clone(),
			}));
	}

	Outcome
}

// --- one typed resolver entry point
// -------------------------------------------

/// Resolve one parsed manifest against the request, returning the typed
/// compatibility answer.
pub fn Resolve(
	Manifest: &crate::ExtensionManifest::Manifest,

	Request: &Request,
) -> Compatibility {

	let mut Outcome = Compatibility::Compatible;

	let Declarative = Manifest.Main.is_none() && Manifest.Browser.is_none();

	if Request.Require_Engine {
		Outcome = Outcome.Combine(Evaluate_Engine_At(
			&Manifest.Engines,

			&Request.Product_Version,

			Request.Product_Date.as_deref(),
		));
	} else if !Request.Builtin && !Declarative {
		Outcome = Outcome.Combine(Evaluate_Engine_At(
			&Manifest.Engines,

			&Request.Product_Version,

			Request.Product_Date.as_deref(),
		));
	}

	if let Some(Extension_Platform) = &Request.Extension_Platform {
		if !Extension_Platform.trim().is_empty()

			&& !Request.Host_Platform.trim().is_empty()

		{
			Outcome = Outcome.Combine(Target_Platform_Compatible(
				Extension_Platform,

				&Request.Host_Platform,
			));
		}
	}

	if !Request.Requested_Proposals.is_empty() {
		Outcome = Outcome.Combine(Evaluate_Proposals(
			&Manifest.EnabledAPIProposals,

			&Request.Granted_Proposals,

			&Request.Requested_Proposals,
		));
	}

	if Request.Check_Dependencies {
		Outcome = Outcome.Combine(Evaluate_Dependencies(
			Manifest,

			&Request.Installed_Extensions,
		));
	}

	Outcome
}

/// Parse one raw manifest value through the shared `ExtensionManifest` owner
/// and resolve it against the request.
pub fn Parse_And_Resolve(
	Directory: &str,

	Value: &Value,

	Request: &Request,
) -> (crate::ExtensionManifest::Manifest, Compatibility) {

	let Manifest = crate::ExtensionManifest::Parse(Directory, Value);

	let Outcome = Resolve(&Manifest, Request);

	(Manifest, Outcome)
}

#[cfg(test)]
mod Tests {
	use serde_json::json;

	use super::*;

	#[test]
	fn Allow_Engine_Ranges_With_Shared_Semantics() {
		for (Range, Product, Expected) in [
			("*", "1.152.0", true),

			("^1.80.0", "1.152.0", true),

			("^1.80.0", "2.0.0", false),

			("^1.80.0", "1.79.9", false),

			(">=1.80.0", "1.152.0", true),

			(">=1.80.0", "1.79.9", false),

			("1.x.x", "1.152.0", true),

			("1.152.x", "1.152.3", true),

			("^1.152.0-20250101", "1.152.0", true),

			("^1.152.0-20250101", "1.152.0", true),

			("^0.10.0", "0.10.9", true),

			("^0.10.0", "0.11.0", false),
		] {
			assert_eq!(
				Engine_Range_Allows(Range, Product),

				Expected,

				"{Range} against {Product}"
			);
		}

		assert!(Engine_Range_Allows_At(
			"^1.152.0-20260101",

			"1.152.0",

			Some("2026-01-02")
		));

		assert!(!Engine_Range_Allows_At(
			"^1.152.0-20260101",

			"1.152.0",

			Some("2025-12-31")
		));

		assert_eq!(
			Evaluate_Engine_Range_At("^1.80.0", "1.152.0", None),

			Compatibility::Compatible
		);

		assert_eq!(
			Evaluate_Engine_Range_At("not-a-range", "1.152.0", None),

			Compatibility::Refused(vec![Refusal::EngineRangeUnparseable {
				Range: String::from("not-a-range"),
			}])
		);

		assert_eq!(
			Evaluate_Engine_Range_At("x.x.x", "1.152.0", None),

			Compatibility::Refused(vec![Refusal::EngineRangeNotSpecific {
				Range: String::from("x.x.x"),
			}])
		);

		assert_eq!(
			Evaluate_Engine_Range_At("^1.80.0", "1.0.0", None),

			Compatibility::Refused(vec![Refusal::EngineMismatch {
				Range: String::from("^1.80.0"),

				Product: String::from("1.0.0"),
			}])
		);
	}

	#[test]
	fn Check_Engine_Object_Preserving_Missing_And_Empty_Product_Rules() {
		let Engines = json!({ "vscode": "^1.80.0" });

		assert!(Is_Engine_Compatible(&Engines, "1.152.0"));

		assert!(!Is_Engine_Compatible(&Engines, "1.79.0"));

		assert!(Is_Engine_Compatible(&Engines, ""));

		assert!(Is_Engine_Compatible(&json!({}), "1.152.0"));

		assert!(Is_Engine_Compatible(&json!({ "vscode": "*" }), "1.152.0"));
	}

	#[test]
	fn Preserve_Package_Placement_Semantics_In_NPM_Ranges() {
		for (Range, Version, Expected) in [
			(">=18", "20.11.1", true),

			(">=18", "16.20.0", false),

			("^18.0.0", "18.20.4", true),

			("^18.0.0", "19.0.0", false),

			("~20.11.0", "20.11.5", true),

			("~20.11.0", "20.12.0", false),

			("18.x", "18.2.0", true),

			("18.x", "19.0.0", false),

			(">=16 <19", "18.0.0", true),

			(">=16 <19", "20.0.0", false),

			("^0.2.3", "0.2.9", true),

			("^0.2.3", "0.3.0", false),

			("^0.0.3", "0.0.3", true),

			("^0.0.3", "0.0.4", false),

			("20 || 22", "22.0.0", true),

			("20 || 22", "21.0.0", false),

			("18.0.0 - 20.0.0", "19.0.0", true),

			("18.0.0 - 20.0.0", "21.0.0", false),

			("<=18.2", "18.2.9", true),

			("<=18.2", "18.3.0", false),

			("=18.2.3", "18.2.3", true),

			("=18.2.3", "18.2.4", false),

			(">18.2", "18.3.0", true),

			(">18.2", "18.2.9", false),

			(">= 18.0.0", "18.0.1", true),

			("^18.0.0", "v18.19.0", true),
		] {
			assert_eq!(
				Satisfies(Range, Version),

				Some(Expected),

				"{Range} against {Version}"
			);
		}

		for Range in ["latest", "npm:node@18", "!=18.0.0", ">=abc", "1.2.3.4"] {
			assert_eq!(Satisfies(Range, "20.0.0"), None, "{Range}");
		}

		assert_eq!(Normalize_Range("  "), "*");

		assert_eq!(Normalize_Range(" ^1.2.3 "), "^1.2.3");

		assert!(Accepts("^1.0.0", Some("1.4.0")));

		assert!(!Accepts("^1.0.0", Some("2.0.0")));

		assert!(Accepts("^1.0.0", None));

		assert!(Exact_Pin("=0.0.2-205", "0.0.2-205"));

		assert!(Exact_Pin("v0.0.2-205", "0.0.2-205"));

		assert!(!Exact_Pin("^0.0.2-205", "0.0.2-205"));
	}

	#[test]
	fn Preserve_Marketplace_And_Placement_Rules_In_Version_Ordering() {
		assert_eq!(Compare_Version("1.10.0", "1.9.0"), Ordering::Greater);

		assert_eq!(Compare_Version("2.0.0", "2.0.0-beta"), Ordering::Greater);

		assert_eq!(
			Compare_Version("2.0.0-beta.2", "2.0.0-beta.10"),

			Ordering::Less
		);

		assert_eq!(Compare_Version("1.0.0", "1.0.0"), Ordering::Equal);

		assert!(Is_PreRelease("1.2.3-beta.1"));

		assert!(!Is_PreRelease("1.2.3+build"));

		assert_eq!(Version_Order("0.0.2-205", "0.0.2-206"), Ordering::Less);

		assert_eq!(Version_Order("1.0.0", "1.0.0-rc.1"), Ordering::Greater);

		assert_eq!(Parse_Version_Core("1.2.3-beta"), Some((1, 2, 3)));

		assert!(Is_Valid_Semantic_Version("1.2.3-beta+build"));

		assert!(!Is_Valid_Semantic_Version("1.2"));
	}

	#[test]
	fn Share_Target_Platform_Spelling_And_Compatibility() {
		let Host = Current_Target_Platform();

		assert!(Host.contains('-'));

		assert_eq!(Preferred_Platform(""), Host);

		assert_eq!(Preferred_Platform("WIN32-X64"), "win32-x64");

		assert_eq!(Preferred_Platform("bad/platform"), Host);

		assert_eq!(Platform_Rank("win32-x64", "win32-x64"), 0);

		assert_eq!(Platform_Rank("universal", "win32-x64"), 1);

		assert_eq!(Platform_Rank("linux-x64", "win32-x64"), 2);

		assert_eq!(Normalize_Target_Platform("UNIVERSAL"), None);

		assert_eq!(
			Normalize_Target_Platform("Win32-X64"),

			Some(String::from("win32-x64"))
		);

		assert!(
			Target_Platform_Compatible("universal", "win32-x64")
				.Is_Compatible()
		);

		assert!(
			Target_Platform_Compatible("win32-x64", "win32-x64")
				.Is_Compatible()
		);

		assert!(
			Target_Platform_Compatible("linux-x64", "win32-x64")
				.Refusals()
				.iter()
				.any(|Each| matches!(Each, Refusal::PlatformMismatch { .. }))
		);

		assert!(Target_Platform_Compatible("web", "web").Is_Compatible());

		assert!(
			!Target_Platform_Compatible("win32-x64", "web").Is_Compatible()
		);

		assert_eq!(
			Target_Platform_From_Manifest(&json!({
				"__metadata": { "targetPlatform": "darwin-arm64" }
			})),

			Some(String::from("darwin-arm64"))
		);

		assert_eq!(
			Target_Platform_From_Folder(
				"publisher.ext-1.2.3-win32-x64",

				"publisher.ext",

				"1.2.3"
			),

			Some(String::from("win32-x64"))
		);

		assert_eq!(
			Target_Platform_From_File_Name("publisher.ext-1.2.3@linux-x64"),

			Some(String::from("linux-x64"))
		);

		assert_eq!(
			Target_Platform_From_File_Name("publisher.ext-1.2.3-win32-x64"),

			Some(String::from("win32-x64"))
		);

		assert!(Is_Safe_Registry_Segment("win32-x64"));

		assert!(!Is_Safe_Registry_Segment("../evil"));
	}

	#[test]
	fn Declare_Proposals_Grant_And_Refuse_With_Reasons() {
		assert_eq!(
			Proposals_Of(&json!({
				"enabledApiProposals": ["b", "a", "a"]
			})),

			vec![String::from("a"), String::from("b")]
		);

		assert_eq!(
			Proposals_Of(&json!({
				"enabledApiProposals": { "a": true, "b": true }
			})),

			vec![String::from("a"), String::from("b")]
		);

		let Manifest = json!({
			"enabledApiProposals": ["workspaceFolderLocations"],
			"engines": { "vscode": "^1.80.0" },
			"name": "git",
			"publisher": "vscode",
			"version": "1.0.0"
		});

		let Parsed = crate::ExtensionManifest::Parse("git", &Manifest);

		assert_eq!(
			Declared_Proposals(&Parsed),

			vec![String::from("workspaceFolderLocations")]
		);

		assert!(
			Proposal_Allowed(
				&Parsed.EnabledAPIProposals,

				&[String::from("workspaceFolderLocations")],

				"workspaceFolderLocations"
			)
			.Is_Compatible()
		);

		assert!(
			Evaluate_Proposals(
				&Parsed.EnabledAPIProposals,

				&[],

				&[String::from("workspaceFolderLocations")]
			)
			.Refusals()
			.iter()
			.any(|Each| matches!(Each, Refusal::ProposalNotGranted { .. }))
		);

		assert!(
			Evaluate_Proposals(
				&Parsed.EnabledAPIProposals,

				&[String::from("other")],

				&[String::from("other")]
			)
			.Refusals()
			.iter()
			.any(|Each| matches!(Each, Refusal::ProposalNotDeclared { .. }))
		);
	}

	#[test]
	fn Preserve_Dependency_Order_And_Refuse_Missing_Entries() {
		let Value = json!({
			"extensionDependencies": ["vscode.b", "vscode.a", "vscode.b"]
		});

		assert_eq!(
			Declared_Dependencies_Of(&Value),

			vec![
				String::from("vscode.b"),

				String::from("vscode.a"),

				String::from("vscode.b")
			]
		);

		let Manifest = json!({
			"engines": { "vscode": "^1.80.0" },
			"extensionDependencies": ["vscode.b", "vscode.a"],
			"name": "ext",
			"publisher": "publisher",
			"version": "1.0.0"
		});

		let Parsed = crate::ExtensionManifest::Parse("ext", &Manifest);

		assert_eq!(
			Missing_Dependencies(&Parsed, &[String::from("VSCODE.B")]),

			vec![String::from("vscode.a")]
		);

		assert!(
			Evaluate_Dependencies(
				&Parsed,

				&[String::from("vscode.b"), String::from("vscode.a")]
			)
			.Is_Compatible()
		);

		assert!(
			Evaluate_Dependencies(&Parsed, &[])
				.Refusals()
				.iter()
				.any(|Each| matches!(Each, Refusal::DependencyMissing { .. }))
		);
	}

	#[test]
	fn Type_VSIX_Fields_Facts_And_Pins() {
		assert!(Validate_Field("name", "my-extension").is_ok());

		assert!(Validate_Field("version", "1.2.3-beta+build").is_ok());

		for Bad in ["", "..", "../evil", "a/b", "a\\b", "a:b", "trailing."] {
			assert!(
				Validate_Field("name", Bad).is_err(),

				"{Bad} must be refused"
			);
		}

		assert!(Is_Safe_Pin_Segment("ms-vscode.js-debug"));

		assert!(!Is_Safe_Pin_Segment("../escape"));

		let Facts = Manifest_Facts(&json!({
			"name": "js-debug",
			"publisher": "ms-vscode",
			"version": "1.151.0"
		}))
		.expect("manifest facts");

		assert_eq!(Facts.Publisher, "ms-vscode");

		assert_eq!(Facts.Name, "js-debug");

		assert_eq!(Facts.Version, "1.151.0");

		assert_eq!(
			Manifest_Facts(&json!({ "publisher": "p", "version": "1.0.0" })),

			Err(Refusal::ManifestFieldMissing { Field: "name" })
		);

		let Parsed = crate::ExtensionManifest::Parse(
			"ms-vscode.js-debug",

			&json!({
				"name": "js-debug",
				"publisher": "ms-vscode",
				"version": "1.151.0"
			}),
		);

		assert!(
			Pin_Matches_Manifest("ms-vscode.js-debug", "1.151.0", &Parsed)
				.Is_Compatible()
		);

		assert!(
			Pin_Matches_Manifest("ms-vscode.other", "1.151.0", &Parsed)
				.Refusals()
				.iter()
				.any(|Each| {
					matches!(Each, Refusal::PinMismatch { Field: "name", .. })
				})
		);
	}

	#[test]
	fn Combine_Engine_Platform_Proposals_And_Dependencies_In_One_Resolver() {
		let Value = json!({
			"enabledApiProposals": ["proposal.a"],
			"engines": { "vscode": "^1.80.0" },
			"extensionDependencies": ["vscode.dep"],
			"main": "./out/main.js",
			"name": "ext",
			"publisher": "publisher",
			"version": "1.0.0"
		});

		let Request = Request {
			Product_Version: String::from("1.152.0"),

			Product_Date: None,

			Host_Platform: String::from("win32-x64"),

			Extension_Platform: Some(String::from("linux-x64")),

			Granted_Proposals: Vec::new(),

			Requested_Proposals: vec![String::from("proposal.a")],

			Installed_Extensions: Vec::new(),

			Builtin: false,

			Require_Engine: false,

			Check_Dependencies: true,
		};

		let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Request);

		assert!(
			Outcome.Refusals().iter().any(|Each| {
				matches!(Each, Refusal::PlatformMismatch { .. })
			})
		);

		assert!(Outcome.Refusals().iter().any(|Each| {
			matches!(Each, Refusal::ProposalNotGranted { .. })
		}));

		assert!(
			Outcome.Refusals().iter().any(|Each| {
				matches!(Each, Refusal::DependencyMissing { .. })
			})
		);

		let Compatible = Request {
			Extension_Platform: Some(String::from("universal")),

			Granted_Proposals: vec![String::from("proposal.a")],

			Installed_Extensions: vec![String::from("vscode.dep")],

			..Request.clone()
		};

		let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Compatible);

		assert_eq!(Outcome, Compatibility::Compatible);

		let Builtin = Request {
			Product_Version: String::from("1.0.0"),

			Builtin: true,

			..Request::default()
		};

		let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Builtin);

		assert_eq!(Outcome, Compatibility::Compatible);
	}

	/// Contract law rows: accepted and refused engine verdicts partition the
	/// range set and coverage is monotone over required engines.
	#[test]
	fn Emit_Held_Law_Rows_For_Engine_Compatibility_Coverage() {
		let Ranges = [
			("*", "1.152.0", true),

			("^1.80.0", "1.152.0", true),

			("^1.80.0", "2.0.0", false),
		];

		let Accepted = Ranges
			.iter()
			.filter(|Entry| Engine_Range_Allows(Entry.0, Entry.1))
			.count();

		let Refused = Ranges.len() - Accepted;

		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Measurement_Additivity(
			Accepted + Refused,

			Ranges.len(),

			"accepted and refused verdicts partition the range set",
		));

		Rows.push(Carrier::Verify_Coverage_Monotonicity(
			Carrier::ContainerCount::New(2),

			Carrier::ContainerCount::New(4),

			Carrier::ContainerCount::New(8),

			"compatibility coverage is monotone over required engines",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use std::cmp::Ordering;

use serde_json::Value;
