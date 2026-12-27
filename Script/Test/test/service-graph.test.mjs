import assert from "node:assert/strict";
import { test } from "node:test";

import {
	CreateDecoratorResolver,
	DisabledImpact,
	MatchingBrace,
	MountainManagedStates,
	ParseAccessorBagKeys,
	ParseAccessorResolves,
	ParseBagDeclaration,
	ParseImports,
	ParseManageCalls,
	ParseRefinedDecorators,
	ParseRegisterSingletonCalls,
	ParseStateConsumers,
	SplitArguments,
	StripRustComments,
} from "../../ServiceGraph.mjs";

test("registerSingleton: plain Delayed call", () => {
	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton(IFoo, Foo, InstantiationType.Delayed);",
		),
		[{ symbol: "IFoo", implementation: "Foo", mode: "Delayed" }],
	);
});

test("registerSingleton: new SyncDescriptor modes", () => {
	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton(IEditorService, new SyncDescriptor(EditorService, [undefined], false));",
		),
		[
			{
				symbol: "IEditorService",
				implementation: "SyncDescriptor(EditorService)",
				mode: "Eager",
			},
		],
	);

	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton(IRemote, new SyncDescriptor(RemoteStub, [channel], true));",
		),
		[
			{
				symbol: "IRemote",
				implementation: "SyncDescriptor(RemoteStub)",
				mode: "Delayed",
			},
		],
	);

	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton(IThing, new SyncDescriptor(Thing));",
		),
		[
			{
				symbol: "IThing",
				implementation: "SyncDescriptor(Thing)",
				mode: "Eager",
			},
		],
	);
});

test("registerSingleton: generic call and dynamic helper", () => {
	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton<IFoo>(IFoo, Foo, InstantiationType.Eager);",
		),
		[{ symbol: "IFoo", implementation: "Foo", mode: "Eager" }],
	);

	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"registerSingleton(id, ctor, supportsDelayedInstantiation);",
		),
		[{ symbol: "id", implementation: "ctor", mode: "Other" }],
	);
});

test("registerSingleton: a function definition is not a call", () => {
	assert.deepEqual(
		ParseRegisterSingletonCalls(
			"export function registerSingleton<T>(id: ServiceIdentifier<T>, ctor: any, supportsDelayedInstantiation: boolean): void {",
		),
		[],
	);
});

test("SplitArguments keeps nested calls and strings whole", () => {
	assert.deepEqual(
		SplitArguments('IEditorService, new SyncDescriptor(EditorService, [undefined], false)'),
		["IEditorService", "new SyncDescriptor(EditorService, [undefined], false)"],
	);

	assert.deepEqual(SplitArguments('IFoo, "a,b", Bar'), ["IFoo", '"a,b"', "Bar"]);
});

test("refineServiceDecorator aliases resolve across modules", () => {
	const VsRoot = "/repo/vs";

	const ByModule = new Map([
		[
			"vs/platform/theme/common/themeService.ts",
			[
				{
					ID: "themeService",
					Symbol: "IThemeService",
					Module: "vs/platform/theme/common/themeService.ts",
					Side: "both",
					Dependents: 338,
				},
			],
		],
	]);

	const BySymbol = new Map([
		["IThemeService", ByModule.get("vs/platform/theme/common/themeService.ts")],
	]);

	const ImportsByModule = new Map([
		[
			"vs/platform/theme/common/themeService.ts",
			new Map(),
		],
		[
			"vs/workbench/services/themes/common/workbenchThemeService.ts",
			ParseImports(
				'import { IThemeService } from "../../../../platform/theme/common/themeService.js";',
			),
		],
		[
			"vs/workbench/services/themes/browser/workbenchThemeService.ts",
			ParseImports(
				'import { IWorkbenchThemeService } from "../common/workbenchThemeService.js";',
			),
		],
	]);

	const CommonText =
		'import { refineServiceDecorator } from "../../../../platform/instantiation/common/instantiation.js";\nimport { IThemeService } from "../../../../platform/theme/common/themeService.js";\nexport const IWorkbenchThemeService = refineServiceDecorator<IThemeService, IWorkbenchThemeService>(IThemeService);';

	const RefinedByModule = new Map([
		[
			"vs/workbench/services/themes/common/workbenchThemeService.ts",
			ParseRefinedDecorators(CommonText),
		],
	]);

	const ResolveIn = CreateDecoratorResolver({
		ByModule,
		BySymbol,
		ImportsByModule,
		RefinedByModule,
		VsRoot,
	});

	assert.equal(
		RefinedByModule.get(
			"vs/workbench/services/themes/common/workbenchThemeService.ts",
		).get("IWorkbenchThemeService"),
		"IThemeService",
	);

	assert.equal(
		ResolveIn(
			"vs/workbench/services/themes/browser/workbenchThemeService.ts",
			"IWorkbenchThemeService",
		).ID,
		"themeService",
	);
});

test("ParseBagDeclaration reads only top-level CelServicesProbe keys", () => {
	const Text = [
		"interface CelServicesProbe {",
		"\tNotification?: {",
		"\t\tnotify?: (Options: unknown) => void;",
		"\t\tinner?: string;",
		"\t};",
		"\tQuickInputService?: CelServicesProbe[\"QuickInput\"];",
		"\treadonly File?: Record<string, unknown>;",
		"}",
		"",
		"interface Other {",
		"\tOtherKey?: string;",
		"}",
	].join("\n");

	assert.deepEqual(ParseBagDeclaration(Text).keys, [
		"Notification",
		"QuickInputService",
	]);
});

