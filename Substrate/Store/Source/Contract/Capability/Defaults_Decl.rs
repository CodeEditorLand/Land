//! # LibraryStore::Contract::Capability::Defaults_Decl: the authored capabilities of the current compositions

/// The authored capabilities of the current compositions.
pub(super) fn Fn() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("CommandRelay"),

			Provided_By: String::from("Sky"),

			Compiled: true,

			Feature: Compositional::Cfg::Capability::Capability_Feature::Fn(
				"CommandRelay",
			),

			Tree: String::from("commands"),

			Tokens: vec![
				String::from("sky://command/execute"),
				String::from("CommandRelay"),
				String::from("SkyCommandRelay"),
				String::from("CloseDocument"),
			],
		},
		Type {
			ID: String::from("Window"),

			Provided_By: String::from("Mountain"),

			Compiled: true,

			Feature: Compositional::Cfg::Capability::Capability_Feature::Fn(
				"Window",
			),

			Tree: String::from("windows"),

			Tokens: vec![
				String::from("nativeHost:focusWindow"),
				String::from("nativeHost:closeWindow"),
				String::from("nativeHost:maximizeWindow"),
				String::from("nativeHost:minimizeWindow"),
				String::from("nativeHost:setTitle"),
				String::from("nativeHost:getWindows"),
			],
		},
		Type {
			ID: String::from("DocumentService"),

			Provided_By: String::from("Mountain"),

			Compiled: true,

			Feature: Compositional::Cfg::Capability::Capability_Feature::Fn(
				"DocumentService",
			),

			Tree: String::from("files"),

			Tokens: vec![
				String::from("model:open"),
				String::from("model:close"),
				String::from("model:get"),
				String::from("model:getAll"),
				String::from("model:updateContent"),
				String::from("textFile:read"),
				String::from("textFile:write"),
				String::from("text:open"),
			],
		},
	]
}

use super::*;
