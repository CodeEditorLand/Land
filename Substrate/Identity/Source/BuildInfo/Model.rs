//! # Identity::BuildInfo::Model: the typed build version metadata record

/// The build info schema identifier.
pub const Schema_ID:&str = "land.build-info/1";

/// The typed build version metadata record.
///
/// The field order is the canonical JSON order: `schema`, `product`,
/// `version`, `channel`, `commit`, `buildDate`, `buildKind`, `platform`,
/// `features`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildInfoModelRow {
	/// The schema this record was written against.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The short product name this build belongs to.
	#[serde(rename = "product")]
	pub Product:String,

	/// The product version this build reports.
	#[serde(rename = "version")]
	pub Version:String,

	/// The release channel (`stable`, `insider`, `development`, ...).
	#[serde(rename = "channel")]
	pub Channel:String,

	/// The source commit the build was made from.
	#[serde(rename = "commit")]
	pub Commit:String,

	/// The build date in UTC RFC 3339, or `unknown` when not supplied.
	#[serde(rename = "buildDate")]
	pub Build_Date:String,

	/// The build kind (`product`, `test`, ...).
	#[serde(rename = "buildKind")]
	pub Build_Kind:String,

	/// The target platform (`<os>-<arch>`).
	#[serde(rename = "platform")]
	pub Platform:String,

	/// The Cargo feature set of this build, sorted and deduplicated.
	#[serde(rename = "features")]
	pub Features:Vec<String>,
}

use serde::{Deserialize, Serialize};
