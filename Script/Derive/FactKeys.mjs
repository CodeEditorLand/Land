/**
 * # Script/Derive/FactKeys: derive static key tables from parsed VS Code facts
 *
 * ## Contract
 *
 * - `Derive(RepoRoot) -> { artifacts: Map<RelativePath, Text>, counts }`: reads
 *   the parsed facts under `Element/Rest/Generated/Fact/` and the authored Rust
 *   sources they own, computes every derived key table, and renders the
 *   generated Rust module plus its freshness certificate. It writes nothing;
 *   `Script/DeriveKeys.mjs` owns the write-if-changed file step.
 * - `ScmMethods(Protocol) -> string[]`: the bare (`$`-stripped) methods of the
 *   `MainThreadSCM` and `MainThreadQuickDiff` protocol channels, sorted and
 *   unique. Every name comes from the protocol fact; nothing is typed by hand.
 * - `LanguageFeatureChannels(RouteSource) -> string[]`: the `"language:*"`
 *   string literals of the language-feature `Route.rs`, in first-appearance
 *   order, comments masked. The route arms are the authored source; the
 *   channel table is the projection.
 * - `RenderKeysRust(Scm, Language) -> string`: one Rust module with
 *   `ScmMethods::Const` and `LanguageFeatureChannels::Const`.
 * - `Sha256(Text) -> string`: hex digest used by the certificate.
 * - `MUST NOT` read any consumer file to decide a row: the facts and the
 *   authored route source are the only inputs.
 *
 * ## Limits
 *
 * - `LanguageFeatureChannels` treats every `"language:*"` literal outside a
 *   comment as a routed channel; a non-arm literal with that prefix would be
 *   included. The current source has none (all 71 literals are arms).
 * - A missing protocol channel is refused (`Error`), never silently skipped.
 * - Freshness is external: `Keys.certificate.json` records input and output
 *   digests, and `Script/DeriveKeys.mjs --check` compares rendered text.
 */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

/** Schema tag written into the freshness certificate. */
export const SCHEMA = "Land.FactKeys/1";

/** Parsed protocol fact written by Rest's fact scan. */
export const PROTOCOL_FACT = "Element/Rest/Generated/Fact/vscode-protocol.json";

/** Authored route source whose `"language:*"` arms own the bridge channels. */
export const LANGUAGE_ROUTE_SOURCE =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs";

/** Generated Rust module consumed by the two bridge re-exports. */
export const KEYS_RUST = "Element/Mountain/Configuration/Generated/Fact/Keys.rs";

/** Freshness certificate beside the generated Rust module. */
export const CERTIFICATE =
	"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json";

/** Protocol channels whose methods the `$scm:` Track family normalises. */
export const SCM_PROTOCOL_CHANNELS = ["MainThreadSCM", "MainThreadQuickDiff"];

/** Hex SHA-256 of UTF-8 text. */
export function Sha256(Text) {
	return createHash("sha256").update(Text, "utf8").digest("hex");
}

/** Locale-independent ascending comparison so generated order is stable. */
function Compare(Left, Right) {
	return Left < Right ? -1 : Left > Right ? 1 : 0;
}

/**
 * Blank Rust comments while keeping string literal contents intact, so a
 * literal extraction never picks up a commented-out arm. Handles line
 * comments, nested block comments, normal strings, char literals and raw
 * strings (`r"..."` / `r#"..."#`).
 */
export function MaskRustComments(Source) {
	const Out = Source.split("");
	const N = Source.length;
	let I = 0;

	const Blank = (From, To) => {
		for (let K = From; K < To && K < N; K++) {
			if (Source[K] !== "\n") Out[K] = " ";
		}
	};

	while (I < N) {
		const C = Source[I];
		const Next = Source[I + 1];

		if (C === "/" && Next === "/") {
			let J = I;
			while (J < N && Source[J] !== "\n") J++;
			Blank(I, J);
			I = J;
			continue;
		}

		if (C === "/" && Next === "*") {
			let J = I + 2;
			let Depth = 1;
			while (J < N && Depth > 0) {
				if (Source[J] === "/" && Source[J + 1] === "*") {
					Depth++;
					J += 2;
				} else if (Source[J] === "*" && Source[J + 1] === "/") {
					Depth--;
					J += 2;
				} else {
					J++;
				}
			}
			Blank(I, J);
			I = J;
			continue;
		}

		if (C === '"') {
			let J = I + 1;
			while (J < N) {
				if (Source[J] === "\\") {
					J += 2;
					continue;
				}
				if (Source[J] === '"') {
					J++;
					break;
				}
				J++;
			}
			I = J;
			continue;
		}

		if (C === "'") {
			// A simple char literal is `'x'` or an escape `'\n'`; a lifetime
			// (`'a`) has no closing quote and falls through as one character.
			if (Source[I + 1] === "\\") {
				let J = I + 2;
				while (J < N && J < I + 10 && Source[J] !== "'") J++;
				if (Source[J] === "'") {
					I = J + 1;
					continue;
				}
			} else if (Source[I + 2] === "'") {
				I += 3;
				continue;
			}
			I++;
			continue;
		}

		if (C === "r" && (Next === '"' || Next === "#")) {
			let J = I + 1;
			let Hashes = 0;
			while (Source[J] === "#") {
				Hashes++;
				J++;
			}
			if (Source[J] === '"') {
				const Close = '"' + "#".repeat(Hashes);
				const End = Source.indexOf(Close, J + 1);
				if (End >= 0) {
					I = End + Close.length;
					continue;
				}
			}
		}

		I++;
	}

	return Out.join("");
}

