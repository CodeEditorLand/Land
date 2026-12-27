#!/usr/bin/env node
/**
 * # Script/ServiceGraph.mjs: static service graph over the workbench DI, the Sky `__CEL_SERVICES__` bag and Mountain's Tauri managed state
 *
 * Dependency-free, read-only. Every function takes the Land root and reads
 * authored sources plus the generated Rest fact tree; nothing is written.
 *
 * ## Graph
 *
 * - Workbench DI: `registerSingleton(IX, Impl, mode)` and `new SyncDescriptor`
 *   sites in `Dependency/Microsoft/Dependency/Editor/src/vs/**` are resolved to
 *   the service facts in `Element/Rest/Generated/Fact/services.json` through
 *   the file's imports and cross-module `refineServiceDecorator` aliases.
 *   `serviceCollection.set(IX, ...)` / `registerInstance(IX, ...)` sites are
 *   recorded as instance registrations when the identifier resolves.
 *   `consumers.json` contributes the consumer edges (`Service -> Module`).
 * - Service bag: `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`
 *   declares the `CelServicesProbe` keys; the object literal assigned to
 *   `globalThis.__CEL_SERVICES__` in `CELExposeAccessor.ts` populates them;
 *   `Element/Sky/Source` and `Element/Wind/Source` read them.
 * - Tauri state: `State<'_, T>` / `State<T>` parameters and `app.state::<T>()`
 *   calls in Mountain's Rust sources consume managed state; `.manage(expr)`
 *   calls provide it. The managed type of each provider is derived from the
 *   Rust source itself (`Arc::new(T::...)`, `T::Struct(...)`, `let` bindings in
 *   the same file, struct field types such as `Prepared.AppStateArc`, and
 *   `use ... as Alias` / `pub type Type = ...` definitions), not from an
 *   authored table.
 *
 * No allowlists: known drift is reported as a warning derived from the same
 * sources, never suppressed by a hand-maintained key list.
 *
 * ## Limits
 *
 * - Textual extraction, not a TypeScript or Rust type checker: re-exported or
 *   computed decorators, spread objects and macro-generated registrations are
 *   invisible. A `registerSingleton(id, ...)` call whose first argument is
 *   neither a known decorator name nor locally declared is treated as a dynamic
 *   helper (`dynamic`); service collections held in non-standard variable names
 *   are not resolved (`dynamic-only`).
 * - Only `CelServicesProbe` top-level keys are read from the declaration; keys
 *   added to the accessor outside the literal (for example `Object.assign`
 *   after the object) are invisible.
 * - Rust provider inference covers the shapes Mountain uses today; a provider
 *   expression it cannot classify is listed as `unresolved` and is not counted
 *   as managed, so a consumer of that type fails the gate until the shape is
 *   supported.
 */

import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";

/** Generated Rest fact tree relative to the Land root. */
export const DefaultFactsDirectory = "Element/Rest/Generated/Fact";

/** Vendored VS Code source root relative to the Land root. */
export const DefaultEditorSource = "Dependency/Microsoft/Dependency/Editor/src";

/** Rest payload module that builds `__CEL_SERVICES__`. */
export const DefaultAccessorSource =
	"Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts";

/** Final on-disk module path the accessor imports are written against. */
export const DefaultAccessorModule =
	"vs/workbench/browser/CELExposeAccessor.ts";

/** Sky bridge declaration of `CelServicesProbe`. */
export const DefaultBagDeclaration =
	"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts";

/** Shell sources that read `__CEL_SERVICES__`. */
export const DefaultBagReaderDirectories = [
	"Element/Sky/Source",
	"Element/Wind/Source",
];

/** Mountain's authored Rust source root relative to the Land root. */
export const DefaultMountainSource =
	"Element/Mountain/Configuration/Source";

/** The six modules of Rest's `Disable::Witness` as `vs/...` source paths. */
export const DisableWitnessModules = [
	"vs/workbench/contrib/update/browser/update.contribution.ts",
	"vs/workbench/contrib/update/electron-browser/update.contribution.ts",
	"vs/workbench/contrib/issue/browser/issue.contribution.ts",
	"vs/workbench/contrib/issue/electron-browser/issue.contribution.ts",
	"vs/workbench/contrib/userDataSync/browser/userDataSync.contribution.ts",
	"vs/workbench/contrib/processExplorer/electron-browser/processExplorer.contribution.ts",
];

/** Slash-normalize a path so Windows and POSIX runs compare equal. */
export function NormalizePath(Path) {
	return String(Path).split(sep).join("/").replaceAll("\\", "/");
}

/** Recursively list files under `Directory` whose name ends with one of `Extensions`. */
export function WalkFiles(Directory, Extensions, Output = []) {
	if (!existsSync(Directory)) return Output;

	for (const Entry of readdirSync(Directory)) {
		const Full = join(Directory, Entry);

		let Stats;

		try {
			Stats = statSync(Full);
		} catch {
			continue;
		}

		if (Stats.isDirectory()) {
			WalkFiles(Full, Extensions, Output);
		} else if (Extensions.some((Extension) => Entry.endsWith(Extension))) {
			Output.push(Full);
		}
	}

	return Output;
}

/** Read the generated Rest fact tables used by the graph. */
export function ReadFacts(Root) {
	const Directory = join(Root, DefaultFactsDirectory);

	return {
		services: JSON.parse(
			readFileSync(join(Directory, "services.json"), "utf8"),
		),
		consumers: JSON.parse(
			readFileSync(join(Directory, "consumers.json"), "utf8"),
		),
	};
}

/** Parse `import { A, B as C } from "..."` bindings: local -> { imported, from }. */
export function ParseImports(Text) {
	const Imports = new Map();

	for (const Match of Text.matchAll(
		/import\s*\{([^}]*)\}\s*from\s*["']([^"']+)["']/g,
	)) {
		const From = Match[2];

		for (const Part of Match[1].split(",")) {
			const Piece = Part.trim();

			if (!Piece) continue;

			const Binding =
				/^([A-Za-z_$][\w$]*)(?:\s+as\s+([A-Za-z_$][\w$]*))?$/.exec(
					Piece,
				);

			if (Binding) {
				Imports.set(Binding[2] ?? Binding[1], {
					imported: Binding[1],
					from: From,
				});
			}
		}
	}

	return Imports;
}

