//! # Syntactic::Test::Library::TypeScript::typed_module_extensions_render_and_refuse: typed docs, generics, readonly members, methods, object annotations, import specifiers, re-exports, arrow and ambient sections render through OXC and malformed rows are refused

#[test]
fn Typed_Declarations_Docs_Generics_Readonly_Methods_And_Exports_Render() {
	use Syntactic::TypeScript::{Emit, Model};

	let Named = |Text: &str| {
		Model::Type::TypeScriptModelEnum::Named(Text.to_string())
	};

	let Literal = |Text: &str| {
		Model::Type::TypeScriptModelEnum::Literal(Text.to_string())
	};

	let Object = Model::Type::TypeScriptModelEnum::Object(vec![
		Model::Type::Type_Property {
			Name: String::from("A"),
			Type: Literal("A"),
			Readonly: true,
			Optional: false,
		},
		Model::Type::Type_Property {
			Name: String::from("All"),
			Type: Model::Type::TypeScriptModelEnum::ReadonlyArray(Box::new(
				Named("Status"),
			)),
			Readonly: true,
			Optional: false,
		},
	]);

	let Sections = vec![
		Emit::Section::Text("/** Module header. */\n\n"),
		Emit::Section::Import_Specifiers(
			"../Container.js",
			false,
			&[
				("RelationMarker", None, false),
				("Link", None, true),
				("RelationMarker", Some("RelationMarkerType"), true),
			],
		),
		Emit::Section::Type_Alias_Typed(
			"Box",
			true,
			Model::Type::TypeScriptModelEnum::Generic(
				String::from("Container"),
				vec![Named("Subject")],
			),
			Some("/** Generic box. */"),
			vec![Emit::Section::Type_Param(
				"Subject",
				Some(Named("Kind")),
				Some(Named("Kind")),
			)],
		),
		Emit::Section::Interface_Typed(
			"Shape",
			true,
			&["Kind"],
			vec![
				Emit::Section::Property(
					"Body",
					Named("Source"),
					false,
					true,
					Some("/** Body row. */"),
				),
				Emit::Section::Property(
					"OptionalSlot",
					Named("string"),
					true,
					true,
					None,
				),
				Emit::Section::Method_Member(
					"Resolve",
					&[("ID", Named("string"))],
					Model::Type::TypeScriptModelEnum::Union(vec![
						Named("Source"),
						Named("undefined"),
					]),
					Some("/** Resolve one row. */"),
				),
			],
			Some("/** Shape row. */"),
			Vec::new(),
		),
		Emit::Section::Const_Typed(
			"Status",
			true,
			Some("/** Status labels. */"),
			Some(Object),
			Model::Value::ModelValueEnum::Object_Spaced(vec![
				(
					String::from("A"),
					Model::Value::ModelValueEnum::String(String::from("A")),
				),
				(
					String::from("All"),
					Model::Value::ModelValueEnum::Array(vec![
						Model::Value::ModelValueEnum::String(String::from("A")),
					]),
				),
			]),
		)
		.expect("typed const annotation renders"),
		Emit::Section::Export_Types(&["LinkFields"], None),
		Emit::Section::Export_All("./Other.js"),
		Emit::Section::Ambient("Brand", false, None, Named("unique symbol")),
		Emit::Section::Arrow_Const(
			"Profile",
			true,
			Some("/** Profile. */"),
			Named("Shape"),
			Model::Value::ModelValueEnum::Object_Spaced(vec![(
				String::from("A"),
				Model::Value::ModelValueEnum::Reference(String::from("AValue")),
			)]),
		),
	];

	let Text = Emit::Module::Fn(Sections).expect("typed module renders");

	assert!(
		Text.contains(
			"import { RelationMarker, type Link, type RelationMarker as RelationMarkerType } from \"../Container.js\";"
		),
		"{Text}"
	);

	assert!(Text.contains("/** Generic box. */"), "{Text}");

	assert!(Text.contains("export type Box"), "{Text}");

	assert!(Text.contains("Subject extends Kind = Kind"), "{Text}");

	assert!(Text.contains("= Container<Subject>;"), "{Text}");

	assert!(Text.contains("/** Shape row. */"), "{Text}");

	assert!(Text.contains("export interface Shape extends Kind"), "{Text}");

	assert!(Text.contains("/** Body row. */"), "{Text}");

	assert!(Text.contains("readonly Body: Source;"), "{Text}");

	assert!(Text.contains("readonly OptionalSlot?: string;"), "{Text}");

	assert!(Text.contains("/** Resolve one row. */"), "{Text}");

	assert!(Text.contains("Resolve(ID: string): Source | undefined;"), "{Text}");

	assert!(Text.contains("/** Status labels. */"), "{Text}");

	assert!(Text.contains("export const Status:"), "{Text}");

	assert!(Text.contains("readonly A: \"A\""), "{Text}");

	assert!(Text.contains("readonly All: readonly Status[]"), "{Text}");

	assert!(Text.contains("export type { LinkFields };"), "{Text}");

	assert!(Text.contains("export * from \"./Other.js\";"), "{Text}");

	assert!(Text.contains("declare const Brand: unique symbol;"), "{Text}");

	assert!(Text.contains("/** Profile. */"), "{Text}");

	assert!(Text.contains("export const Profile = (): Shape =>"), "{Text}");

	assert!(Text.contains("A: AValue"), "{Text}");
}

#[test]
fn Typed_Declarations_Refuse_Duplicate_And_Malformed_Rows() {
	use Syntactic::TypeScript::{Emit, Model};

	let Named = |Text: &str| {
		Model::Type::TypeScriptModelEnum::Named(Text.to_string())
	};

	let Duplicate_Members = Emit::Module::Fn(vec![Emit::Section::Interface(
		"Row",
		true,
		&[],
		vec![
			Emit::Section::Member("A", Named("string"), false),
			Emit::Section::Member("A", Named("number"), false),
		],
	)]);

	assert!(
		Duplicate_Members.is_err(),
		"duplicate interface members are refused"
	);

	let Invalid_Type = Emit::Module::Fn(vec![Emit::Section::Type_Alias(
		"Bad",
		true,
		Named("not a type !!!"),
	)]);

	assert!(
		Invalid_Type.is_err(),
		"invalid authored type text is refused by OXC"
	);

	let Duplicate_Ambient = Emit::Module::Fn(vec![
		Emit::Section::Ambient("Same", false, None, Named("unique symbol")),
		Emit::Section::Type_Alias("Same", true, Named("string")),
	]);

	assert!(
		Duplicate_Ambient.is_err(),
		"duplicate ambient/alias declaration names are refused"
	);

	let Empty_Member = Emit::Module::Fn(vec![Emit::Section::Interface(
		"Row",
		true,
		&[],
		vec![Emit::Section::Member("", Named("string"), false)],
	)]);

	assert!(
		Empty_Member.is_err(),
		"an interface member without a name is refused"
	);

	let Empty_Specifier = Model::Module::Body {
		Sections: vec![Emit::Section::Import_Specifiers(
			"./x.js",
			false,
			&[("", None, false)],
		)],
	};

	assert!(
		Model::Module::Validate_Module_Row(&Empty_Specifier).is_err(),
		"an import specifier without a name is refused"
	);

	let Empty_Export = Model::Module::Body {
		Sections: vec![Emit::Section::Export_Types(&[], None)],
	};

	assert!(
		Model::Module::Validate_Module_Row(&Empty_Export).is_err(),
		"a type re-export without names is refused"
	);
}
