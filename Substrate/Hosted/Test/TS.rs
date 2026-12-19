//! # Hosted::Test::TS: structured TypeScript emitter nodes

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
