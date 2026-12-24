//! # Environment::Emit::Emit_Profile: Emit_Profile



/// Emit the profile sentinel (`Profile`, `Pack`, `Bundle`, `Compiler`) from the
/// resolved environment, watching the keys that select them.
pub fn Fn(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,
) {
	let Get = |Key:&str| Environment.get(Key).cloned().unwrap_or_default();

	let Browser = Get("Browser");

	let MountainProfile = Get("Mountain");

	let Electron = Get("Electron");

	let Bundle = Get("Bundle");

	let Compiler = Get("Compiler");

	for Key in
		["Browser", "Mountain", "Electron", "Bundle", "Compiler", "Profile"]
	{
		Directives.Watch_Env(Key);
	}

	let Named = match Environment.get("Profile") {
		Some(Value) => Value.clone(),

		None => {
			if Electron == "true" {
				if Compiler.eq_ignore_ascii_case("rest") {
					"debug-electron-rest".into()
				} else {
					"debug-electron".into()
				}
			} else if MountainProfile == "true" {
				"debug-mountain".into()
			} else if Browser == "true" {
				"debug".into()
			} else {
				"unknown".into()
			}
		},
	};

	let Workbench = if Electron == "true" {
		"Electron"
	} else if MountainProfile == "true" {
		"Mountain"
	} else if Browser == "true" {
		"Browser"
	} else {
		"Unknown"
	};

	let CompilerLabel =
		if Compiler.is_empty() { "default" } else { Compiler.as_str() };

	Directives.Set("Profile", &Named);

	Directives.Set("Pack", Workbench);

	Directives.Set("Bundle", &Bundle);

	Directives.Set("Compiler", CompilerLabel);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;