test("ParseAccessorBagKeys skips nested literals, strings and comments", () => {
	const Text = [
		"globalThis.__CEL_SERVICES__ = {",
		"\tActivity: Resolve(InstantiationService, IActivityService),",
		"\t// Commented: NotAKey,",
		"\tApplyTestCoverage: (Run, TaskID) => {",
		"\t\tconst Nested = { Inner: 1 };",
		"\t\treturn `${Nested.Inner}`;",
		"\t},",
		"\tFile: (() => { return null; })(),",
		"\tQuickInput,",
		"};",
	].join("\n");

	assert.deepEqual(ParseAccessorBagKeys(Text).sort(), [
		"Activity",
		"ApplyTestCoverage",
		"File",
		"QuickInput",
	]);
});

test("ParseAccessorResolves lists distinct Resolve() decorators", () => {
	const Text =
		"Resolve(InstantiationService, IFileService); Resolve( InstantiationService, IFileService ); Resolve(InstantiationService, IProductService,);";

	assert.deepEqual(ParseAccessorResolves(Text), [
		"IFileService",
		"IProductService",
	]);
});

test("DisabledImpact reports services left without registrant and outside consumers", () => {
	const Graph = {
		Registrations: [
			{
				kind: "registerSingleton",
				service: "workbenchIssueService",
				registrant: "vs/workbench/contrib/issue/browser/issue.contribution.ts",
			},
			{
				kind: "registerSingleton",
				service: "sharedService",
				registrant: "vs/workbench/contrib/issue/browser/issue.contribution.ts",
			},
			{
				kind: "registerSingleton",
				service: "sharedService",
				registrant: "vs/workbench/services/shared.ts",
			},
			{
				kind: "registerSingleton",
				service: "localOnlyService",
				registrant: "vs/workbench/contrib/update/browser/update.contribution.ts",
			},
		],
		RegistrantsById: new Map([
			[
				"workbenchIssueService",
				[
					{
						registrant:
							"vs/workbench/contrib/issue/browser/issue.contribution.ts",
					},
				],
			],
			[
				"sharedService",
				[
					{
						registrant:
							"vs/workbench/contrib/issue/browser/issue.contribution.ts",
					},
					{ registrant: "vs/workbench/services/shared.ts" },
				],
			],
			[
				"localOnlyService",
				[
					{
						registrant:
							"vs/workbench/contrib/update/browser/update.contribution.ts",
					},
				],
			],
		]),
		Consumers: [
			{
				Service: "workbenchIssueService@vs/workbench/contrib/issue/common/issue.ts",
				Module: "vs/workbench/contrib/extensions/browser/extensionsActions.ts",
			},
			{
				Service: "workbenchIssueService@vs/workbench/contrib/issue/common/issue.ts",
				Module: "vs/workbench/contrib/issue/browser/issue.contribution.ts",
			},
			{
				Service: "localOnlyService@vs/workbench/contrib/update/browser/update.ts",
				Module: "vs/workbench/contrib/update/browser/update.contribution.ts",
			},
		],
	};

	const Impact = DisabledImpact(Graph, [
		"workbench/contrib/issue/browser/issue.contribution.js",
		"workbench/contrib/update/browser/update.contribution.js",
	]);

	assert.deepEqual(Impact, [
		{
			service: "workbenchIssueService",
			registrants: [
				"vs/workbench/contrib/issue/browser/issue.contribution.ts",
			],
			consumersOutside: [
				"vs/workbench/contrib/extensions/browser/extensionsActions.ts",
			],
		},
	]);
});

test("ParseStateConsumers keeps nested generic state types whole", () => {
	const Text = [
		"fn a(state: State<'_, Arc<ApplicationState>>) {}",
		"fn b(port: State<'_, DNSPort>) {}",
		"fn c(state: State<Foo>) {}",
		"let value = app.state::<Bar>();",
	].join("\n");

	assert.deepEqual(ParseStateConsumers(Text), [
		"Arc<ApplicationState>",
		"DNSPort",
		"Foo",
		"Bar",
	]);
});

test("ParseManageCalls keeps nested call arguments whole", () => {
	const Text = [
		"app.manage(service_registry);",
		"app_handle.manage(Reporter::Clone::Fn(&ReporterState::Fn(runtime)));",
		"Builder.manage(Prepared.AppStateArc.clone())",
		"app.manage(DNSPort::Struct(0));",
	].join("\n");

	assert.deepEqual(ParseManageCalls(Text), [
		"service_registry",
		"Reporter::Clone::Fn(&ReporterState::Fn(runtime))",
		"Prepared.AppStateArc.clone()",
		"DNSPort::Struct(0)",
	]);
});

test("StripRustComments hides documented State types", () => {
	const Text = [
		"//! - `State<'_, GhostState>` is documented only.",
		"/* State<'_, OtherGhost> */",
		"fn real(state: State<'_, RealState>) {}",
	].join("\n");

	assert.deepEqual(ParseStateConsumers(StripRustComments(Text)), [
		"RealState",
	]);
});

test("MountainManagedStates entries are complete", () => {
	for (const State of MountainManagedStates) {
		assert.ok(State.type.length > 0);
		assert.ok(State.expression.length > 0);
		assert.match(State.site, /\.rs$/);
	}
});

test("MatchingBrace respects strings and comments", () => {
	const Text = 'call("a)b", /* ) */ nested(1), `x)${1}`)';

	assert.equal(MatchingBrace(Text, Text.indexOf("("), "(", ")"), Text.length - 1);
});
