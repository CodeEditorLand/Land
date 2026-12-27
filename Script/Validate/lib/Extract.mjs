/**
 * # Script/Validate/lib/Extract: pure text extractors shared by validators
 *
 * Every function here is deterministic and side-effect free so the property
 * tests under `Script/Validate/test/` can exercise them with generated input.
 */

/**
 * Replace `//`, `/* *\/` and HTML comments with spaces, preserving length and
 * newlines so offsets still map to the original line numbers. String and
 * template literals are respected so `//` inside a URL is not a comment.
 *
 * @param {string} Text
 * @returns {string}
 */
export function StripComments(Text) {
	const Chars = Text.split("");
	const Length = Text.length;
	let Index = 0;
	let State = "code";

	const Blank = (From, To) => {
		for (let At = From; At < To && At < Length; At++) {
			if (Chars[At] !== "\n" && Chars[At] !== "\r") Chars[At] = " ";
		}
	};

	while (Index < Length) {
		const Char = Text[Index];
		const Next = Text[Index + 1];

		if (State === "code") {
			if (Char === "/" && Next === "/") {
				const Start = Index;

				while (Index < Length && Text[Index] !== "\n") Index++;

				Blank(Start, Index);
				continue;
			}

			if (Char === "/" && Next === "*") {
				const Start = Index;

				Index += 2;

				while (
					Index < Length &&
					!(Text[Index] === "*" && Text[Index + 1] === "/")
				) {
					Index++;
				}

				Index = Math.min(Length, Index + 2);
				Blank(Start, Index);
				continue;
			}

			if (Char === "<" && Next === "!" && Text[Index + 2] === "-" && Text[Index + 3] === "-") {
				const Start = Index;

				Index += 4;

				while (
					Index < Length &&
					!(Text[Index] === "-" && Text[Index + 1] === "-" && Text[Index + 2] === ">")
				) {
					Index++;
				}

				Index = Math.min(Length, Index + 3);
				Blank(Start, Index);
				continue;
			}

			if (Char === '"' || Char === "'" || Char === "`") {
				State = Char;
				Index++;
				continue;
			}

			Index++;
			continue;
		}

		// Inside a string literal.
		if (Char === "\\") {
			Index += 2;
			continue;
		}

		if (Char === State) {
			State = "code";
			Index++;
			continue;
		}

		if (Char === "\n" && State !== "`") {
			// An unterminated single-line string: recover at end of line.
			State = "code";
		}

		Index++;
	}

	return Chars.join("");
}

/**
 * Blank the contents of string and template literals (keeping quotes and
 * newlines) so property-name scans cannot match text inside documentation or
 * diagnostic string literals. Comments should be stripped first.
 *
 * @param {string} Text
 * @returns {string}
 */
export function MaskStrings(Text) {
	const Chars = Text.split("");
	const Length = Text.length;
	let Index = 0;

	while (Index < Length) {
		const Quote = Text[Index];

		if (Quote !== '"' && Quote !== "'" && Quote !== "`") {
			Index++;
			continue;
		}

		Index++;

		while (Index < Length) {
			const Char = Text[Index];

			if (Char === "\\") {
				Chars[Index] = " ";
				if (Index + 1 < Length && Text[Index + 1] !== "\n") {
					Chars[Index + 1] = " ";
				}
				Index += 2;
				continue;
			}

			if (Char === Quote) {
				Index++;
				break;
			}

			if (Char === "\n" && Quote !== "`") {
				break;
			}

			if (Char !== "\n" && Char !== "\r") Chars[Index] = " ";
			Index++;
		}
	}

	return Chars.join("");
}

/**
 * Extract the command list from Mountain's `invoke_handler(generate_handler![…])`
 * block. Returns `null` when no handler block is present.
 *
 * @param {string} Source Rust source text.
 * @returns {{ entries: { name: string, cfg: string | null }[], startLine: number } | null}
 */
