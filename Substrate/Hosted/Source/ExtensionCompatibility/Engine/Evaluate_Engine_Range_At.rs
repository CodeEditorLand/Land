//! # Hosted::ExtensionCompatibility::Engine::Evaluate_Engine_Range_At: evaluate one engines.vscode range against a product version and date

/// Evaluate one `engines.vscode` range against a product version/date,
/// returning typed refusal reasons.
pub fn Fn(
	Range: &str,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> Compatibility {
	let Range = Range.trim();

	if Range == "*" {
		return Compatibility::Compatible;
	}

	let Some(Parsed) = Parse_Engine_Range(Range) else {
		return Compatibility::Refuse(Refusal::EngineRangeUnparseable {
			Range: Range.to_string(),
		});
	};

	let Some(Current) = Parse_Version_Core(ProductVersion) else {
		return Compatibility::Refuse(Refusal::ProductVersionUnparseable {
			Version: ProductVersion.to_string(),
		});
	};

	if Parsed.Major == 0 {
		if !Parsed.MajorEqual || !Parsed.MinorEqual {
			return Compatibility::Refuse(Refusal::EngineRangeNotSpecific {
				Range: Range.to_string(),
			});
		}
	} else if !Parsed.MajorEqual {
		return Compatibility::Refuse(Refusal::EngineRangeNotSpecific {
			Range: Range.to_string(),
		});
	}

	let ProductParts = ProductDate.and_then(Parse_Product_Date);

	match Engine_Range_Matches(&Parsed, Current, ProductParts) {
		true => Compatibility::Compatible,

		false => {
			Compatibility::Refuse(Refusal::EngineMismatch {
				Range: Range.to_string(),

				Product: ProductVersion.to_string(),
			})
		},
	}
}

use super::Parse::Engine_Range_Matches::Fn as Engine_Range_Matches;
use super::Parse::Parse_Engine_Range::Fn as Parse_Engine_Range;
use super::Parse::Parse_Product_Date::Fn as Parse_Product_Date;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::Version::Parse_Version_Core::Fn as Parse_Version_Core;
