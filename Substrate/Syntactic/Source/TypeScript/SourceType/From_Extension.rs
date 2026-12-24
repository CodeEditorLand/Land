//! # Syntactic::TypeScript::SourceType::From_Extension: From_Extension

	/// The source type an extension (without its dot) names, or `None`.
	///
	/// `ts` is unambiguous TypeScript; `mts` is module TypeScript and `cts`
	/// is CommonJS TypeScript (so a `.cts` fragment keeps top-level `return`
	/// semantics); `mjs`/`cjs` keep their explicit module kind, `jsx`/`tsx`
	/// enable JSX, and `js` is unambiguous.
	pub fn Fn(Extension:&str) -> Option<OxcSourceType> {
		match Extension {
			"ts" => Some(OxcSourceType::ts()),

			"mts" => Some(OxcSourceType::ts().with_module(true)),

			"cts" => Some(OxcSourceType::ts().with_commonjs(true)),

			"tsx" => Some(OxcSourceType::tsx()),

			"mjs" => Some(OxcSourceType::mjs()),

			"cjs" => Some(OxcSourceType::cjs()),

			"js" => Some(OxcSourceType::unambiguous()),

			"jsx" => Some(OxcSourceType::jsx()),

			_ => None,
		}
	}

use oxc_span::SourceType as OxcSourceType;