export function ExtractGenerateHandler(Source) {
	const Lines = Source.replace(/\r\n?/g, "\n").split("\n");
	const Start = Lines.findIndex((Line) => Line.includes("generate_handler!["));

	if (Start === -1) return null;

	const Entries = [];
	let PendingCfg = null;
	const EntryPattern =
		/^(?:crate::)?([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*),?$/;

	for (let Index = Start; Index < Lines.length; Index++) {
		let Code = Lines[Index];

		if (Index === Start) {
			const At = Code.indexOf("generate_handler![");

			Code = Code.slice(At + "generate_handler![".length);
		}

		// Strip line comments (no string literal in this block contains `//`).
		Code = Code.replace(/\/\/.*$/, "").trim();

		if (!Code) continue;

		if (Index > Start && /^\]\)\s*;?$/.test(Code)) break;

		const Cfg = Code.match(/^#\[cfg\((.*)\)\]\s*(.*)$/);

		if (Cfg) {
			const Feature = Cfg[1].match(/feature\s*=\s*"([^"]+)"/);

			PendingCfg = Feature ? `feature:${Feature[1]}` : Cfg[1].trim();
			Code = Cfg[2].trim();

			if (!Code) continue;
		}

		const Entry = Code.match(EntryPattern);

		if (Entry) {
			const Segments = Entry[1].split("::");

			Entries.push({
				cfg: PendingCfg,
				name: Segments[Segments.length - 1],
			});
			PendingCfg = null;
		}
	}

	return { entries: Entries, startLine: Start + 1 };
}

/**
 * Parse one generated Cargo alias value, e.g.
 * `--config .config/land/generated/profiles/production.toml build -p Mountain --features RouteWindow,RouteIPC`.
 *
 * @param {string} Value
 * @returns {{ config: string, verb: "build" | "check", features: string[] } | null}
 */
export function ParseAlias(Value) {
	const Match = String(Value)
		.trim()
		.match(
			/^--config\s+(\S+)\s+(build|check)\s+-p\s+Mountain(?:\s+--features\s+([A-Za-z0-9_,]+))?\s*$/,
		);

	if (!Match) return null;

	return {
		config: Match[1],
		features: Match[3] ? Match[3].split(",").filter(Boolean) : [],
		verb: Match[2],
	};
}

/** Split a comma-separated feature string into trimmed non-empty items. */
export function SplitCsv(Value) {
	return String(Value ?? "")
		.split(",")
		.map((Each) => Each.trim())
		.filter(Boolean);
}

/** Read one string field `Name:"value"` from a descriptor block. */
function FieldString(Block, Name) {
	const Match = Block.match(
		new RegExp(`(?:^|\\n)\\s*${Name}\\s*:\\s*"((?:[^"\\\\]|\\\\.)*)"`),
	);

	return Match ? Match[1] : null;
}

/** Read one boolean field `Name:true|false` from a descriptor block. */
function FieldBoolean(Block, Name) {
	const Match = Block.match(
		new RegExp(`(?:^|\\n)\\s*${Name}\\s*:\\s*(true|false)`),
	);

	return Match ? Match[1] === "true" : null;
}

/** Read one `&["a", "b"]` list field from a descriptor block. */
function FieldList(Block, Name) {
	const Match = Block.match(
		new RegExp(`(?:^|\\n)\\s*${Name}\\s*:\\s*&\\[([^\\]]*)\\]`),
	);

	if (!Match) return null;

	return [...Match[1].matchAll(/"([^"]*)"/g)].map((Each) => Each[1]);
}

/**
 * Parse the generated `Profile_Descriptors.rs` table into descriptor objects.
 *
 * @param {string} Source
 * @returns {Record<string, any>[]}
 */
