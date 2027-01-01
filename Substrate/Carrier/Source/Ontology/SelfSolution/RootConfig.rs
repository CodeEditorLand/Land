//! # Carrier::Ontology::SelfSolution::RootConfig: canonical root config and tooling Container rows
//!
//! ## Contract
//!
//! - RootConfig is the canonical Carrier::Container<RootConfigKind> row for one
//!   root config or tooling concept: Body carries Path, Kind (closed
//!   RootConfigCategory), Concept, Owner and Status; NoticeID is
//!   `RootConfig:<Path>`; Origin Generator is
//!   `Carrier::Ontology::SelfSolution::RootConfig`.
//! - Canonical_Rows is the ONE declaration of the root config/tooling inventory
//!   (.config/land, .env.Land* layers, .vscode, Require, TelemetryStack
//!   container definitions, Script/Test harness, root tooling configs and
//!   .github workflows); Requirements and Projections derive Scope:Land
//!   RequiredContainer rows and idempotent Projection rows from those same rows
//!   (no parallel inventory); external upstream patches are explicit Deferred
//!   residual gap Placeholders (Gaps).
//! - VerifyFixedPoint covers these rows through the canonical scope and
//!   register projection digest equation; coverage is complete and no required
//!   row is Missing, Stub or FallbackOnly.
//!
//! ## Limits
//!
//! - In-memory typed rows only; file reads and generation stay with Maintain.

// Closed category vocabulary of root config and tooling rows.
crate::Define_Closed_Module!(
	RootConfigCategory,
	Configuration,
	Environment,
	Require,
	Container,
	Script,
	Tooling,
	Workflow
);

/// Typed body of one root config/tooling Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The config/tooling category.
	pub Kind: RootConfigCategory::Enum,

	/// Repository-relative path (or directory) of the config/tooling concept.
	pub Path: String,

	/// Human-readable concept label.
	pub Concept: String,

	/// Owning plane or Element label.
	pub Owner: String,

	/// Implementation state used by the exactness scope.
	pub Status: crate::NoticeStatus::Enum,
}

/// Validates one root config/tooling row body.
pub fn Validate_RootConfig(Body: &Body) -> Result<(), String> {
	if Body.Path.trim().is_empty()
		|| Body.Concept.trim().is_empty()
		|| Body.Owner.trim().is_empty()
	{
		return Err(String::from(
			"root-config: path, concept and owner must be stated",
		));
	}

	Ok(())
}

// Canonical root config/tooling Container kind.
crate::Define_Container_Kind!(
	RootConfigKind,
	"RootConfig",
	Body,
	Validate_RootConfig
);

/// Canonical root config/tooling Container row alias.
pub type Struct = crate::Container<RootConfigKind>;