/**
 * Bare MainThread SCM protocol methods from the parsed protocol fact.
 * Refuses a missing protocol or channel and never invents a name.
 */
export function ScmMethods(Protocol) {
	const Channels = Protocol?.protocol?.channels;
	if (!Channels || typeof Channels !== "object") {
		throw new Error("vscode-protocol.json has no `protocol.channels` object");
	}

	const Seen = new Set();
	for (const Channel of SCM_PROTOCOL_CHANNELS) {
		const Entry = Channels[Channel];
		if (!Entry) {
			throw new Error(`protocol fact is missing channel \`${Channel}\``);
		}
		for (const Wire of Object.keys(Entry.methods ?? {})) {
			const Name = Wire.startsWith("$") ? Wire.slice(1) : Wire;
			if (Name.length > 0) Seen.add(Name);
		}
	}

	return [...Seen].sort(Compare);
}

/**
 * `"language:*"` channels routed by the language-feature bridge, in
 * first-appearance order, with comments masked.
 */
export function LanguageFeatureChannels(RouteSource) {
	const Masked = MaskRustComments(RouteSource);
	const Seen = new Set();
	for (const Match of Masked.matchAll(/"language:[^"\\]+"/g)) {
		const Name = Match[0].slice(1, -1);
		if (Name.length > 0) Seen.add(Name);
	}
	return [...Seen];
}

/** Escape a string literal for the generated Rust source. */
function EscapeRust(Text) {
	return Text.replaceAll("\\", "\\\\").replaceAll('"', '\\"');
}

/** Render one `pub mod Name { pub const Const:&[&str] = &[...]; }` block. */
function RenderBlock(Name, Doc, Rows) {
	const Lines = [];
	Lines.push(`/// ${Doc}`);
	Lines.push(`pub mod ${Name} {`);
	Lines.push(`\t/// ${Doc}`);
	if (Rows.length === 0) {
		Lines.push("\tpub const Const:&[&str] = &[];");
	} else {
		Lines.push("\tpub const Const:&[&str] = &[");
		for (const Row of Rows) {
			Lines.push(`\t\t"${EscapeRust(Row)}",`);
		}
		Lines.push("\t];");
	}
	Lines.push("}");
	return Lines;
}

/** Render the complete generated Rust module. */
export function RenderKeysRust(Scm, Language) {
	const Lines = [];
	Lines.push(
		"// Generated by `node Script/DeriveKeys.mjs` from parsed VS Code facts; do not edit.",
	);
	Lines.push("//");
	Lines.push("// # Generated_Fact_Keys: key tables derived from parsed VS Code facts");
	Lines.push("//");
	Lines.push("// ## Contract");
	Lines.push("//");
	Lines.push(
		"// - `ScmMethods::Const`: the bare MainThread SCM protocol methods (`$`",
	);
	Lines.push(
		"//   stripped) of the `MainThreadSCM` and `MainThreadQuickDiff` channels in",
	);
	Lines.push(
		"//   `Element/Rest/Generated/Fact/vscode-protocol.json`, sorted and unique.",
	);
	Lines.push(
		"// - `LanguageFeatureChannels::Const`: the `\"language:*\"` channels routed by",
	);
	Lines.push(
		"//   the language-feature bridge's `Route.rs`, in first-appearance order.",
	);
	Lines.push("// - `MUST NOT` be edited by hand: regenerate with");
	Lines.push("//   `node Script/DeriveKeys.mjs`; `node Script/DeriveKeys.mjs --check`");
	Lines.push("//   reports a stale table.");
	Lines.push("//");
	Lines.push("// ## Limits");
	Lines.push("//");
	Lines.push(
		"// - Only as current as the last Rest fact scan and `node Script/DeriveKeys.mjs`",
	);
	Lines.push(
		"//   run; `Keys.certificate.json` records the input and output digests.",
		"",
	);
	Lines.push(
		...RenderBlock(
			"ScmMethods",
			"Bare MainThread SCM method names normalised to the `$scm:` wire family.",
			Scm,
		),
	);
	Lines.push("");
	Lines.push(
		...RenderBlock(
			"LanguageFeatureChannels",
			"Channels owned by the language-feature bridge.",
			Language,
		),
	);
	Lines.push("");
	return Lines.join("\n");
}

/**
 * Compute every generated artifact and the freshness certificate in memory.
 * Throws when an input fact is missing or malformed.
 */
export function Derive(RepoRoot) {
	const ProtocolText = readFileSync(join(RepoRoot, PROTOCOL_FACT), "utf8");
	const RouteText = readFileSync(join(RepoRoot, LANGUAGE_ROUTE_SOURCE), "utf8");

	const Scm = ScmMethods(JSON.parse(ProtocolText));
	const Language = LanguageFeatureChannels(RouteText);
	const KeysText = RenderKeysRust(Scm, Language);

	const Certificate = {
		Generator: "Script/DeriveKeys.mjs",
		Schema: SCHEMA,
		Inputs: [
			{ Path: PROTOCOL_FACT, SHA256: Sha256(ProtocolText) },
			{ Path: LANGUAGE_ROUTE_SOURCE, SHA256: Sha256(RouteText) },
		],
		Outputs: [{ Path: KEYS_RUST, SHA256: Sha256(KeysText) }],
		Counts: {
			ScmMethods: Scm.length,
			LanguageFeatureChannels: Language.length,
		},
	};
	const CertificateText = JSON.stringify(Certificate, null, 2) + "\n";

	return {
		artifacts: new Map([
			[KEYS_RUST, KeysText],
			[CERTIFICATE, CertificateText],
		]),
		counts: Certificate.Counts,
	};
}