export function ExtractDescriptorEntries(Source) {
	const Text = Source.replace(/\r\n?/g, "\n");
	const Entries = [];
	const Pattern = /super::Descriptor\s*\{([\s\S]*?)\n\t\},/g;
	let Match;

	while ((Match = Pattern.exec(Text))) {
		const Block = Match[1];
		const Name = FieldString(Block, "Name");

		if (!Name) continue;

		Entries.push({
			Base: FieldString(Block, "Base"),
			Boot: FieldBoolean(Block, "Boot"),
			Cargo_Profile: FieldString(Block, "Cargo_Profile"),
			DevLog: FieldBoolean(Block, "DevLog"),
			ExtensionHost: FieldString(Block, "ExtensionHost"),
			Features: FieldList(Block, "Features") ?? [],
			Flavor: FieldString(Block, "Flavor"),
			Icon: FieldString(Block, "Icon"),
			LandRoute: FieldString(Block, "LandRoute"),
			Name,
			Pack: FieldString(Block, "Pack"),
			Preset: FieldString(Block, "Preset"),
			Preset_Compile: FieldString(Block, "Preset_Compile"),
			Product: FieldString(Block, "Product"),
			Reactor: FieldBoolean(Block, "Reactor"),
			Route_Features: FieldList(Block, "Route_Features") ?? [],
			Shell: FieldString(Block, "Shell"),
			Transport: FieldString(Block, "Transport"),
			Variant: FieldString(Block, "Variant"),
			Workbench: FieldString(Block, "Workbench"),
		});
	}

	return Entries;
}

/**
 * Parse the 23 named route presets from Mountain's `Route/Table/Presets.rs`.
 *
 * @param {string} Source
 * @returns {Map<string, { shell: string, workbench: string, extensionHost: string, transport: string, presetCompile: string }>}
 */
export function ExtractPresetRows(Source) {
	const Rows = new Map();
	const Start = Source.indexOf("pub const Const");
	const Slice = Start === -1 ? Source : Source.slice(Start);
	const Pattern =
		/\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,?\s*\)/g;
	let Match;

	while ((Match = Pattern.exec(Slice))) {
		Rows.set(Match[1], {
			extensionHost: Match[4],
			presetCompile: Match[6],
			shell: Match[2],
			transport: Match[5],
			workbench: Match[3],
		});
	}

	return Rows;
}

/**
 * Parse the stable icon variant keys from Maintain's `Icon/Variant.rs`.
 *
 * @param {string} Source
 * @returns {Set<string>} lower-cased keys accepted by `From_Key`.
 */
export function ExtractIconKeys(Source) {
	const Keys = new Set();
	const Start = Source.indexOf("pub fn From_Key");

	if (Start === -1) return Keys;

	const End = Source.indexOf("\n\t}", Start);
	const Slice = Source.slice(Start, End === -1 ? undefined : End);

	for (const Match of Slice.matchAll(/eq_ignore_ascii_case\("([^"]+)"\)/g)) {
		Keys.add(Match[1].toLowerCase());
	}

	return Keys;
}

/**
 * Derive the icon variant key from a profile environment using the same
 * precedence as `Icon::Variant::Of_Environment`:
 * `IconVariant=reactor` / reactor features → `IconVariant` → Minimal/Embedded
 * preset → workbench pack / Bundled variant → shell default.
 *
 * @param {Record<string, string>} Environment
 * @param {Set<string>} Keys valid keys from `ExtractIconKeys`.
 * @returns {string}
 */
export function DeriveIcon(Environment, Keys) {
	const IconKey = String(Environment.IconVariant ?? "").trim();

	if (IconKey && Keys.has(IconKey.toLowerCase())) {
		if (IconKey.toLowerCase() === "reactor") return "reactor";
	}

	const Features = String(Environment.CargoFeatures ?? "")
		.split(/[,\s+]+/)
		.map((Each) => Each.trim())
		.filter(Boolean);

	if (
		Features.some(
			(Each) =>
				Each === "RestReactorBuild" ||
				Each.startsWith("Reactor") ||
				Each.startsWith("Proactor"),
		)
	) {
		return "reactor";
	}

	if (IconKey && Keys.has(IconKey.toLowerCase())) {
		return IconKey.toLowerCase();
	}

	const Preset = String(Environment.LandPreset ?? "").toLowerCase();

	if (Preset === "minimal" || Preset === "embedded") return "embedded";

	const Variant = String(Environment.Variant ?? "");
	const Pack = String(Environment.Pack ?? "").toLowerCase();

	if (Pack === "workbench" || Variant.startsWith("Bundled/")) return "bundled";

	switch (Variant) {
		case "Node":
			return "nodefirst";
		case "Electron":
			return "full";
		case "Mountain":
		case "Mountain/WebviewHost":
			return "rustonly";
		default:
			return "default";
	}
}

