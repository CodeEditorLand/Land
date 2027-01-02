//! # Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_Compatible: whether an extension target platform is compatible with the host platform

/// Whether an extension's target platform is compatible with the host
/// platform, mirroring VS Code's `isTargetPlatformCompatible` for the
/// single-platform case.
pub fn Fn(
	Extension: &str,

	Host: &str,
) -> Compatibility {
	let Extension = Extension.trim().to_lowercase();

	let Host = Preferred_Platform(Host).to_lowercase();

	if Extension.is_empty()
		|| matches!(Extension.as_str(), "undefined" | "universal")
	{
		return Compatibility::Compatible;
	}

	if Extension == "unknown" {
		return Compatibility::Refuse(Refusal::PlatformMismatch {
			Extension,

			Host,
		});
	}

	if !Is_Safe_Registry_Segment(&Extension) {
		return Compatibility::Refuse(Refusal::PlatformUnsafe {
			Platform: Extension,
		});
	}

	if Host == "web" {
		return match Extension == "web" {
			true => Compatibility::Compatible,

			false => {
				Compatibility::Refuse(Refusal::PlatformMismatch {
					Extension,

					Host,
				})
			},
		};
	}

	match Extension == Host {
		true => Compatibility::Compatible,

		false => {
			Compatibility::Refuse(Refusal::PlatformMismatch { Extension, Host })
		},
	}
}

use super::Is_Safe_Registry_Segment::Fn as Is_Safe_Registry_Segment;
use super::Preferred_Platform::Fn as Preferred_Platform;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