/// Canonical root config/tooling rows, one per config concept.
pub fn Canonical_Rows() -> Vec<Struct> {
	let Row = |Kind: &str, Path: &str, Concept: &str, Owner: &str| -> Struct {
		let Category =
			RootConfigCategory::From_Str(Kind).expect("root-config category");

		let mut Out = RootConfigKind::Row_Of(
			format!("RootConfig:{Path}"),
			Body {
				Kind: Category,
				Path: Path.to_string(),
				Concept: Concept.to_string(),
				Owner: Owner.to_string(),
				Status: crate::NoticeStatus::Enum::Implemented,
			},
		);

		Out.Origin = crate::OriginFields {
			Generator: String::from(
				"Carrier::Ontology::SelfSolution::RootConfig",
			),
			..Default::default()
		};

		Out
	};

	vec![
		Row(
			"Configuration",
			".config/land/profiles.toml",
			"Profile matrix source",
			"Maintain",
		),
		Row(
			"Configuration",
			".vscode/land-config.json",
			"Land VSCode configuration",
			"Maintain",
		),
		Row(
			"Configuration",
			".vscode/settings.json",
			"VSCode workspace settings",
			"Maintain",
		),
		Row(
			"Environment",
			".env.Land",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Bundled",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Bundled.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Diagnostics",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Diagnostics.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Extensions",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Extensions.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Full",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Node",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Node.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.NodeFirst",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Bundled",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Bundled.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Diagnostics",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Diagnostics.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Extensions",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Extensions.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Node",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Node.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Shim",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Shim.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Telemetry",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Production.Telemetry.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Reactor",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.RustOnly",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Shim",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Shim.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Telemetry",
			"Environment layer definition",
			"Compositional",
		),
		Row(
			"Environment",
			".env.Land.Telemetry.Sample",
			"Environment sample template",
			"Compositional",
		),
		Row(
			"Require",
			"Require/Binaries.json",
			"Required binaries manifest",
			"Maintain",
		),
		Row(
			"Require",
			"Require/Packages.json",
			"Required packages manifest",
			"Maintain",
		),
		Row(
			"Require",
			"Require/README.md",
			"Require manifest documentation",
			"Maintain",
		),
		Row(
			"Container",
			"TelemetryStack/ConsoleViewer",
			"ConsoleViewer container source tree",
			"TelemetryStack",
		),
		Row(
			"Container",
			"TelemetryStack/Compose.yaml",
			"TelemetryStack compose definition",
			"TelemetryStack",
		),
		Row(
			"Container",
			"TelemetryStack/Console.yaml",
			"Telemetry console service definition",
			"TelemetryStack",
		),
		Row(
			"Container",
			"TelemetryStack/ConsoleCollector.yaml",
			"Telemetry collector service definition",
			"TelemetryStack",
		),
		Row(
			"Container",
			"TelemetryStack/ConsoleViewer.Dockerfile",
			"ConsoleViewer container image recipe",
			"TelemetryStack",
		),
		Row(
			"Container",
			"TelemetryStack/ConsoleViewer.Dockerfile.dockerignore",
			"ConsoleViewer image ignore list",
			"TelemetryStack",
		),
		Row("Script", "Script/Test", "Test harness root manifest", "Script"),
		Row(
			"Script",
			"Script/Test/run.mjs",
			"Test harness runner entry",
			"Script",
		),
		Row(
			"Script",
			"Script/Test/lib/manifest.mjs",
			"Test harness manifest reader",
			"Script",
		),
		Row(
			"Script",
			"Script/Test/README.md",
			"Test harness documentation",
			"Script",
		),
		Row(
			"Tooling",
			"tsconfig.json",
			"tsconfig.json root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"jsconfig.json",
			"jsconfig.json root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"prettier.config.js",
			"prettier.config.js root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"pyproject.toml",
			"pyproject.toml root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"requirements.txt",
			"requirements.txt root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"rustfmt.toml",
			"rustfmt.toml root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			"rust-toolchain.toml",
			"rust-toolchain.toml root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".stylua.toml",
			".stylua.toml root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".lychee.toml",
			".lychee.toml root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".lycheeignore",
			".lycheeignore root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".prettierignore",
			".prettierignore root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".gitignore",
			".gitignore root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".gitattributes",
			".gitattributes root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".npmignore",
			".npmignore root tooling configuration",
			"Root",
		),
		Row("Tooling", ".npmrc", ".npmrc root tooling configuration", "Root"),
		Row("Tooling", ".nvmrc", ".nvmrc root tooling configuration", "Root"),
		Row(
			"Tooling",
			".editorconfig",
			".editorconfig root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".clang-format",
			".clang-format root tooling configuration",
			"Root",
		),
		Row(
			"Tooling",
			".csharpierrc",
			".csharpierrc root tooling configuration",
			"Root",
		),
		Row(
			"Workflow",
			".github/workflows/Auto.yml",
			"Repository automation workflow",
			"GitHub",
		),
		Row(
			"Workflow",
			".github/workflows/Dependabot.yml",
			"Dependency update workflow",
			"GitHub",
		),
		Row(
			"Workflow",
			".github/workflows/GitHub.yml",
			"GitHub integration workflow",
			"GitHub",
		),
		Row(
			"Workflow",
			"Element/.github/FUNDING.yml",
			"Element funding metadata",
			"GitHub",
		),
		Row(
			"Workflow",
			"Element/.github/Update.md",
			"Element update documentation",
			"GitHub",
		),
		Row(
			"Workflow",
			"Element/.github/workflows/Auto.yml",
			"Element automation workflow",
			"GitHub",
		),
	]
}

/// Required Scope:Land Container rows for every canonical root config/tooling
/// row.
pub fn Requirements() -> Vec<super::Scope::RequiredContainer::Struct> {
	let mut Out: Vec<super::Scope::RequiredContainer::Struct> = Vec::new();

	for Row in Canonical_Rows() {
		Out.push(super::Scope::RequiredContainer::Struct::New(
			&Row.NoticeID,
			&Row.Body.Concept,
			Row.Body.Kind.As_Str(),
			&Row.Body.Owner,
			super::RealizationRow::RealizationPlane::Enum::LandRust.As_Str(),
			Row.Body.Status,
			true,
		));
	}

	Out
}

/// Idempotent Projection rows over the canonical root config/tooling rows.
pub fn Projections() -> Vec<crate::Projection> {
	let Generator = "Carrier::Ontology::SelfSolution::RootConfig";

	let Realization = "Realization:LandRust";

	let mut Out: Vec<crate::Projection> = Vec::new();

	for Row in Canonical_Rows() {
		let Kind = crate::ProjectionKind::Enum::Catalog;

		let Digest = super::Projection::Digest_Of_Projection(
			Kind,
			"SystemDescriptor:Land",
			&Row.Body.Path,
			Generator,
			Realization,
		);

		Out.push(super::Projection::New_Projection(
			Kind,
			"SystemDescriptor:Land",
			&Row.Body.Path,
			Generator,
			Realization,
			&Digest,
		));
	}

	Out
}

/// Explicit residual gap Placeholders for root concepts that stay external
/// references.
pub fn Gaps() -> Vec<crate::Placeholder> {
	vec![crate::Placeholder::From_Body(
		String::from("Placeholder:RootConfig:Patch:External"),
		crate::PlaceholderFields::Struct {
			Slot: String::from("RootConfig"),
			Expected: String::from("patches/astro@7.5.3.patch"),
			ExpectedContainer: String::from("Scope:Land"),
			State: crate::PlaceholderState::Enum::Deferred,
			Required: false,
			Provenance: String::from("external upstream patch; reference only"),
			..Default::default()
		},
	)]
}

use crate::ContainerRow;
