//! # LibraryStore::Contract::Constraint::From: map a resolved build request to its constraints: the workbench names the host and the flags decide whether a browser build needs the desktop shell

/// Map a resolved build request to the constraints it asks for: the workbench
/// names the host, the feature flags decide whether a browser build still
/// needs the desktop shell. A profile with no features has no host; `Electron`
/// has no destination yet; any other workbench is refused by name.
pub fn Fn(
	Workbench: &str,

	Features: &[(String, bool)],
) -> Result<Type, String> {
	if Features.is_empty() {
		return Err(String::from(
			"profile declares no features: a bundler profile has no host",
		));
	}

	let Desktop = || {
		Type {
			Forbidden: Vec::new(),

			Host: String::from("Desktop"),

			ID: String::from("Active"),

			Required: vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],
		}
	};

	match Workbench {
		"Mountain" => Ok(Desktop()),

		"Browser" => {
			let Feature = |Name: &str| {
				Features
					.iter()
					.find(|Each| Each.0 == Name)
					.map(|Each| Each.1)
					.unwrap_or(false)
			};

			if !Feature("tauri_ipc") && !Feature("mountain_providers") {
				Ok(Type {
					Forbidden: vec![String::from("Window")],

					Host: String::from("Server"),

					ID: String::from("Active"),

					Required: vec![String::from("DocumentService")],
				})
			} else {
				Ok(Desktop())
			}
		},

		"Electron" => Err(String::from("Electron host has no destination yet")),

		Other => {
			Err(format!(
				"unknown workbench `{Other}`: no constraint record declared"
			))
		},
	}
}

use super::*;