/**
 * Parse `const X = refineServiceDecorator<...>(Y)` aliases: local X -> base Y.
 * `refineServiceDecorator` returns its argument unchanged, so X and Y are the
 * same runtime service identifier.
 */
export function ParseRefinedDecorators(Text) {
	const Refined = new Map();

	for (const Match of Text.matchAll(
		/(?:export\s+)?const\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*refineServiceDecorator\s*(?:<[^>]*>)?\s*\(\s*([A-Za-z_$][\w$]*)\s*\)/g,
	)) {
		Refined.set(Match[1], Match[2]);
	}

	return Refined;
}

/** Normalize a registration mode from the third `registerSingleton` argument. */
function ModeOf(Raw) {
	const Text = Raw.trim();

	if (Text === "InstantiationType.Eager" || Text === "false") return "Eager";
	if (Text === "InstantiationType.Delayed" || Text === "true") return "Delayed";
	if (Text === "InstantiationType.Sync") return "Sync";
	return "Other";
}

/** Split a call's argument list on top-level commas, keeping strings intact. */
export function SplitArguments(Text) {
	const Args = [];

	let Current = "";

	let Depth = 0;

	for (let Index = 0; Index < Text.length; Index++) {
		const Character = Text[Index];

		if (Character === '"' || Character === "'" || Character === "`") {
			const Quote = Character;

			Current += Character;

			Index++;

			while (Index < Text.length) {
				Current += Text[Index];

				if (Text[Index] === "\\") {
					Index++;
					if (Index < Text.length) Current += Text[Index];
				} else if (Text[Index] === Quote) {
					break;
				}

				Index++;
			}

			continue;
		}

		if (Character === "(" || Character === "[" || Character === "{") {
			Depth++;
		} else if (Character === ")" || Character === "]" || Character === "}") {
			Depth--;
		}

		if (Character === "," && Depth === 0) {
			Args.push(Current.trim());
			Current = "";
			continue;
		}

		Current += Character;
	}

	if (Current.trim()) Args.push(Current.trim());

	return Args;
}

/**
 * Parse `registerSingleton(IX, Impl, mode)` calls, including
 * `registerSingleton(IX, new SyncDescriptor(Impl, [...], supportsDelayed))`.
 * Arguments are read with balanced parentheses so a nested `SyncDescriptor(`
 * does not truncate the call.
 */
