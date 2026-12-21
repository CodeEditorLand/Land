//! # Hosted::Test::TS: structured TypeScript emitter nodes
//!
//! ## Contract
//!
//! - `TS::TypeAlias(<Name>, <Type>)` MUST render `type <Name> = <Type>;`.
//! - `TS::Field(<Name>, <Type>, <Readonly>)` MUST prefix `readonly ` only when
//!   `<Readonly>` is true and end with `;`.
//! - `TS::Method(<Signature>, <Body>)` MUST render a bare declaration when the
//!   body is `None` and append a tab-indented block when `Some`.
//! - `TS::Interface(<Name>, <Members>)` MUST wrap tab-indented members in
//!   `interface <Name> { ... }`.
//! - `TS::Declare(<Kind>, <Item>)` MUST render `declare <Kind> <Item>;`.
//! - `TS::Call(<Receiver>, <Method>, <Args>, <Return>)` MUST prefix `return `
//!   only when `<Return>` is true and render `<Receiver>.<Method>(<Args>);`.
//! - `TS::Call_Function(<Name>, <Args>, <Return>)` MUST prefix `return ` only
//!   when `<Return>` is true and render `<Name>(<Args>);`.
//! - `TS::Block(<Items>)` MUST wrap tab-indented items in braces, rendering
//!   `{}` for an empty list.
//! - `TS::Object(<Members>)` MUST join members with commas; `TS::Const` MUST
//!   render `const <Name>: <Type> = <Object>;` and omit the type when `None`.
//! - `TS::Return(<Value>)` MUST render `return <Value>;`.
//! - `TS::InlineArray(<Items>)` MUST join items with `, ` inside `[...]`.
//! - `TS::Document(<Blocks>)` MUST drop empty blocks and join the rest with
//!   blank lines, ending with one newline.
//! - `TS::Function`/`Function_Lines`/`Signature`/`Arrow` MUST compose
//!   declarations from parameter and return nodes; `Member`, `Index`, `Binary`,
//!   `Unary`, `Ternary`, `Template`, `As` and `Const_Satisfies` MUST compose
//!   expressions without raw blocks.
//!
//! ## Limits
//!
//! - Covers only the emitter node kinds and sample signatures listed; it does
//!   not validate TypeScript syntax.
//! - No file I/O is performed.
//!
//! Because: generated TypeScript must be stable text, so exact indentation and
//! separators are asserted.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::TS;

#[test]
fn TS_Renders_Declarations_And_Interfaces() {
	assert_eq!(
		TS::TypeAlias("LanguageFeatureRegistry<T>", "unknown"),
		"type LanguageFeatureRegistry<T> = unknown;"
	);

	assert_eq!(
		TS::Field(
			"hoverProvider",
			"LanguageFeatureRegistry<HoverProvider>",
			true
		),
		"readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;"
	);

	assert_eq!(
		TS::Field(
			"hoverProvider",
			"LanguageFeatureRegistry<HoverProvider>",
			false
		),
		"hoverProvider: LanguageFeatureRegistry<HoverProvider>;"
	);

	assert_eq!(
		TS::Method("setNotebookTypeResolver(): void", None),
		"setNotebookTypeResolver(): void;"
	);

	let Interface = TS::Interface(
		"ILanguageFeaturesService",
		&[
			TS::Field(
				"hoverProvider",
				"LanguageFeatureRegistry<HoverProvider>",
				true,
			),
			TS::Method("setNotebookTypeResolver(): void", None),
		],
	);

	assert_eq!(
		Interface,
		concat!(
			"interface ILanguageFeaturesService {\n",
			"\treadonly hoverProvider: \
			 LanguageFeatureRegistry<HoverProvider>;\n",
			"\tsetNotebookTypeResolver(): void;\n",
			"}"
		)
	);

	assert_eq!(TS::Declare("const", "vscode:any"), "declare const vscode:any;");

	assert_eq!(
		TS::Declare("function", "checkSelector(selector: any):any"),
		"declare function checkSelector(selector: any):any;"
	);
}

