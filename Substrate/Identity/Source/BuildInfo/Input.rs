//! # Identity::BuildInfo::Input: the raw values one build info record is collected from

/// The raw values one build info record is collected from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildInfoInputRow {
	/// The short product name.
	pub Product:String,

	/// The product version.
	pub Version:String,

	/// The release channel.
	pub Channel:String,

	/// The source commit.
	pub Commit:String,

	/// The build date, when the caller supplies one.
	pub Build_Date:Option<String>,

	/// The build kind, when the caller supplies one.
	pub Build_Kind:Option<String>,

	/// The target platform, when the caller supplies one.
	pub Platform:Option<String>,

	/// The Cargo feature set, in any order.
	pub Features:Vec<String>,
}