export function ParseRegisterSingletonCalls(Text) {
	const Calls = [];

	for (const Match of Text.matchAll(/\bregisterSingleton\s*(?:<[^>]*>)?\s*\(/g)) {
		const Open = Match.index + Match[0].length - 1;

		const Close = MatchingBrace(Text, Open, "(", ")");

		if (Close < 0) continue;

		const Args = SplitArguments(Text.slice(Open + 1, Close));

		if (Args.length < 2) continue;

		const SymbolMatch = /^([A-Za-z_$][\w$]*)$/.exec(Args[0]);

		if (!SymbolMatch) continue;

		const Symbol = SymbolMatch[1];

		let Implementation = Args[1];

		let Mode = ModeOf(Args[2] ?? "");

		if (/^new\s+SyncDescriptor\b/.test(Implementation)) {
			const DescOpen = Implementation.indexOf("(");

			const DescClose = MatchingBrace(Implementation, DescOpen, "(", ")");

			const DescArgs = SplitArguments(
				Implementation.slice(DescOpen + 1, DescClose),
			);

			Implementation = `SyncDescriptor(${DescArgs[0] ?? "?"})`;

			// `SyncDescriptor(ctor, args, supportsDelayedInstantiation = false)`.
			Mode = DescArgs[2] === "true" ? "Delayed" : "Eager";
		}

		Calls.push({ symbol: Symbol, implementation: Implementation, mode: Mode });
	}

	return Calls;
}

/**
 * Parse instance registrations: `serviceCollection.set(IX, value)` (also
 * `services.set` / `collection.set`) and `registerInstance(IX, value)`.
 */
export function ParseCollectionSets(Text) {
	const Calls = [];

	for (const Match of Text.matchAll(
		/(?:serviceCollection|services|collection)\s*\.\s*set\s*\(\s*([A-Za-z_$][\w$]*)\s*,\s*([^)]*?)\s*\)/g,
	)) {
		Calls.push({
			symbol: Match[1],
			implementation: Match[2].trim().slice(0, 80),
		});
	}

	for (const Match of Text.matchAll(
		/registerInstance\s*\(\s*([A-Za-z_$][\w$]*)\s*,/g,
	)) {
		Calls.push({ symbol: Match[1], implementation: "(instance)" });
	}

	return Calls;
}

/**
 * Build a decorator resolver over the parsed module maps. `ResolveIn(Module,
 * Symbol)` follows imports, `refineServiceDecorator` aliases and a unique
 * symbol match, and answers the matching service fact row or `null`.
 */
export function CreateDecoratorResolver({
	ByModule,
	BySymbol,
	ImportsByModule,
	RefinedByModule,
	VsRoot,
}) {
	const ResolveIn = (Module, Symbol, Depth = 0) => {
		if (Depth > 4) return null;

		const Imports = ImportsByModule.get(Module) ?? new Map();

		const Imported = Imports.get(Symbol);

		if (Imported && Imported.from.startsWith(".")) {
			const Target = NormalizePath(
				relative(
					VsRoot,
					resolve(join(VsRoot, dirname(Module)), Imported.from),
				),
			).replace(/\.js$/, ".ts");

			const Refined = RefinedByModule.get(Target)?.get(Imported.imported);

			if (Refined) {
				const Hit = ResolveIn(Target, Refined, Depth + 1);

				if (Hit) return Hit;
			}

			const Candidates = ByModule.get(Target) ?? [];

			const Hit =
				Candidates.find((Each) => Each.Symbol === Imported.imported) ??
				Candidates[0];

			if (Hit) return Hit;
		}

		const Local = RefinedByModule.get(Module)?.get(Symbol);

		if (Local) return ResolveIn(Module, Local, Depth + 1);

		const Candidates = BySymbol.get(Symbol) ?? [];

		if (Candidates.length === 1) return Candidates[0];

		return null;
	};

	return ResolveIn;
}

/**
 * Build the workbench DI graph from the vendored VS Code sources and the Rest
 * service facts.
 */
export function BuildWorkbenchGraph(Root, Options = {}) {
	const VsRoot = join(
		Root,
		Options.EditorSource ?? DefaultEditorSource,
	);

	const Facts = Options.Facts ?? ReadFacts(Root);

	const Services = Facts.services;

	const Consumers = Facts.consumers;

	const ByModule = new Map();

	const BySymbol = new Map();

	for (const Service of Services) {
		if (!ByModule.has(Service.Module)) ByModule.set(Service.Module, []);

		ByModule.get(Service.Module).push(Service);

		if (!BySymbol.has(Service.Symbol)) BySymbol.set(Service.Symbol, []);

		BySymbol.get(Service.Symbol).push(Service);
	}

	const Files = WalkFiles(join(VsRoot, "vs"), [".ts"]);

	const ImportsByModule = new Map();

	const RefinedByModule = new Map();

	for (const File of Files) {
		const Text = readFileSync(File, "utf8");

		const Module = NormalizePath(relative(VsRoot, File));

		ImportsByModule.set(Module, ParseImports(Text));

		const Refined = ParseRefinedDecorators(Text);

		if (Refined.size) RefinedByModule.set(Module, Refined);
	}

	const ResolveIn = CreateDecoratorResolver({
		ByModule,
		BySymbol,
		ImportsByModule,
		RefinedByModule,
		VsRoot,
	});

	const Registrations = [];

	const Unresolved = [];

	const Dynamic = [];

	for (const File of Files) {
		const Module = NormalizePath(relative(VsRoot, File));

		if (/\.test\.ts$/.test(Module)) continue;

		const Text = readFileSync(File, "utf8");

		if (!Text.includes("registerSingleton") && !Text.includes(".set(")) {
			continue;
		}

		for (const Call of ParseRegisterSingletonCalls(Text)) {
			const Target = ResolveIn(Module, Call.symbol);

			if (!Target) {
				// A decorator name is either a known service symbol (`I...` or
				// present in the facts) or a local binding. Anything else is a
				// function parameter forwarded to `registerSingleton` by a
				// generic helper (for example `registerSingleton(id, ctor,
				// supportsDelayedInstantiation)`).
				const LooksLikeDecorator =
					/^I[A-Z]/.test(Call.symbol) || BySymbol.has(Call.symbol);

				if (LooksLikeDecorator) {
					Unresolved.push({
						kind: "registerSingleton",
						module: Module,
						symbol: Call.symbol,
						implementation: Call.implementation,
						mode: Call.mode,
					});
				} else {
					Dynamic.push({
						kind: "registerSingleton",
						module: Module,
						symbol: Call.symbol,
						implementation: Call.implementation,
						mode: Call.mode,
						reason: "service identifier forwarded as a function parameter",
					});
				}

				continue;
			}

			Registrations.push({
				kind: "registerSingleton",
				service: Target.ID,
				symbol: Target.Symbol,
				module: Target.Module,
				side: Target.Side,
				registrant: Module,
				implementation: Call.implementation,
				mode: Call.mode,
			});
		}

		for (const Call of ParseCollectionSets(Text)) {
			const Target = ResolveIn(Module, Call.symbol);

			if (!Target) continue;

			Registrations.push({
				kind: "collection.set",
				service: Target.ID,
				symbol: Target.Symbol,
				module: Target.Module,
				side: Target.Side,
				registrant: Module,
				implementation: Call.implementation,
				mode: "Instance",
			});
		}
	}

	const RegistrantsById = new Map();

	for (const Registration of Registrations) {
		if (!RegistrantsById.has(Registration.service)) {
			RegistrantsById.set(Registration.service, []);
		}

		RegistrantsById.get(Registration.service).push(Registration);
	}

	return {
		Root,
		VsRoot,
		Services,
		Consumers,
		ByModule,
		BySymbol,
		ImportsByModule,
		RefinedByModule,
		Registrations,
		RegistrantsById,
		Unresolved,
		Dynamic,
		ResolveIn,
	};
}

/** Derive unused, duplicate and dynamically-registered service sets from the graph. */
export function AnalyzeWorkbenchGraph(Graph) {
	const Unused = Graph.Services.filter((Service) => Service.Dependents === 0).map(
		(Service) => ({
			id: Service.ID,
			symbol: Service.Symbol,
			module: Service.Module,
			side: Service.Side,
			registrations: (Graph.RegistrantsById.get(Service.ID) ?? []).map(
				(Registration) => ({
					registrant: Registration.registrant,
					mode: Registration.mode,
					kind: Registration.kind,
				}),
			),
		}),
	);

	const Consumed = Graph.Services.filter((Service) => Service.Dependents > 0);

	const DynamicOnly = Consumed.filter(
		(Service) => !Graph.RegistrantsById.has(Service.ID),
	).map((Service) => ({
		id: Service.ID,
		symbol: Service.Symbol,
		module: Service.Module,
		side: Service.Side,
		dependents: Service.Dependents,
	}));

	const GroupBy = (Key) => {
		const Groups = new Map();

		for (const Service of Graph.Services) {
			const Value = Service[Key];

			if (!Groups.has(Value)) Groups.set(Value, []);

			Groups.get(Value).push(Service);
		}

		return [...Groups]
			.filter(([, Rows]) => Rows.length > 1)
			.map(([Value, Rows]) => ({
				value: Value,
				modules: Rows.map((Row) => ({
					module: Row.Module,
					side: Row.Side,
					dependents: Row.Dependents,
				})),
			}));
	};

	const MultiRegistrant = [...Graph.RegistrantsById]
		.filter(
			([, Rows]) =>
				new Set(Rows.map((Registration) => Registration.registrant)).size > 1,
		)
		.map(([Service, Rows]) => ({
			service: Service,
			registrants: [...new Set(Rows.map((Row) => Row.registrant))].sort(),
		}));

	return {
		Unused,
		DynamicOnly,
		DuplicateIds: GroupBy("ID"),
		DuplicateSymbols: GroupBy("Symbol"),
		MultiRegistrant,
	};
}

/** Scan `Text` from the `{` at `OpenIndex` to its matching `}`. */
export function MatchingBrace(Text, OpenIndex, Open = "{", Close = "}") {
	let Depth = 0;

	for (let Index = OpenIndex; Index < Text.length; Index++) {
		const Character = Text[Index];

		if (Character === '"' || Character === "'" || Character === "`") {
			const Quote = Character;

			Index++;

			while (Index < Text.length) {
				if (Text[Index] === "\\") {
					Index += 2;

					continue;
				}

				if (Text[Index] === Quote) break;

				Index++;
			}

			continue;
		}

		if (Character === "/" && Text[Index + 1] === "/") {
			while (Index < Text.length && Text[Index] !== "\n") Index++;

			continue;
		}

		if (Character === "/" && Text[Index + 1] === "*") {
			Index += 2;

			while (
				Index < Text.length &&
				!(Text[Index] === "*" && Text[Index + 1] === "/")
			) {
				Index++;
			}

			Index++;

			continue;
		}

		if (Character === Open) Depth++;
		else if (Character === Close) {
			Depth--;

			if (Depth === 0) return Index;
		}
	}

	return -1;
}

/** Top-level keys of `interface CelServicesProbe` in a `Services.d.ts` text. */
export function ParseBagDeclaration(Text) {
	const Start = Text.indexOf("interface CelServicesProbe");

	if (Start < 0) return { name: "CelServicesProbe", keys: [] };

	const Open = Text.indexOf("{", Start);

	const Close = MatchingBrace(Text, Open);

	if (Close < 0) return { name: "CelServicesProbe", keys: [] };

	const Keys = [];

	for (const Line of Text.slice(Open + 1, Close).split("\n")) {
		const Match = /^\t([A-Za-z_$][\w$]*)\??\s*:/.exec(Line);

		if (Match) Keys.push(Match[1]);
	}

	return { name: "CelServicesProbe", keys: Keys };
}

/**
 * Top-level keys of the object literal assigned to `globalThis.__CEL_SERVICES__
 * = { ... }`. Strings, template literals and comments are skipped so nested
 * object members are not reported.
 */
export function ParseAccessorBagKeys(Text) {
	const Marker = "globalThis.__CEL_SERVICES__ = {";

	const Start = Text.indexOf(Marker);

	if (Start < 0) return [];

	const Open = Text.indexOf("{", Start);

	const Keys = new Set();

	let Index = Open;

	let Depth = 0;

	let LineStart = true;

	while (Index < Text.length) {
		const Character = Text[Index];

		if (Character === "\n") {
			Index++;
			LineStart = true;
			continue;
		}

		if (Character === " " || Character === "\t" || Character === "\r") {
			Index++;
			continue;
		}

		if (Character === "/" && Text[Index + 1] === "/") {
			while (Index < Text.length && Text[Index] !== "\n") Index++;

			continue;
		}

		if (Character === "/" && Text[Index + 1] === "*") {
			Index += 2;

			while (
				Index < Text.length &&
				!(Text[Index] === "*" && Text[Index + 1] === "/")
			) {
				Index++;
			}

			Index += 2;

			continue;
		}

		if (Character === '"' || Character === "'" || Character === "`") {
			const Quote = Character;

			Index++;

			while (Index < Text.length) {
				if (Text[Index] === "\\") {
					Index += 2;
					continue;
				}

				if (Text[Index] === Quote) {
					Index++;
					break;
				}

				Index++;
			}

			LineStart = false;

			continue;
		}

		if (Character === "{") {
			Depth++;
			Index++;
			LineStart = false;
			continue;
		}

		if (Character === "}") {
			Depth--;
			Index++;

			if (Depth === 0) break;

			LineStart = false;
			continue;
		}

		if (Depth === 1 && LineStart) {
			const Match = /^([A-Za-z_$][\w$]*)\s*[:,]/.exec(
				Text.slice(Index, Index + 120),
			);

			if (Match) {
				Keys.add(Match[1]);
				Index += Match[1].length;
				LineStart = false;
				continue;
			}
		}

		LineStart = false;
		Index++;
	}

	return [...Keys];
}

/** Distinct service decorator symbols passed to `Resolve(InstantiationService, IX)`. */
export function ParseAccessorResolves(Text) {
	const Symbols = new Set();

	for (const Match of Text.matchAll(
		/Resolve\s*\(\s*InstantiationService\s*,\s*([A-Za-z_$][\w$]*)\s*,?\s*\)/g,
	)) {
		Symbols.add(Match[1]);
	}

	return [...Symbols];
}

/**
 * Keys read from `__CEL_SERVICES__` by shell sources:
 * `__CEL_SERVICES__?.Key`, `__CEL_SERVICES__.Key`, `__CEL_SERVICES__["Key"]`.
 * Answers a Map key -> Set of repo-relative files.
 */
export function ReadBagReaders(Root, Directories = DefaultBagReaderDirectories) {
	const Readers = new Map();

	const Add = (Key, File) => {
		if (!Readers.has(Key)) Readers.set(Key, new Set());

		Readers.get(Key).add(NormalizePath(relative(Root, File)));
	};

	for (const Directory of Directories) {
		for (const File of WalkFiles(join(Root, Directory), [
			".ts",
			".tsx",
			".js",
			".mjs",
			".astro",
		])) {
			const Text = readFileSync(File, "utf8");

			for (const Match of Text.matchAll(
				/__CEL_SERVICES__\s*(?:\?\.|\.)\s*([A-Za-z_$][\w$]*)/g,
			)) {
				Add(Match[1], File);
			}

			for (const Match of Text.matchAll(
				/__CEL_SERVICES__\s*\[\s*["'`]([\w$]+)["'`]\s*\]/g,
			)) {
				Add(Match[1], File);
			}
		}
	}

	return Readers;
}

/**
 * Build the `__CEL_SERVICES__` bag graph and its findings. `Graph` is the
 * workbench graph (its resolver maps the accessor's imported decorators).
 */
export function BuildBagGraph(Root, Graph, Options = {}) {
	const DeclarationPath = join(
		Root,
		Options.BagDeclaration ?? DefaultBagDeclaration,
	);

	const AccessorPath = join(
		Root,
		Options.AccessorSource ?? DefaultAccessorSource,
	);

	const Declaration = existsSync(DeclarationPath)
		? ParseBagDeclaration(readFileSync(DeclarationPath, "utf8"))
		: { name: "CelServicesProbe", keys: [] };

	const AccessorText = existsSync(AccessorPath)
		? readFileSync(AccessorPath, "utf8")
		: "";

	const Declared = new Set(Declaration.keys);

	const AccessorKeys = new Set(ParseAccessorBagKeys(AccessorText));

	const Readers = ReadBagReaders(Root, Options.ReaderDirectories);

	const AccessorImports = ParseImports(AccessorText);

	const ResolveIn = CreateDecoratorResolver({
		ByModule: Graph.ByModule,
		BySymbol: Graph.BySymbol,
		ImportsByModule: new Map([
			[DefaultAccessorModule, AccessorImports],
			...Graph.ImportsByModule,
		]),
		RefinedByModule: Graph.RefinedByModule,
		VsRoot: Graph.VsRoot,
	});

	const Exposed = ParseAccessorResolves(AccessorText).map((Symbol) => {
		const Service = ResolveIn(DefaultAccessorModule, Symbol);

		return {
			symbol: Symbol,
			service: Service?.ID ?? null,
			module: Service?.Module ?? null,
			side: Service?.Side ?? null,
			registered:
				Service !== null && Graph.RegistrantsById.has(Service.ID),
		};
	});

	const ReadKeys = [...Readers.keys()].sort();

	return {
		Declared,
		AccessorKeys,
		Readers,
		Exposed,
		UndeclaredReads: ReadKeys.filter((Key) => !Declared.has(Key)),
		UnpopulatedReads: ReadKeys.filter((Key) => !AccessorKeys.has(Key)),
		DeclaredNotPopulated: [...Declared]
			.filter((Key) => !AccessorKeys.has(Key))
			.sort(),
		UnreadAccessorKeys: [...AccessorKeys]
			.filter((Key) => !Readers.has(Key))
			.sort(),
		UnusedDeclared: [...Declared]
			.filter((Key) => !Readers.has(Key))
			.sort(),
	};
}

/**
 * Which services a set of disabled modules would stop providing while
 * consumers outside the disabled set remain. Modules may be spelled as
 * `.js` or without the `vs/` prefix (Rest's selection form).
 */
export function DisabledImpact(Graph, Modules) {
	const Normalize = (Module) => {
		let Result = NormalizePath(Module).replace(/\.js$/, ".ts");

		if (!Result.startsWith("vs/")) Result = `vs/${Result}`;

		return Result;
	};

	const Disabled = new Set(Modules.map(Normalize));

	const Affected = new Map();

	for (const Registration of Graph.Registrations) {
		if (!Disabled.has(Registration.registrant)) continue;

		if (!Affected.has(Registration.service)) {
			Affected.set(Registration.service, new Set());
		}

		Affected.get(Registration.service).add(Registration.registrant);
	}

	const Impact = [];

	for (const [Service, DisabledRegistrants] of Affected) {
		const AllRegistrants = Graph.RegistrantsById.get(Service) ?? [];

		const Remaining = AllRegistrants.filter(
			(Registration) => !Disabled.has(Registration.registrant),
		);

		if (Remaining.length) continue;

		const Outside = [
			...new Set(
				Graph.Consumers.filter(
					(Consumer) =>
						Consumer.Service.split("@")[0] === Service &&
						!Disabled.has(Consumer.Module),
				).map((Consumer) => Consumer.Module),
			),
		].sort();

		if (!Outside.length) continue;

		Impact.push({
			service: Service,
			registrants: [...DisabledRegistrants].sort(),
			consumersOutside: Outside,
		});
	}

	return Impact.sort((Left, Right) =>
		Left.service.localeCompare(Right.service),
	);
}

/**
 * Per-profile prune view over a `Validate()` result. `Profile` accepts
 * `{ ReachableSides: ["browser"], DisabledModules?: [...] }` (also `Sides` /
 * `Disabled` aliases). A service is reachable when its fact `Side` is `both`
 * or listed; `unknown` is excluded unless `IncludeUnknown: true`.
 * Returns `{ reachableSides, pruneCandidates, disabledImpact }`.
 */
export function ProfileReachability(Result, Profile = {}) {
	const Sides = [
		...(Profile.ReachableSides ?? Profile.Sides ?? Profile.Reachable ?? []),
	]
		.map((Side) => String(Side).trim().toLowerCase())
		.filter(Boolean);

	const Reachable = (Side) =>
		Side === "both" ||
		Sides.includes(Side) ||
		(Side === "unknown" && Profile.IncludeUnknown === true);

	const PruneCandidates = Result.Analysis.Unused.filter((Service) =>
		Reachable(Service.side),
	).map((Service) => ({
		id: Service.id,
		module: Service.module,
		side: Service.side,
		registrations: Service.registrations,
	}));

	const Disabled = Profile.DisabledModules ?? Profile.Disabled ?? [];

	return {
		reachableSides: Sides,
		pruneCandidates: PruneCandidates,
		disabledImpact:
			Disabled.length > 0 ? DisabledImpact(Result.Graph, Disabled) : [],
	};
}

/** Strip Rust line and block comments so doc examples do not count as code. */
export function StripRustComments(Text) {
	return Text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
}

/**
 * Parse `State<'_, T>` and `State<T>` parameter types. Nested generics such as
 * `Arc<ApplicationState>` are kept whole by balanced-angle scanning.
 */
export function ParseStateConsumers(Text) {
	const Consumers = [];

	for (const Match of Text.matchAll(/\bState\s*</g)) {
		const Start = Match.index + Match[0].length;

		let Depth = 1;

		let Index = Start;

		while (Index < Text.length && Depth > 0) {
			const Character = Text[Index];

			if (Character === "<") Depth++;
			else if (Character === ">") Depth--;

			Index++;
		}

		if (Depth !== 0) continue;

		const Inner = Text.slice(Start, Index - 1).trim();

		const Parts = [];

		let Current = "";

		let Nested = 0;

		for (const Character of Inner) {
			if (Character === "<") Nested++;
			else if (Character === ">") Nested--;

			if (Character === "," && Nested === 0) {
				Parts.push(Current);
				Current = "";
			} else {
				Current += Character;
			}
		}

		Parts.push(Current);

		const First = Parts[0].trim();

		const Type = /^'/.test(First)
			? Parts.slice(1).join(",").trim()
			: Inner;

		if (Type) Consumers.push(Type);
	}

	for (const Match of Text.matchAll(/\.state\s*::\s*<\s*([^>]+?)\s*>\s*\(\s*\)/g)) {
		Consumers.push(Match[1].trim());
	}

	return Consumers;
}

/** Parse `.manage(expr)` calls with balanced parentheses. */
export function ParseManageCalls(Text) {
	const Calls = [];

	for (const Match of Text.matchAll(/\.manage\s*\(/g)) {
		const Open = Match.index + Match[0].length - 1;

		const Close = MatchingBrace(Text, Open, "(", ")");

		if (Close < 0) continue;

		Calls.push(
			Text.slice(Open + 1, Close)
				.replace(/\s+/g, " ")
				.trim(),
		);
	}

	return Calls;
}

/**
 * Collect `path::Type as Alias` bindings from Rust text (plain `use ... as`
 * and grouped/nested `use ...::{ ..., Type as Alias }` alike): Alias -> path.
 */
export function ParseRustAliases(Text) {
	const Aliases = new Map();

	for (const Match of Text.matchAll(
		/\buse\s+([A-Za-z_][\w:]*(?:::\w+)*)\s+as\s+([A-Z]\w*)\s*;/g,
	)) {
		Aliases.set(Match[2], Match[1]);
	}

	for (const Match of Text.matchAll(
		/([A-Za-z_][\w:]*(?:::\w+)*)\s+as\s+([A-Z]\w*)\s*[,;}]/g,
	)) {
		if (!Aliases.has(Match[2])) Aliases.set(Match[2], Match[1]);
	}

	return Aliases;
}

/** Collect declared type names (`struct`, `enum`, `type`) from Rust text. */
export function ParseRustTypeNames(Text) {
	const Names = new Set();

	for (const Match of Text.matchAll(
		/\b(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum)\s+([A-Z]\w*)/g,
	)) {
		Names.add(Match[1]);
	}

	for (const Match of Text.matchAll(/\bpub\s+type\s+([A-Z]\w*)\s*=/g)) {
		Names.add(Match[1]);
	}

	return Names;
}

/**
 * Build the Tauri managed-state graph for Mountain: consumed `State<T>` types
 * and `.manage(...)` provider expressions. Each provider's managed type is
 * derived from the Rust source (`Arc::new(T::...)`, `T::Struct(...)`, `let`
 * bindings in the same file, `pub` struct field types and `use ... as` /
 * `pub type` definitions) rather than from an authored table.
 */
export function BuildTauriStateGraph(Root, Options = {}) {
	const SourceRoot = join(
		Root,
		Options.MountainSource ?? DefaultMountainSource,
	);

	const Files = WalkFiles(SourceRoot, [".rs"]);

	const Consumers = new Map();

	const Providers = [];

	const Texts = new Map();

	const AliasesByFile = new Map();

	const DeclaredTypes = new Set();

	for (const File of Files) {
		const Text = StripRustComments(readFileSync(File, "utf8"));

		const RelativePath = NormalizePath(relative(SourceRoot, File));

		Texts.set(RelativePath, Text);

		AliasesByFile.set(RelativePath, ParseRustAliases(Text));

		for (const Name of ParseRustTypeNames(Text)) DeclaredTypes.add(Name);

		for (const Type of ParseStateConsumers(Text)) {
			if (!Consumers.has(Type)) Consumers.set(Type, new Set());

			Consumers.get(Type).add(RelativePath);
		}

		for (const Expression of ParseManageCalls(Text)) {
			Providers.push({ file: RelativePath, expression: Expression });
		}
	}

	const CrateTypeCache = new Map();

	/** Follow `crate::...::Type` (alias) or `crate::...::Struct` to its definition. */
	const ResolveCratePath = (Path) => {
		if (!Path.startsWith("crate::")) return null;

		if (CrateTypeCache.has(Path)) return CrateTypeCache.get(Path);

		const Segments = Path.replace(/^crate::/, "").split("::");

		const TypeName = Segments.pop();

		const At = join(SourceRoot, `${Segments.join("/")}.rs`);

		let Result = null;

		if (existsSync(At)) {
			const RelativePath = NormalizePath(relative(SourceRoot, At));

			const Text =
				Texts.get(RelativePath) ??
				StripRustComments(readFileSync(At, "utf8"));

			if (TypeName === "Type") {
				const Alias = /\bpub\s+type\s+Type\s*=\s*([^;]+);/.exec(Text);

				if (Alias) Result = Alias[1].replace(/\s+/g, " ").trim();
			} else if (
				TypeName === "Struct" &&
				/\bpub\s+struct\s+Struct\b/.test(Text)
			) {
				Result = Segments[Segments.length - 1] ?? null;
			}
		}

		CrateTypeCache.set(Path, Result);

		return Result;
	};

	/** Resolve a type token in one file through `use ... as` and `pub type`. */
	const ResolveTypeIn = (RelativePath, Token) => {
		const Clean = Token.trim();

		if (/^Arc\s*</.test(Clean)) return Clean.replace(/\s+/g, " ");

		const Aliases = AliasesByFile.get(RelativePath) ?? new Map();

		if (Aliases.has(Clean)) {
			const Target = Aliases.get(Clean);

			const Followed = ResolveCratePath(Target);

			if (Followed) return Followed;

			const Parts = Target.split("::").filter(Boolean);

			const Last = Parts[Parts.length - 1];

			if ((Last === "Struct" || Last === "Type") && Parts.length > 1) {
				return Parts[Parts.length - 2];
			}

			return Last;
		}

		if (Clean.includes("::")) {
			return ResolveCratePath(Clean) ?? Clean.split("::").pop();
		}

		return Clean;
	};

	/** Resolve `let Variable = init;` in one file to a canonical type name. */
	const ResolveLet = (RelativePath, Variable) => {
		const Text = Texts.get(RelativePath) ?? "";

		const Match = new RegExp(
			`\\blet\\s+(?:mut\\s+)?${Variable}\\s*(?::\\s*([^=;]+?))?\\s*=\\s*([\\s\\S]*?);`,
		).exec(Text);

		if (!Match) return null;

		if (Match[1]) return ResolveTypeIn(RelativePath, Match[1]);

		const Init = Match[2].trim();

		const ArcNew = /^Arc\s*::\s*new\s*\(\s*([A-Z]\w*)\s*(?:::|\{)/.exec(
			Init,
		);

		if (ArcNew) return `Arc<${ResolveTypeIn(RelativePath, ArcNew[1])}>`;

		const Direct = /^([A-Z]\w*)\s*::\s*(?:new|Struct)\s*\(/.exec(Init);

		if (Direct) return ResolveTypeIn(RelativePath, Direct[1]);

		return null;
	};

	// `pub Name: Type` declarations; first declaration wins.
	const FieldTypes = new Map();

	for (const [RelativePath, Text] of Texts) {
		for (const Match of Text.matchAll(
			/\bpub\s+([A-Za-z_]\w*)\s*:\s*([A-Za-z_][\w:]*)/g,
		)) {
			if (!FieldTypes.has(Match[1])) {
				FieldTypes.set(Match[1], {
					file: RelativePath,
					type: Match[2],
				});
			}
		}
	}

	const ResolveProvider = (Provider) => {
		const Expr = Provider.expression;

		const RelativePath = Provider.file;

		// A fully qualified call such as `crate::...::NewState::Fn()`: its return
		// type is not derived from this expression.
		if (/^crate::/.test(Expr)) return null;

		const ArcNew = /^Arc\s*::\s*new\s*\(\s*([A-Z]\w*)\s*(?:::|\{)/.exec(
			Expr,
		);

		if (ArcNew) return `Arc<${ResolveTypeIn(RelativePath, ArcNew[1])}>`;

		const Direct = /^([A-Z]\w*)\s*::\s*(?:Struct|new)\s*\(/.exec(Expr);

		if (Direct) return ResolveTypeIn(RelativePath, Direct[1]);

		const FieldClone =
			/^([A-Za-z_]\w*)\s*\.\s*([A-Za-z_]\w*)\s*\.\s*clone\s*\(\s*\)$/.exec(
				Expr,
			);

		if (FieldClone) {
			const Field = FieldTypes.get(FieldClone[2]);

			return Field ? ResolveTypeIn(Field.file, Field.type) : null;
		}

		const LetClone =
			/^([A-Za-z_]\w*)\s*(?:\.\s*clone\s*\(\s*\))?$/.exec(Expr);

		if (LetClone) return ResolveLet(RelativePath, LetClone[1]);

		// `Reporter::Clone::Fn(&ReporterState::Fn(runtime))`: a leading
		// capitalized path is the module/type whose constructor or associated
		// function produces the managed value.
		const Leading = /^([A-Z]\w*)\s*::/.exec(Expr);

		if (Leading) return Leading[1];

		// Fall back to a declared type name mentioned in the expression.
		for (const Ident of Expr.matchAll(/\b([A-Z]\w*)\b/g)) {
			if (DeclaredTypes.has(Ident[1])) return Ident[1];
		}

		return null;
	};

	const ProvidersWithTypes = Providers.map((Provider) => ({
		...Provider,
		type: ResolveProvider(Provider),
	}));

	const ManagedTypes = new Set(
		ProvidersWithTypes.map((Provider) => Provider.type).filter(Boolean),
	);

	const MissingProviders = [...Consumers]
		.filter(([Type]) => !ManagedTypes.has(Type))
		.map(([Type, FilesSet]) => ({
			type: Type,
			files: [...FilesSet].sort(),
		}));

	const UnresolvedProviders = ProvidersWithTypes.filter(
		(Provider) => Provider.type === null,
	);

	const ManagedWithoutConsumers = [...ManagedTypes]
		.filter((Type) => !Consumers.has(Type))
		.sort();

	return {
		Consumers,
		Providers: ProvidersWithTypes,
		MissingProviders,
		UnresolvedProviders,
		ManagedWithoutConsumers,
	};
}

/**
 * Run every static service-graph check. Returns named findings (errors fail
 * the gate; warnings are advisory) plus the summary counts.
 */
export function Validate(Root, Options = {}) {
	const Facts = ReadFacts(Root);

	const Graph = BuildWorkbenchGraph(Root, {
		...Options,
		Facts,
	});

	const Analysis = AnalyzeWorkbenchGraph(Graph);

	const Bag = BuildBagGraph(Root, Graph, Options);

	const Tauri = BuildTauriStateGraph(Root, Options);

	const Findings = [];

	const Error = (Id, Message) =>
		Findings.push({ id: Id, severity: "error", message: Message });

	const Warn = (Id, Message) =>
		Findings.push({ id: Id, severity: "warning", message: Message });

	for (const Key of Bag.UnpopulatedReads) {
		Error(
			"bag-unpopulated-read",
			`__CEL_SERVICES__.${Key} is read by ${[
				...Bag.Readers.get(Key),
			].join(", ")} but CELExposeAccessor never populates it`,
		);
	}

	for (const Key of Bag.UndeclaredReads) {
		Warn(
			"bag-undeclared-read",
			`__CEL_SERVICES__.${Key} is read by ${[
				...Bag.Readers.get(Key),
			].join(", ")} but is not declared in CelServicesProbe; add it to the authored Services manifest and regenerate`,
		);
	}

	for (const Key of Bag.DeclaredNotPopulated) {
		Warn(
			"bag-declared-not-populated",
			`CelServicesProbe declares ${Key} but CELExposeAccessor never populates it`,
		);
	}

	for (const Exposed of Bag.Exposed) {
		if (Exposed.registered) continue;

		Error(
			"di-exposed-service-unregistered",
			Exposed.service === null
				? `CELExposeAccessor resolves ${Exposed.symbol} which matches no service fact`
				: `CELExposeAccessor exposes ${Exposed.symbol} (${Exposed.service}) but no registerSingleton / collection.set registrant provides it`,
		);
	}

	for (const Call of Graph.Unresolved) {
		Error(
			"di-unresolved-registration",
			`${Call.kind}(${Call.symbol}, ${Call.implementation}) in ${Call.module} resolves to no service fact`,
		);
	}

	for (const Missing of Tauri.MissingProviders) {
		Error(
			"tauri-unmanaged-state",
			`State<'_, ${Missing.type}> is consumed by ${Missing.files.join(", ")} but no derived .manage() provider registers ${Missing.type}`,
		);
	}

	for (const Unresolved of Tauri.UnresolvedProviders) {
		Warn(
			"tauri-unresolved-provider",
			`.manage(${Unresolved.expression}) in ${Unresolved.file} has no type derivable from the Rust source; a State<T> consumer of that type would fail the gate`,
		);
	}

	for (const Service of Analysis.Unused) {
		const Registrations = Service.registrations.length
			? Service.registrations
					.map((Registration) => `${Registration.mode} by ${Registration.registrant}`)
					.join("; ")
			: "no registrant";

		Warn(
			"di-unused-service",
			`${Service.id} (${Service.module}, side=${Service.side}) has 0 dependents; ${Registrations}`,
		);
	}

	for (const Duplicate of Analysis.DuplicateIds) {
		Warn(
			"di-duplicate-service-id",
			`service id ${Duplicate.value} is declared in ${Duplicate.modules
				.map((Module) => `${Module.module} (side=${Module.side})`)
				.join(", ")}`,
		);
	}

	for (const Duplicate of Analysis.DuplicateSymbols) {
		Warn(
			"di-duplicate-symbol",
			`decorator symbol ${Duplicate.value} is declared in ${Duplicate.modules
				.map((Module) => `${Module.module} (side=${Module.side})`)
				.join(", ")}`,
		);
	}

	if (Analysis.DynamicOnly.length) {
		Warn(
			"di-dynamic-only-registration",
			`${Analysis.DynamicOnly.length} consumed services have no statically resolved registrant: ${Analysis.DynamicOnly.map((Service) => Service.id).join(", ")}`,
		);
	}

	if (Analysis.MultiRegistrant.length) {
		Warn(
			"di-multi-registrant",
			`${Analysis.MultiRegistrant.length} services are registered by more than one module (entry/standalone overrides included)`,
		);
	}

	if (Bag.UnreadAccessorKeys.length) {
		Warn(
			"bag-unread-accessor-key",
			`${Bag.UnreadAccessorKeys.length} of ${Bag.AccessorKeys.size} accessor keys are not read from __CEL_SERVICES__ by Sky/Wind source (classes, aliases and external consumers included)`,
		);
	}

	if (Options.Witness !== false) {
		for (const Entry of DisabledImpact(Graph, DisableWitnessModules)) {
			Warn(
				"di-witness-disable-impact",
				`disabling the Disable::Witness modules would leave ${Entry.service} without registrant while ${Entry.consumersOutside.length} outside modules still consume it: ${Entry.consumersOutside.slice(0, 4).join(", ")}${Entry.consumersOutside.length > 4 ? ", ..." : ""}`,
			);
		}
	}

	const ExposedRegistered = Bag.Exposed.filter((Entry) => Entry.registered);

	return {
		Findings,
		Summary: {
			facts: {
				services: Facts.services.length,
				uniqueServiceIds: new Set(Facts.services.map((Service) => Service.ID))
					.size,
				consumers: Facts.consumers.length,
			},
			workbench: {
				files: Graph.ImportsByModule.size,
				registrations: Graph.Registrations.length,
				registerSingleton: Graph.Registrations.filter(
					(Registration) => Registration.kind === "registerSingleton",
				).length,
				collectionSet: Graph.Registrations.filter(
					(Registration) => Registration.kind === "collection.set",
				).length,
				distinctRegistered: Graph.RegistrantsById.size,
				unresolved: Graph.Unresolved.length,
				dynamic: Graph.Dynamic.length,
				exposedResolved: Bag.Exposed.length,
				exposedRegistered: ExposedRegistered.length,
				exposedUnregistered: Bag.Exposed.length - ExposedRegistered.length,
				unused: Analysis.Unused.length,
				unusedRegistered: Analysis.Unused.filter(
					(Service) => Service.registrations.length > 0,
				).length,
				dynamicOnly: Analysis.DynamicOnly.length,
				duplicateIds: Analysis.DuplicateIds.length,
				duplicateSymbols: Analysis.DuplicateSymbols.length,
				multiRegistrant: Analysis.MultiRegistrant.length,
			},
			bag: {
				declared: Bag.Declared.size,
				populated: Bag.AccessorKeys.size,
				read: Bag.Readers.size,
				undeclaredReads: Bag.UndeclaredReads.length,
				unpopulatedReads: Bag.UnpopulatedReads.length,
				declaredNotPopulated: Bag.DeclaredNotPopulated.length,
				unreadAccessorKeys: Bag.UnreadAccessorKeys.length,
			},
			tauri: {
				manageCalls: Tauri.Providers.length,
				derivedManagedTypes: new Set(
					Tauri.Providers.map((Provider) => Provider.type).filter(Boolean),
				).size,
				stateConsumerTypes: Tauri.Consumers.size,
				stateConsumerFiles: new Set(
					[...Tauri.Consumers.values()].flatMap((FilesSet) => [...FilesSet]),
				).size,
				missingProviders: Tauri.MissingProviders.length,
				unresolvedProviders: Tauri.UnresolvedProviders.length,
				managedWithoutConsumers: Tauri.ManagedWithoutConsumers.length,
			},
		},
		Graph,
		Analysis,
		Bag,
		Tauri,
	};
}