/** Extract the `[features]` table of a parsed Cargo manifest as name → items. */
export function FeatureTable(Manifest) {
	const Features = Manifest?.features;

	if (!Features || typeof Features !== "object" || Array.isArray(Features)) {
		return new Map();
	}

	const Table = new globalThis.Map();

	for (const [Name, Value] of Object.entries(Features)) {
		Table.set(
			Name,
			Array.isArray(Value)
				? Value.filter((Each) => typeof Each === "string")
				: [],
		);
	}

	return Table;
}

/**
 * Parse the `DefineTable` entries out of Wind's generated `Defines.ts`.
 *
 * @param {string} Source
 * @returns {{ Define: string, Env: string, Default: string, Kind: string }[]}
 */
export function ExtractDefineTable(Source) {
	const Entries = [];
	const Pattern =
		/\{\s*Define:\s*"([^"]+)",\s*Env:\s*"([^"]+)",\s*Default:\s*"((?:[^"\\]|\\.)*)",\s*Kind:\s*"([^"]+)"\s*\}/g;

	for (const Match of Source.matchAll(Pattern)) {
		Entries.push({
			Default: Match[3],
			Define: Match[1],
			Env: Match[2],
			Kind: Match[4],
		});
	}

	return Entries;
}

/**
 * Parse the `Build::Define::Table` tuples from Common's `Table.rs`.
 *
 * @param {string} Source
 * @returns {{ Define: string, Env: string, Default: string, Kind: string }[]}
 */
export function ExtractRustDefineTable(Source) {
	const Entries = [];
	const Start = Source.indexOf("pub const Const");
	const End = Start === -1 ? -1 : Source.indexOf("];", Start);
	const Slice = Start === -1 ? Source : Source.slice(Start, End === -1 ? undefined : End);
	const Pattern = /\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]*)"\s*,\s*"([^"]+)"\s*\)/g;

	for (const Match of Slice.matchAll(Pattern)) {
		Entries.push({
			Default: Match[3],
			Define: Match[1],
			Env: Match[2],
			Kind: Match[4],
		});
	}

	return Entries;
}

/**
 * Find every `import.meta.env` access in stripped source.
 *
 * @param {string} Source comment-stripped text.
 * @returns {{ kind: "bare" | "dot" | "bracket" | "dynamic", key: string | null, index: number }[]}
 */
export function ExtractImportMetaEnv(Source) {
	const Accesses = [];
	const Pattern = /import\.meta\.env/g;

	for (const Match of Source.matchAll(Pattern)) {
		const After = Match.index + Match[0].length;
		const Rest = Source.slice(After);
		const Dot = Rest.match(/^\.([A-Za-z_$][\w$]*)/);
		const BracketLiteral = Rest.match(/^\[\s*(["'])([^"']*)\1\s*\]/);

		if (Dot) {
			Accesses.push({ index: Match.index, key: Dot[1], kind: "dot" });
		} else if (BracketLiteral) {
			Accesses.push({
				index: Match.index,
				key: BracketLiteral[2],
				kind: "bracket",
			});
		} else if (Rest.startsWith("[")) {
			Accesses.push({ index: Match.index, key: null, kind: "dynamic" });
		} else {
			Accesses.push({ index: Match.index, key: null, kind: "bare" });
		}
	}

	return Accesses;
}

/**
 * Find every `process.env` access in stripped source.
 *
 * @param {string} Source
 * @returns {number[]} character offsets.
 */
export function ExtractProcessEnv(Source) {
	const Offsets = [];

	for (const Match of Source.matchAll(/\bprocess\.env\b/g)) {
		Offsets.push(Match.index);
	}

	return Offsets;
}
