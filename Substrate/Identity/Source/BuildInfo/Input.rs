//! # Identity::BuildInfo::Input: the raw values one build info record is collected from

/// The raw values one build info record is collected from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildInfoInputRow {
	/// The short product name.
	pub Product: String,

	/// The product version.
	pub Version: String,

	/// The release channel.
	pub Channel: String,

	/// The source commit.
	pub Commit: String,

	/// The build date, when the caller supplies one.
	pub Build_Date: Option<String>,

	/// The build kind, when the caller supplies one.
	pub Build_Kind: Option<String>,

	/// The target platform, when the caller supplies one.
	pub Platform: Option<String>,

	/// The Cargo feature set, in any order.
	pub Features: Vec<String>,
}

// Carrier subject Kind for one build info input row.
Carrier::Define_Container_Kind!(
	BuildInfoInputKind,
	"IdentityBuildInfoInput",
	BuildInfoInputRow
);

/// Canonical Container row carrying one build info input row as its Body.
pub type BuildInfoInputContainer = Carrier::Container<BuildInfoInputKind>;

/// Canonical Item-role alias for one build info input row Container row.
pub type BuildInfoInputNotice = Carrier::Notice<BuildInfoInputKind>;

impl BuildInfoInputRow {
	/// Wraps one build info input row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> BuildInfoInputContainer {
		BuildInfoInputContainer::From_Body(NoticeID.into(), self.clone())
	}
}
