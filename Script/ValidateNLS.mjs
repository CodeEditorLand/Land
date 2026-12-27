#!/usr/bin/env node
/**
 * Deterministic, dependency-free validation of Rest's generated NLS artefacts.
 *
 * Run from anywhere:
 *   node Script/ValidateNLS.mjs                 # every bundle under Element/Rest/Target/Bundle
 *   node Script/ValidateNLS.mjs <out-dir> [...] # explicit compiled output directories
 *   node Script/ValidateNLS.mjs --locale <file> <out-dir>
 *
 * `Rest::Server::Generated` writes four files into a compiled output directory:
 *   - `nls.messages.json`  the English default messages, in module walk order;
 *   - `nls.messages.js`    `globalThis._VSCODE_NLS_MESSAGES = <same array>;`
 *   - `nls.keys.json`      `[[moduleId, [key, ...]], ...]`, module walk order;
 *   - `nls.metadata.json`  `{ keys: { moduleId: [...] }, messages: { moduleId: [...] } }`.
 *
 * The runtime (`vs/nls.js`) looks a message up by array index, so the one
 * invariant that matters is that the flat message array, the per-module message
 * lists and the key lists describe exactly the same slots. This script checks:
 *   - every message is a non-empty string and `nls.messages.js` carries the
 *     same array as `nls.messages.json`;
 *   - every module in `nls.keys.json` has the same keys (text and order) in
 *     `nls.metadata.json`, one default message per key, and no metadata module
 *     is missing from `nls.keys.json`;
 *   - concatenating the metadata messages in `nls.keys.json` module order
 *     reproduces the flat message array exactly (a missing or unused slot is
 *     reported with its index and owning module/key);
 *   - with `--locale <file>`, a translated message array must have the same
 *     length as the English one: empty strings are missing translations and
 *     extra entries are unused translations, each reported by index and key.
 *
 * Duplicate keys inside one module are legal (the same key localized twice) and
 * are only counted. Writes nothing. Exit code 1 on any failure.
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const BundleRoot = join(RepoRoot, "Element/Rest/Target/Bundle");

const Passed = [];
const Failed = [];
const Check = (Name, Condition, Detail = "") => {
	if (Condition) Passed.push(Name);
	else Failed.push(`${Name}${Detail ? ` :: ${Detail}` : ""}`);
};

const ReadJson = (File) => JSON.parse(readFileSync(File, "utf8"));

/** Discover compiled output directories that carry the NLS artefacts. */
const Discover = () => {
	if (!existsSync(BundleRoot)) return [];
	const Found = [];
	for (const Variant of readdirSync(BundleRoot)) {
		const VariantDir = join(BundleRoot, Variant);
		if (!statSync(VariantDir).isDirectory()) continue;
		for (const Host of readdirSync(VariantDir)) {
			const Out = join(VariantDir, Host);
			if (existsSync(join(Out, "nls.messages.json"))) Found.push(Out);
		}
	}
	return Found.sort();
};

/** Parse `nls.messages.js` by running only that generated assignment in a sandbox. */
const LoadScriptMessages = (File) => {
	const Source = readFileSync(File, "utf8");
	const Context = vm.createContext({});
	new vm.Script(Source, { filename: File }).runInContext(Context, {
		timeout: 5000,
	});
	return Context._VSCODE_NLS_MESSAGES;
};

const KeyText = (Key) => (typeof Key === "string" ? Key : Key?.key);

