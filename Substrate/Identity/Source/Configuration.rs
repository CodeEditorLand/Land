//! # Identity::Configuration: the parameters a compilation actually used
//!
//! ## Contract
//!
//! - `IdentityConfigurationRow`: one compilation's parameters - target, host,
//!   profile, optimisation, debug, panic strategy, target features, rustflags,
//!   compiler identity and the unresolved inputs.
//! - `MUST` carry the inputs the capture could not observe in `Unresolved`
//!   rather than omit them (mechanism: field `Unresolved:Vec<String>`).
//! - Refuses a guessed parameter, a wall clock and a local path (mechanism:
//!   `Read::Fn` returns `Result` refusals; the type has no time or path field).
//!
//! ## Limits
//!
//! - Does not capture `linker`, `lto`, `codegen-units`, the native toolchain or
//!   generated sources; it names them in `Unresolved` until a later capture
//!   observes them.
//! - Does not read or digest itself; `Read` and `Digest` own those.
//!
//! Because: two builds of one revision and one lockfile can still differ in
//! target, optimisation or panic strategy, so those parameters belong in the
//! identity.
//!
//! Schema index: this file holds `Configuration::IdentityConfigurationRow` and
//! declares its children.

pub mod Digest;

pub mod ImplCanonicalValue;

pub mod ImplSealed;

pub mod Read;

/// One compilation's parameters, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IdentityConfigurationRow {
	/// The target triple the build was made for.
	pub Target: String,

	/// The triple the compiler itself runs on.
	pub Host: String,

	/// The Cargo profile name.
	pub Profile: String,

	/// The optimisation level Cargo resolved.
	pub OptLevel: String,

	/// The debug information setting Cargo resolved.
	pub Debug: String,

	/// The panic strategy the target resolved.
	pub Panic: String,

	/// The enabled target features, sorted.
	pub Features: Vec<String>,

	/// The encoded rustflags that reached the compiler, or the empty string.
	pub Rustflags: String,

	/// The compiler's release and commit, as `rustc -vV` reports them.
	pub Rustc: String,

	/// The inputs this capture could not observe, named rather than omitted.
	pub Unresolved: Vec<String>,
}

// Carrier subject Kind for one compilation configuration row.
Carrier::Define_Container_Kind!(
	ConfigurationKind,
	"IdentityConfiguration",
	IdentityConfigurationRow
);

/// Canonical Container row carrying one compilation configuration row as its
/// Body.
pub type ConfigurationContainer = Carrier::Container<ConfigurationKind>;

/// Canonical Item-role alias for one compilation configuration row Container
/// row.
pub type ConfigurationNotice = Carrier::Notice<ConfigurationKind>;

impl IdentityConfigurationRow {
	/// Wraps one compilation configuration row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ConfigurationContainer {
		ConfigurationContainer::From_Body(NoticeID.into(), self.clone())
	}
}
