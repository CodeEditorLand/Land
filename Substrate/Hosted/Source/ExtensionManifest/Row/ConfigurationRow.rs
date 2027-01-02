//! # Hosted::ExtensionManifest::Row::ConfigurationRow: one configuration property row from `contributes.configuration`

/// One configuration property row from `contributes.configuration`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Struct {
	pub Key: String,

	pub Type: String,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Default: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub MarkdownDescription: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Scope: Option<String>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Enum: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags: Option<Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Items: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