/** Validate one compiled output directory; returns summary counts. */
const ValidateDir = (Out, LocaleFile) => {
	const Label = relative(RepoRoot, Out).split(sep).join("/");
	const MessagesFile = join(Out, "nls.messages.json");
	const ScriptFile = join(Out, "nls.messages.js");
	const KeysFile = join(Out, "nls.keys.json");
	const MetadataFile = join(Out, "nls.metadata.json");

	const Messages = ReadJson(MessagesFile);
	Check(`${Label}: nls.messages.json is an array`, Array.isArray(Messages));
	if (!Array.isArray(Messages)) return;

	Check(
		`${Label}: nls.messages.json is non-empty`,
		Messages.length > 0,
		`${Messages.length} entries`,
	);

	let EmptyMessages = 0;
	let NonStringMessages = 0;
	for (let Index = 0; Index < Messages.length; Index += 1) {
		if (typeof Messages[Index] !== "string") {
			NonStringMessages += 1;
			Check(
				`${Label}: message[${Index}] is a string`,
				false,
				typeof Messages[Index],
			);
		} else if (Messages[Index].length === 0) {
			EmptyMessages += 1;
		}
	}
	Check(
		`${Label}: every message is non-empty`,
		EmptyMessages === 0,
		`${EmptyMessages} empty default message(s)`,
	);
	Check(
		`${Label}: every message is a string`,
		NonStringMessages === 0,
		`${NonStringMessages} non-string entry(ies)`,
	);

	if (existsSync(ScriptFile)) {
		let ScriptMessages;
		let ScriptError = "";
		try {
			ScriptMessages = LoadScriptMessages(ScriptFile);
		} catch (Error) {
			ScriptError = String(Error);
		}
		Check(
			`${Label}: nls.messages.js runs`,
			ScriptError === "",
			ScriptError,
		);
		Check(
			`${Label}: nls.messages.js defines _VSCODE_NLS_MESSAGES`,
			Array.isArray(ScriptMessages),
		);
		if (Array.isArray(ScriptMessages)) {
			Check(
				`${Label}: nls.messages.js equals nls.messages.json`,
				ScriptMessages.length === Messages.length &&
					ScriptMessages.every((Each, Index) => Each === Messages[Index]),
				`js=${ScriptMessages.length} json=${Messages.length}`,
			);
		}
	} else {
		Check(`${Label}: nls.messages.js exists`, false);
	}

	if (!existsSync(KeysFile) || !existsSync(MetadataFile)) {
		Check(`${Label}: nls.keys.json exists`, existsSync(KeysFile));
		Check(`${Label}: nls.metadata.json exists`, existsSync(MetadataFile));
		return;
	}

	const Rows = ReadJson(KeysFile);
	const Metadata = ReadJson(MetadataFile);
	Check(`${Label}: nls.keys.json is an array`, Array.isArray(Rows));
	Check(
		`${Label}: nls.metadata.json has keys and messages objects`,
		Metadata !== null &&
			typeof Metadata === "object" &&
			Metadata.keys !== null &&
			typeof Metadata.keys === "object" &&
			Metadata.messages !== null &&
			typeof Metadata.messages === "object",
	);

	const MetadataKeys = Metadata?.keys ?? {};
	const MetadataMessages = Metadata?.messages ?? {};
	const SeenModules = new Set();
	let KeysCount = 0;
	let DuplicateKeys = 0;
	let FlatIndex = 0;
	let FirstMismatch = -1;
	let MissingModules = 0;
	let KeyOrderMismatches = 0;
	let MessageCountMismatches = 0;

	for (const Row of Array.isArray(Rows) ? Rows : []) {
		const ModuleID = Row?.[0];
		const Keys = Row?.[1];
		const ValidRow =
			typeof ModuleID === "string" &&
			ModuleID.length > 0 &&
			Array.isArray(Keys);
		Check(`${Label}: keys row is [moduleId, keys[]]`, ValidRow, String(ModuleID));
		if (!ValidRow) continue;
		Check(
			`${Label}: module ${ModuleID} appears once in nls.keys.json`,
			!SeenModules.has(ModuleID),
		);
		SeenModules.add(ModuleID);

		const KeysText = Keys.map(KeyText);
		Check(
			`${Label}: module ${ModuleID} has only non-empty string keys`,
			KeysText.every((Each) => typeof Each === "string" && Each.length > 0),
		);
		const Unique = new Set(KeysText);
		DuplicateKeys += KeysText.length - Unique.size;
		KeysCount += KeysText.length;

		const MetaKeys = MetadataKeys[ModuleID];
		const MetaMessages = MetadataMessages[ModuleID];
		if (!Array.isArray(MetaKeys) || !Array.isArray(MetaMessages)) {
			MissingModules += 1;
			Check(
				`${Label}: metadata has module ${ModuleID}`,
				false,
				`keys=${Array.isArray(MetaKeys)} messages=${Array.isArray(MetaMessages)}`,
			);
			continue;
		}

		const MetaKeysText = MetaKeys.map(KeyText);
		const SameKeys =
			MetaKeysText.length === KeysText.length &&
			MetaKeysText.every((Each, Index) => Each === KeysText[Index]);
		if (!SameKeys) {
			KeyOrderMismatches += 1;
			Check(
				`${Label}: metadata keys match nls.keys.json for ${ModuleID}`,
				false,
				`keys=${KeysText.length} metadata=${MetaKeysText.length}`,
			);
		}

		const SameCount = MetaMessages.length === KeysText.length;
		if (!SameCount) {
			MessageCountMismatches += 1;
			Check(
				`${Label}: one default message per key for ${ModuleID}`,
				false,
				`keys=${KeysText.length} messages=${MetaMessages.length}`,
			);
		}

		for (let Index = 0; Index < MetaMessages.length; Index += 1) {
			if (FlatIndex >= Messages.length) {
				Check(
					`${Label}: metadata message ${ModuleID}[${Index}] has a slot in nls.messages.json`,
					false,
					`flat index ${FlatIndex} beyond ${Messages.length}`,
				);
			} else if (
				FirstMismatch === -1 &&
				MetaMessages[Index] !== Messages[FlatIndex]
			) {
				FirstMismatch = FlatIndex;
				Check(
					`${Label}: nls.messages.json matches metadata at flat index ${FlatIndex}`,
					false,
					`module=${ModuleID} key=${KeysText[Index]} metadata=${JSON.stringify(MetaMessages[Index])} flat=${JSON.stringify(Messages[FlatIndex])}`,
				);
			}
			FlatIndex += 1;
		}
	}

	const ExtraMetadataModules = Object.keys(MetadataKeys).filter(
		(ModuleID) => !SeenModules.has(ModuleID),
	);
	const ExtraMessageModules = Object.keys(MetadataMessages).filter(
		(ModuleID) => !SeenModules.has(ModuleID),
	);
	Check(
		`${Label}: no metadata module is missing from nls.keys.json`,
		ExtraMetadataModules.length === 0,
		ExtraMetadataModules.slice(0, 5).join(", "),
	);
	Check(
		`${Label}: no message module is missing from nls.keys.json`,
		ExtraMessageModules.length === 0,
		ExtraMessageModules.slice(0, 5).join(", "),
	);
	if (FirstMismatch === -1) {
		Check(
			`${Label}: nls.messages.json is exactly the concatenated metadata messages`,
			FlatIndex === Messages.length,
			`flat=${Messages.length} metadata=${FlatIndex}`,
		);
	}

	// Flat index -> [moduleId, key], in the same order as the message array.
	const Slots = [];
	for (const Row of Array.isArray(Rows) ? Rows : []) {
		const ModuleID = Row?.[0];
		const KeysText = (Row?.[1] ?? []).map(KeyText);
		for (const Key of KeysText) Slots.push([ModuleID, Key]);
	}

	if (LocaleFile) {
		const LocaleLabel = relative(RepoRoot, LocaleFile).split(sep).join("/");
		const Translated = ReadJson(LocaleFile);
		Check(
			`${Label}: locale ${LocaleLabel} is an array`,
			Array.isArray(Translated),
		);
		if (Array.isArray(Translated)) {
			const Missing = [];
			for (let Index = 0; Index < Messages.length; Index += 1) {
				const Value = Translated[Index];
				if (typeof Value !== "string" || Value.length === 0) {
					const [ModuleID, Key] = Slots[Index] ?? ["?", "?"];
					Missing.push(`${Index} ${ModuleID}#${Key}`);
				}
			}
			const Unused = Math.max(0, Translated.length - Messages.length);
			Check(
				`${Label}: locale ${LocaleLabel} has no missing translations`,
				Missing.length === 0,
				`${Missing.length} missing: ${Missing.slice(0, 8).join("; ")}`,
			);
			Check(
				`${Label}: locale ${LocaleLabel} has no unused translations`,
				Unused === 0,
				`${Unused} extra entries beyond ${Messages.length}`,
			);
		}
	}

	console.log(
		`validated\t${Label}\t${Messages.length} message(s), ${SeenModules.size} module(s), ${KeysCount} key(s), ${DuplicateKeys} repeated key(s)`,
	);
	if (MissingModules > 0 || KeyOrderMismatches > 0 || MessageCountMismatches > 0) {
		console.log(
			`\tmodules missing from metadata=${MissingModules}, key order mismatches=${KeyOrderMismatches}, message count mismatches=${MessageCountMismatches}`,
		);
	}
};