#[test]
fn TS_Renders_Objects_Calls_And_Blocks() {
	assert_eq!(
		TS::Call("extHostLanguageFeatures", "registerHoverProvider", "", false),
		"extHostLanguageFeatures.registerHoverProvider();"
	);

	assert_eq!(
		TS::Call("extHostLanguageFeatures", "registerHoverProvider", "", true),
		"return extHostLanguageFeatures.registerHoverProvider();"
	);

	assert_eq!(
		TS::Call_Function("__WaterSyntheticDispose", "Controller", false),
		"__WaterSyntheticDispose(Controller);"
	);

	assert_eq!(
		TS::Call_Function("__WaterSyntheticDispose", "Controller", true),
		"return __WaterSyntheticDispose(Controller);"
	);

	assert_eq!(TS::Return("undefined"), "return undefined;");

	let Body = TS::Block(&[TS::Call(
		"extHostLanguageFeatures",
		"registerHoverProvider",
		"",
		true,
	)]);

	assert_eq!(
		Body,
		concat!(
			"{\n",
			"\treturn extHostLanguageFeatures.registerHoverProvider();\n",
			"}"
		)
	);

	let Method = TS::Method(
		"registerHoverProvider(selector: vscode.DocumentSelector): \
		 vscode.Disposable",
		Some(&Body),
	);

	let Object = TS::Object(&[Method]);

	let Declared =
		TS::Const("languages", Some("typeof vscode.languages"), &Object);

	assert_eq!(
		Declared,
		concat!(
			"const languages: typeof vscode.languages = {\n",
			"\tregisterHoverProvider(selector: vscode.DocumentSelector): ",
			"vscode.Disposable {\n",
			"\t\treturn extHostLanguageFeatures.registerHoverProvider();\n",
			"\t},\n",
			"};"
		)
	);

	assert_eq!(TS::Block(&[]), "{}");
}

#[test]
fn TS_Renders_Inline_Array() {
	assert_eq!(TS::InlineArray(&[]), "[]");

	assert_eq!(
		TS::InlineArray(&[
			TS::Quote("$createSession"),
			TS::Quote("$getSessions"),
		]),
		r#"["$createSession", "$getSessions"]"#
	);
}

#[test]
fn TS_Renders_Documents_Functions_And_Expressions() {
	assert_eq!(
		TS::Document(&[
			TS::Comment("Header"),
			TS::Blank(),
			TS::Export(&TS::TypeAlias("Kind", "\"Dev\" | \"Build\"")),
		]),
		"// Header\n\nexport type Kind = \"Dev\" | \"Build\";\n"
	);

	assert_eq!(
		TS::Function(
			"Find",
			&[TS::Param("ID", "string")],
			Some("boolean"),
			&TS::Block(&[TS::Return(&TS::Binary(
				&TS::Member("Row", "ID"),
				"===",
				"ID"
			))]),
		),
		"function Find(ID: string): boolean {\n	return Row.ID === ID;\n}"
	);

	assert_eq!(
		TS::Function_Lines(
			"Resolve",
			&[TS::Param("Env", "Readonly<Record<string, string | undefined>>")],
			Some("Record<string, string>"),
			"{}",
		),
		"function Resolve(\n	Env: Readonly<Record<string, string | undefined>>,\n): Record<string, string> {}"
	);

	assert_eq!(
		TS::Arrow(
			Some("T extends string"),
			&[TS::Param("Value", "T")],
			Some("T"),
			"Value",
		),
		"<T extends string>(Value: T): T => Value"
	);

	assert_eq!(
		TS::Template(
			&["", "-", ""],
			&[TS::Quote("PRODUCTION"), TS::Member("Row", "ID")],
		),
		"`${\"PRODUCTION\"}-${Row.ID}`"
	);

	assert_eq!(
		TS::Call_Function_Lines(
			"JSON.stringify",
			&[TS::Binary("Value", "??", &TS::Member("Row", "Default"))]
		),
		"JSON.stringify(\n	Value ?? Row.Default,\n)"
	);

	assert_eq!(
		TS::Const_Satisfies(
			&TS::Array(&[TS::InlineObject(&[TS::Property(
				"ID",
				&TS::Quote("a")
			)])]),
			"readonly Row[]"
		),
		"[\n	{ ID: \"a\" },\n] as const satisfies readonly Row[]"
	);

	assert_eq!(TS::Bool(true), "true");

	assert_eq!(TS::Number(3), "3");

	assert_eq!(TS::Null(), "null");

	assert_eq!(TS::Undefined(), "undefined");

	assert_eq!(
		TS::Export_From("./Module.js"),
		"export * from \"./Module.js\";"
	);
}
