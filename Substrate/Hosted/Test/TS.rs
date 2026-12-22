//! # Hosted::Test::TS: structured TypeScript emitter nodes
//!
//! ## Contract
//!
//! - `TS::TypeAlias::Fn(<Name>, <Type>)` MUST render `type <Name> = <Type>;`.
//! - `TS::Field::Fn(<Name>, <Type>, <Readonly>)` MUST prefix `readonly ` only
//!   when `<Readonly>` is true and end with `;`.
//! - `TS::Method::Fn(<Signature>, <Body>)` MUST render a bare declaration when
//!   the body is `None` and append a tab-indented block when `Some`.
//! - `TS::Interface::Fn(<Name>, <Members>)` MUST wrap tab-indented members in
//!   `interface <Name> { ... }`.
//! - `TS::Declare::Fn(<Kind>, <Item>)` MUST render `declare <Kind> <Item>;`.
//! - `TS::Call::Fn(<Receiver>, <Method>, <Args>, <Return>)` MUST prefix `return
//!   ` only when `<Return>` is true and render `<Receiver>.<Method>(<Args>);`.
//! - `TS::Call_Function::Fn(<Name>, <Args>, <Return>)` MUST prefix `return `
//!   only when `<Return>` is true and render `<Name>(<Args>);`.
//! - `TS::Block::Fn(<Items>)` MUST wrap tab-indented items in braces, rendering
//!   `{}` for an empty list.
//! - `TS::Object::Fn(<Members>)` MUST join members with commas; `TS::Const`
//!   MUST render `const <Name>: <Type> = <Object>;` and omit the type when
//!   `None`.
//! - `TS::Return::Fn(<Value>)` MUST render `return <Value>;`.
//! - `TS::InlineArray::Fn(<Items>)` MUST join items with `, ` inside `[...]`.
//! - `TS::Document::Fn(<Blocks>)` MUST drop empty blocks and join the rest with
//!   blank lines, ending with one newline.
//! - `TS::Function::Fn`/`TS::Function_Lines::Fn`/`TS::Signature::Fn`/
//!   `TS::Arrow::Fn` MUST compose declarations from parameter and return nodes;
//!   `Member`, `Index`, `Binary`, `Unary`, `Ternary`, `Template`, `As` and
//!   `Const_Satisfies` MUST compose expressions without raw blocks.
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
		TS::TypeAlias::Fn("LanguageFeatureRegistry<T>", "unknown"),
		"type LanguageFeatureRegistry<T> = unknown;"
	);

	assert_eq!(
		TS::Field::Fn(
			"hoverProvider",
			"LanguageFeatureRegistry<HoverProvider>",
			true
		),
		"readonly hoverProvider: LanguageFeatureRegistry<HoverProvider>;"
	);

	assert_eq!(
		TS::Field::Fn(
			"hoverProvider",
			"LanguageFeatureRegistry<HoverProvider>",
			false
		),
		"hoverProvider: LanguageFeatureRegistry<HoverProvider>;"
	);

	assert_eq!(
		TS::Method::Fn("setNotebookTypeResolver(): void", None),
		"setNotebookTypeResolver(): void;"
	);

	let Interface = TS::Interface::Fn(
		"ILanguageFeaturesService",
		&[
			TS::Field::Fn(
				"hoverProvider",
				"LanguageFeatureRegistry<HoverProvider>",
				true,
			),
			TS::Method::Fn("setNotebookTypeResolver(): void", None),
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

	assert_eq!(
		TS::Declare::Fn("const", "vscode:any"),
		"declare const vscode:any;"
	);

	assert_eq!(
		TS::Declare::Fn("function", "checkSelector(selector: any):any"),
		"declare function checkSelector(selector: any):any;"
	);
}

#[test]
fn TS_Renders_Objects_Calls_And_Blocks() {
	assert_eq!(
		TS::Call::Fn(
			"extHostLanguageFeatures",
			"registerHoverProvider",
			"",
			false
		),
		"extHostLanguageFeatures.registerHoverProvider();"
	);

	assert_eq!(
		TS::Call::Fn(
			"extHostLanguageFeatures",
			"registerHoverProvider",
			"",
			true
		),
		"return extHostLanguageFeatures.registerHoverProvider();"
	);

	assert_eq!(
		TS::Call_Function::Fn("__WaterSyntheticDispose", "Controller", false),
		"__WaterSyntheticDispose(Controller);"
	);

	assert_eq!(
		TS::Call_Function::Fn("__WaterSyntheticDispose", "Controller", true),
		"return __WaterSyntheticDispose(Controller);"
	);

	assert_eq!(TS::Return::Fn("undefined"), "return undefined;");

	let Body = TS::Block::Fn(&[TS::Call::Fn(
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

	let Method = TS::Method::Fn(
		"registerHoverProvider(selector: vscode.DocumentSelector): \
		 vscode.Disposable",
		Some(&Body),
	);

	let Object = TS::Object::Fn(&[Method]);

	let Declared =
		TS::Const::Fn("languages", Some("typeof vscode.languages"), &Object);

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

	assert_eq!(TS::Block::Fn(&[]), "{}");
}

#[test]
fn TS_Renders_Inline_Array() {
	assert_eq!(TS::InlineArray::Fn(&[]), "[]");

	assert_eq!(
		TS::InlineArray::Fn(&[
			TS::Quote::Fn("$createSession"),
			TS::Quote::Fn("$getSessions"),
		]),
		r#"["$createSession", "$getSessions"]"#
	);
}

#[test]
fn TS_Renders_Documents_Functions_And_Expressions() {
	assert_eq!(
		TS::Document::Fn(&[
			TS::Comment::Fn("Header"),
			TS::Blank::Fn(),
			TS::Export::Fn(&TS::TypeAlias::Fn("Kind", "\"Dev\" | \"Build\"")),
		]),
		"// Header\n\nexport type Kind = \"Dev\" | \"Build\";\n"
	);

	assert_eq!(
		TS::Function::Fn(
			"Find",
			&[TS::Param::Fn("ID", "string")],
			Some("boolean"),
			&TS::Block::Fn(&[TS::Return::Fn(&TS::Binary::Fn(
				&TS::Member::Fn("Row", "ID"),
				"===",
				"ID"
			))]),
		),
		"function Find(ID: string): boolean {\n	return Row.ID === ID;\n}"
	);

	assert_eq!(
		TS::Function_Lines::Fn(
			"Resolve",
			&[TS::Param::Fn(
				"Env",
				"Readonly<Record<string, string | undefined>>"
			)],
			Some("Record<string, string>"),
			"{}",
		),
		"function Resolve(\n	Env: Readonly<Record<string, string | undefined>>,\n): Record<string, string> {}"
	);

	assert_eq!(
		TS::Arrow::Fn(
			Some("T extends string"),
			&[TS::Param::Fn("Value", "T")],
			Some("T"),
			"Value",
		),
		"<T extends string>(Value: T): T => Value"
	);

	assert_eq!(
		TS::Template::Fn(
			&["", "-", ""],
			&[TS::Quote::Fn("PRODUCTION"), TS::Member::Fn("Row", "ID")],
		),
		"`${\"PRODUCTION\"}-${Row.ID}`"
	);

	assert_eq!(
		TS::Call_Function_Lines::Fn(
			"JSON.stringify",
			&[TS::Binary::Fn("Value", "??", &TS::Member::Fn("Row", "Default"))]
		),
		"JSON.stringify(\n	Value ?? Row.Default,\n)"
	);

	assert_eq!(
		TS::Const_Satisfies::Fn(
			&TS::Array::Fn(&[TS::InlineObject::Fn(&[TS::Property::Fn(
				"ID",
				&TS::Quote::Fn("a")
			)])]),
			"readonly Row[]"
		),
		"[\n	{ ID: \"a\" },\n] as const satisfies readonly Row[]"
	);

	assert_eq!(TS::Bool::Fn(true), "true");

	assert_eq!(TS::Number::Fn(3), "3");

	assert_eq!(TS::Null::Fn(), "null");

	assert_eq!(TS::Undefined::Fn(), "undefined");

	assert_eq!(
		TS::Export_From::Fn("./Module.js"),
		"export * from \"./Module.js\";"
	);
}