const Arguments = process.argv.slice(2);
let LocaleFile = "";
const Directories = [];
for (let Index = 0; Index < Arguments.length; Index += 1) {
	const Each = Arguments[Index];
	if (Each === "--locale") {
		LocaleFile = resolve(Arguments[Index + 1] ?? "");
		Index += 1;
	} else if (Each === "--help" || Each === "-h") {
		console.log(
			"usage: node Script/ValidateNLS.mjs [--locale <translated-messages.json>] [<out-dir> ...]",
		);
		process.exit(0);
	} else {
		Directories.push(resolve(Each));
	}
}

const Targets = Directories.length > 0 ? Directories : Discover();
if (Targets.length === 0) {
	console.error(
		"ValidateNLS: no compiled NLS output directory found; build a bundle first or pass <out-dir>",
	);
	process.exit(1);
}

for (const Out of Targets) {
	if (!existsSync(join(Out, "nls.messages.json"))) {
		Failed.push(`${Out}: nls.messages.json missing`);
		continue;
	}
	ValidateDir(Out, LocaleFile);
}

console.log(`\n${Passed.length} check(s) passed, ${Failed.length} failed`);
for (const Each of Failed) console.log(`FAIL\t${Each}`);
process.exitCode = Failed.length === 0 ? 0 : 1;
