//! # Hosted::ExtensionCompatibility::Resolver::Resolve: resolve one parsed manifest against the request

/// Resolve one parsed manifest against the request, returning the typed
/// compatibility answer.
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,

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

use super::Request::Struct as Request;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Dependency::Evaluate_Dependencies::Fn as Evaluate_Dependencies;
use crate::ExtensionCompatibility::Engine::Evaluate_Engine_At::Fn as Evaluate_Engine_At;
use crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn as Evaluate_Proposals;
use crate::ExtensionCompatibility::TargetPlatform::Target_Platform_Compatible::Fn as Target_Platform_Compatible;
