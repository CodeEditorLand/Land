//! # Reactor::Test::Round::Codec_Derives_Shapes_And_Validates: type shapes, validation and errors
//!
//! ## Contract
//!
//! - `Shape::Parse` MUST recognize primitives, literals, arrays, tuples,
//!   unions, intersections, object literals (optional, nested, quoted and
//!   record fields), function types, `Thenable`/`Promise`, named references and
//!   `readonly` modifiers, and MUST NOT panic on malformed or deeply nested
//!   text.
//! - `Shape::Validate` MUST accept valid JSON for each shape, reject invalid
//!   JSON with a structured `CodecError` carrying the failing path, and allow
//!   unknown extra object fields while enforcing required fields and records.
//! - `Any`, `Unknown`, `Function`, `Thenable`, `Promise`, `Disposable` and
//!   `UnknownNamed` are metadata-only and accept any JSON value.
//! - `Shape::Describe` MUST be stable and round-trip through `Shape::Parse`.
//!
//! ## Limits
//!
//! - Substrate-level tests only: no Mountain facts, no schema descriptors and
//!   no runtime execution.

use Reactor::Codec::{CodecError, MAX_DEPTH, Shape};

use serde_json::{Value, json};

/// Shorthand for an `UnknownNamed` shape.
fn Named(Name:&str) -> Shape { Shape::UnknownNamed(Name.to_string()) }

/// Shorthand for a numeric literal shape.
fn Num(Text:&str) -> Shape { Shape::LiteralNumber(Text.to_string()) }

/// Shorthand for an object shape from `(name, shape, optional)` triples.
fn Obj(Fields:Vec<(&str, Shape, bool)>) -> Shape {

	Shape::Object(
		Fields
			.into_iter()
			.map(|(Name, Shape, Optional)| (Name.to_string(), Shape, Optional))
			.collect(),
	)
}

/// Shorthand for a string path.
fn Path(Segments:&[&str]) -> Vec<String> {

	Segments.iter().map(|Segment| Segment.to_string()).collect()
}

/// Parse `Text`, describe it, re-parse the description and require equality.
fn Round_Trip(Text:&str) -> Shape {

	let Parsed = Shape::Parse(Text);

	let Described = Parsed.Describe();

	assert_eq!(
		Shape::Parse(&Described),

		Parsed,

		"round trip failed for {Text:?} -> {Described:?}"
	);

	assert_eq!(Parsed.to_string(), Described);

	Parsed
}

/// Validate and expect a structured error.
fn Expect_Err(Shape:&Shape, Value:&Value) -> CodecError {

	Shape.Validate(Value).expect_err("expected validation to fail")
}

#[test]
fn Parse_Primitives_Literals_And_Modifiers() {

	assert_eq!(Shape::Parse("any"), Shape::Any);

	assert_eq!(Shape::Parse("unknown"), Shape::Unknown);

	assert_eq!(Shape::Parse("never"), Shape::Never);

	assert_eq!(Shape::Parse("null"), Shape::Null);

	assert_eq!(Shape::Parse("undefined"), Shape::Undefined);

	assert_eq!(Shape::Parse("void"), Shape::Void);

	assert_eq!(Shape::Parse("boolean"), Shape::Boolean);

	assert_eq!(Shape::Parse("number"), Shape::Number);

	assert_eq!(Shape::Parse("string"), Shape::String);

	// Surrounding whitespace is ignored; primitives are case-sensitive.
	assert_eq!(Shape::Parse("  number  "), Shape::Number);

	assert_eq!(Shape::Parse("String"), Named("String"));

	assert_eq!(Shape::Parse("Boolean"), Named("Boolean"));

	// String literals decode escapes and accept both quote styles.
	assert_eq!(
		Shape::Parse("\"file\""),

		Shape::LiteralString("file".to_string())
	);

	assert_eq!(
		Shape::Parse("'directory'"),

		Shape::LiteralString("directory".to_string())
	);

	assert_eq!(
		Shape::Parse("\"a\\\"b\\\\c\\n\""),

		Shape::LiteralString("a\"b\\c\n".to_string())
	);

	// Numeric and boolean literals.
	assert_eq!(Shape::Parse("42"), Num("42"));

	assert_eq!(Shape::Parse("-1"), Num("-1"));

	assert_eq!(Shape::Parse("1.5"), Num("1.5"));

	assert_eq!(Shape::Parse("1e3"), Num("1e3"));

	assert_eq!(Shape::Parse("true"), Shape::LiteralBoolean(true));

	assert_eq!(Shape::Parse("false"), Shape::LiteralBoolean(false));

	// `readonly` is a modifier on arrays and tuples.
	assert_eq!(
		Shape::Parse("readonly string[]"),

		Shape::Array(Box::new(Shape::String))
	);

	assert_eq!(
		Shape::Parse("readonly Breakpoint[]"),

		Shape::Array(Box::new(Named("Breakpoint")))
	);

	assert_eq!(
		Shape::Parse("readonly [string, number]"),

		Shape::Tuple(vec![Shape::String, Shape::Number])
	);

	// `From_Type` is the documented alias for `Parse`.
	assert_eq!(Shape::From_Type("string"), Shape::String);

	// Lowercase `bool` is not a TypeScript primitive and stays a named ref.
	assert_eq!(Shape::Parse("bool"), Named("bool"));
}

#[test]
fn Parse_Arrays_Tuples_And_Generics() {

	assert_eq!(Shape::Parse("string[]"), Shape::Array(Box::new(Shape::String)));

	assert_eq!(
		Shape::Parse("string[][]"),

		Shape::Array(Box::new(Shape::Array(Box::new(Shape::String))))
	);

	assert_eq!(
		Shape::Parse("(string | number)[]"),

		Shape::Array(Box::new(Shape::Union(vec![
			Shape::String,

			Shape::Number
		])))
	);

	assert_eq!(
		Shape::Parse("Array<string | number | boolean>"),

		Shape::Array(Box::new(Shape::Union(vec![
			Shape::String,

			Shape::Number,

			Shape::Boolean,
		])))
	);

	assert_eq!(
		Shape::Parse("ReadonlyArray<Uri>"),

		Shape::Array(Box::new(Named("Uri")))
	);

	assert_eq!(
		Shape::Parse("Promise<void>"),

		Shape::Promise(Box::new(Shape::Void))
	);

	assert_eq!(
		Shape::Parse(
			"Thenable<readonly AuthenticationSessionAccountInformation[]>"
		),

		Shape::Thenable(Box::new(Shape::Array(Box::new(Named(
			"AuthenticationSessionAccountInformation"
		)))))
	);

	assert_eq!(
		Shape::Parse("Thenable<string | undefined>"),

		Shape::Thenable(Box::new(Shape::Union(vec![
			Shape::String,

			Shape::Undefined,
		])))
	);

	assert_eq!(
		Shape::Parse("Record<string, number>"),

		Shape::Record(Box::new(Shape::Number))
	);

	assert_eq!(
		Shape::Parse("Record<string, Array<Uri>>"),

		Shape::Record(Box::new(Shape::Array(Box::new(Named("Uri")))))
	);

	// Utility wrappers and foreign generics stay permissive named shapes.
	for Text in [
		"Partial<Options>",

		"Required<Options>",

		"Readonly<Options>",

		"Pick<Options, \"a\" | \"b\">",

		"Omit<Options, \"a\">",

		"Map<string, Array<number>>",

		"Set<Uri>",

		"Event<Uri>",

		"Exclude<string | number, string>",
	] {
		let Parsed = Shape::Parse(Text);

		assert_eq!(Parsed, Named(Text), "type: {Text:?}");

		assert!(Parsed.Accepts_JSON(&json!(null)));

		assert!(Parsed.Accepts_JSON(&json!({"any": [1, 2, 3]})));
	}

	// Empty and labeled tuples.
	assert_eq!(Shape::Parse("[]"), Shape::Tuple(Vec::new()));

	assert_eq!(
		Shape::Parse("[string, number]"),

		Shape::Tuple(vec![Shape::String, Shape::Number])
	);

	assert_eq!(
		Shape::Parse("[name: string, fileType: 1|2|64]"),

		Shape::Tuple(vec![
			Shape::String,

			Shape::Union(vec![Num("1"), Num("2"), Num("64")]),
		])
	);

	// TypeScript tuple syntax: `[[...]]` is a one-element tuple whose element
	// is itself a tuple. (An array of tuples is `[name: string, ...][]`.)
	assert_eq!(
		Shape::Parse("[[name: string, fileType: 1|2|64]]"),

		Shape::Tuple(vec![Shape::Tuple(vec![
			Shape::String,

			Shape::Union(vec![Num("1"), Num("2"), Num("64")]),
		])])
	);

	assert_eq!(
		Shape::Parse("[name: string, fileType: 1|2|64][]"),

		Shape::Array(Box::new(Shape::Tuple(vec![
			Shape::String,

			Shape::Union(vec![Num("1"), Num("2"), Num("64")]),
		])))
	);

	// Rest or optional tuple elements have no fixed-length model.
	assert_eq!(Shape::Parse("[...string[]]"), Named("[...string[]]"));

	assert_eq!(Shape::Parse("[name?: string]"), Named("[name?: string]"));

	// Trailing commas are tolerated.
	assert_eq!(
		Shape::Parse("[string, number,]"),

		Shape::Tuple(vec![Shape::String, Shape::Number])
	);
}

#[test]
fn Parse_Unions_Intersections_And_Objects() {

	assert_eq!(
		Shape::Parse("string | undefined"),

		Shape::Union(vec![Shape::String, Shape::Undefined])
	);

	// Parenthesized union members flatten.
	assert_eq!(
		Shape::Parse("(string | number) | boolean"),

		Shape::Union(vec![Shape::String, Shape::Number, Shape::Boolean])
	);

	// Intersection binds tighter than union.
	assert_eq!(
		Shape::Parse("string | number & boolean"),

		Shape::Union(vec![
			Shape::String,

			Shape::Intersection(vec![Shape::Number, Shape::Boolean]),
		])
	);

	assert_eq!(
		Shape::Parse("A & { a: string; b?: number }"),

		Shape::Intersection(vec![
			Named("A"),

			Obj(vec![("a", Shape::String, false), ("b", Shape::Number, true),]),
		])
	);

	// Object literals: required, optional, nested, quoted keys and records.
	assert_eq!(
		Shape::Parse("{ a: string; b?: number }"),

		Obj(vec![("a", Shape::String, false), ("b", Shape::Number, true),])
	);

	assert_eq!(
		Shape::Parse("{ a: string; nested: { c: boolean; d: string[] } }"),

		Obj(vec![
			("a", Shape::String, false),

			(
				"nested",

				Obj(vec![
					("c", Shape::Boolean, false),

					("d", Shape::Array(Box::new(Shape::String)), false),
				]),

				false,
			),
		])
	);

	assert_eq!(
		Shape::Parse(
			"{ \"quoted-key\": string; 'single': number; ok: boolean }"
		),

		Obj(vec![
			("quoted-key", Shape::String, false),

			("single", Shape::Number, false),

			("ok", Shape::Boolean, false),
		])
	);

	assert_eq!(
		Shape::Parse("{ [key: string]: number }"),

		Shape::Record(Box::new(Shape::Number))
	);

	// Fields plus an index signature validate both parts.
	assert_eq!(
		Shape::Parse("{ a: string; [key: string]: unknown }"),

		Shape::Intersection(vec![
			Obj(vec![("a", Shape::String, false)]),

			Shape::Record(Box::new(Shape::Unknown)),
		])
	);

	// Method signatures become function-valued fields.
	assert_eq!(
		Shape::Parse("{ run(a: string, b?: number): boolean }"),

		Obj(vec![(
			"run",

			Shape::Function(
				vec![Shape::String, Shape::Number],

				Box::new(Shape::Boolean),
			),

			false,
		)])
	);

	// Comments are stripped; comma, semicolon and newline separate members.
	assert_eq!(
		Shape::Parse(
			"{ /** doc with , and ; */ a: string; // line comment\n b: number, c: boolean }"
		),

		Obj(vec![
			("a", Shape::String, false),

			("b", Shape::Number, false),

			("c", Shape::Boolean, false),
		])
	);

	assert_eq!(
		Shape::Parse("{ a: string\n b: number }"),

		Obj(vec![("a", Shape::String, false), ("b", Shape::Number, false),])
	);

	// A newline continuing a union does not split the member.
	assert_eq!(
		Shape::Parse("{ a: string |\n number; b: boolean }"),

		Obj(vec![
			("a", Shape::Union(vec![Shape::String, Shape::Number]), false),

			("b", Shape::Boolean, false),
		])
	);

	// The real-world intersection with a commented object member.
	assert_eq!(
		Shape::Parse(
			"AuthenticationGetSessionOptions & { /** */createIfNone: true | AuthenticationGetSessionPresentationOptions }"
		),

		Shape::Intersection(vec![
			Named("AuthenticationGetSessionOptions"),

			Obj(vec![(
				"createIfNone",

				Shape::Union(vec![
					Shape::LiteralBoolean(true),

					Named("AuthenticationGetSessionPresentationOptions"),
				]),

				false,
			)]),
		])
	);

	// Mapped types, call signatures and construct signatures stay permissive.
	for Text in [
		"{ [K in keyof T]: T[K] }",

		"{ (value: string): number }",

		"{ new (value: string): Foo }",

		"{ get value(): string }",
	] {
		assert_eq!(Shape::Parse(Text), Named(Text), "type: {Text:?}");
	}
}

#[test]
fn Parse_Functions_And_Named_References() {

	assert_eq!(
		Shape::Parse("(a: string, b?: number) => void"),

		Shape::Function(
			vec![Shape::String, Shape::Number],

			Box::new(Shape::Void),
		)
	);

	assert_eq!(
		Shape::Parse("(...args: any[]) => any"),

		Shape::Function(
			vec![Shape::Array(Box::new(Shape::Any))],

			Box::new(Shape::Any),
		)
	);

	// A function's return type includes the whole trailing union.
	assert_eq!(
		Shape::Parse("(a: string) => void | Thenable<void>"),

		Shape::Function(
			vec![Shape::String],

			Box::new(Shape::Union(vec![
				Shape::Void,

				Shape::Thenable(Box::new(Shape::Void)),
			])),
		)
	);

	assert_eq!(
		Shape::Parse(
			"(cells: NotebookCell[], notebook: NotebookDocument, controller: NotebookController) => void | Thenable<void>"
		),

		Shape::Function(
			vec![
				Shape::Array(Box::new(Named("NotebookCell"))),

				Named("NotebookDocument"),

				Named("NotebookController"),
			],

			Box::new(Shape::Union(vec![
				Shape::Void,

				Shape::Thenable(Box::new(Shape::Void)),
			])),
		)
	);

	assert_eq!(
		Shape::Parse(
			"(textEditor: TextEditor, edit: TextEditorEdit, ...args: any[]) => void"
		),

		Shape::Function(
			vec![
				Named("TextEditor"),

				Named("TextEditorEdit"),

				Shape::Array(Box::new(Shape::Any)),
			],

			Box::new(Shape::Void),
		)
	);

	// A generic function type strips its type parameter list.
	assert_eq!(
		Shape::Parse("<T>(value: T) => Promise<T>"),

		Shape::Function(
			vec![Named("T")],

			Box::new(Shape::Promise(Box::new(Named("T")))),
		)
	);

	// A function type inside a union or array stays parenthesized.
	assert_eq!(
		Shape::Parse("string | ((a: number) => void)"),

		Shape::Union(vec![
			Shape::String,

			Shape::Function(vec![Shape::Number], Box::new(Shape::Void)),
		])
	);

	assert_eq!(
		Shape::Parse("((a: string) => void)[]"),

		Shape::Array(Box::new(Shape::Function(
			vec![Shape::String],

			Box::new(Shape::Void),
		)))
	);

	// Constructor types reuse the function parameter syntax.
	assert_eq!(
		Shape::Parse("new (a: string) => Foo"),

		Shape::Function(vec![Shape::String], Box::new(Named("Foo")))
	);

	// Named references, including dotted and generic names.
	assert_eq!(Shape::Parse("Uri"), Named("Uri"));

	assert_eq!(Shape::Parse("T"), Named("T"));

	assert_eq!(Shape::Parse("Foo.Bar"), Named("Foo.Bar"));

	assert_eq!(Shape::Parse("Disposable"), Shape::Disposable);

	assert_eq!(
		Shape::Parse("Map<string, number>"),

		Named("Map<string, number>")
	);

	// Type operators and template literals stay permissive.
	for Text in [
		"keyof T",

		"typeof value",

		"`prefix-${string}`",

		"T extends U ? X : Y",

		"object",

		"symbol",

		"bigint",
	] {
		let Parsed = Shape::Parse(Text);

		assert_eq!(Parsed, Named(Text), "type: {Text:?}");

		assert!(Parsed.Accepts_JSON(&json!(123)));

		assert!(Parsed.Accepts_JSON(&json!({"any": true})));
	}
}

#[test]
fn Parse_Malformed_Input_Never_Panics() {

	for Text in [
		"",

		"   ",

		"|",

		"&",

		"||",

		"(",

		")",

		"(string",

		"string)",

		"(string) trailing",

		"(((",

		"{",

		"}",

		"{ a: string",

		"{ a: }",

		"{ : string }",

		"[",

		"]",

		"[string",

		"[string,,]",

		"Foo<",

		"Foo<Bar",

		"Foo<Bar>>",

		"Foo<Bar>)",

		"Array<>",

		"Record<string>",

		"Record<string, number, boolean>",

		"Foo<Bar, >",

		"\"unterminated",

		"'unterminated",

		"`unterminated",

		"(a: string => void",

		"(a: string) =>",

		"=>",

		"string =>",

		"123abc",

		"1.",

		"1e",

		"1e+",

		"-",

		"--1",

		"a b",

		"a..b",

		".a",

		"a.",

		"\"\"\"",

		"{ a: string; [key: string]: }",

		"{ [K in keyof T]: }",

		"[...string[]",

		"readonly",

		"keyof",

		"typeof",

		"abstract new (a: string) => Foo",

		"***",

		"???",
	] {
		let Parsed = Shape::Parse(Text);

		// Parsing never panics, and whatever shape is produced validates a
		// JSON value without panicking either.
		let _ = Parsed.Validate(&json!(null));

		let _ = Parsed.Validate(&json!({"a": [1, "x"]}));

		let _ = Parsed.Describe();

		// Describing and re-parsing never panics.
		let _ = Shape::Parse(&Parsed.Describe());
	}

	// Specific tolerant outcomes.
	assert_eq!(Shape::Parse(""), Shape::Unknown);

	assert_eq!(Shape::Parse("   "), Shape::Unknown);

	assert_eq!(Shape::Parse("|"), Shape::Unknown);

	assert_eq!(Shape::Parse("&"), Shape::Unknown);

	assert_eq!(Shape::Parse("string |"), Shape::String);

	assert_eq!(Shape::Parse("| string"), Shape::String);

	assert_eq!(Shape::Parse("string &"), Shape::String);

	// A generic with the wrong arity stays a permissive named reference.
	assert_eq!(Shape::Parse("Array<>"), Named("Array<>"));

	assert_eq!(Shape::Parse("Record<string>"), Named("Record<string>"));

	assert_eq!(Shape::Parse("Foo<Bar>>"), Shape::Unknown);

	assert_eq!(Shape::Parse("\"unterminated"), Shape::Unknown);

	assert_eq!(
		Shape::Parse("(a: string) =>"),

		Shape::Function(vec![Shape::String], Box::new(Shape::Unknown))
	);

	// Unterminated containers and malformed wrappers are permissive or unknown.
	for Text in ["{ a: string", "[string", "(a: string => void"] {
		assert_eq!(Shape::Parse(Text), Shape::Unknown, "text: {Text:?}");
	}

	// `abstract new` is not modeled and stays permissive.
	assert_eq!(Shape::Parse("abstract new (a: string) => Foo"), Shape::Unknown);
}

#[test]
fn Parse_Deep_Nesting_Is_Capped_And_Never_Panics() {

	assert_eq!(
		Shape::Parse(&format!("{}string{}", "(".repeat(500), ")".repeat(500))),

		Shape::Unknown
	);

	let Deep_Arrays = format!("string{}", "[]".repeat(300));

	let Parsed = Shape::Parse(&Deep_Arrays);

	assert_eq!(Parsed.Unknown_Count(), 1);

	// Validation of a value deeper than the cap is a structured error, not a
	// stack overflow.
	let mut Deep_Value = json!("leaf");

	for _ in 0..(MAX_DEPTH + 10) {
		Deep_Value = Value::Array(vec![Deep_Value]);
	}

	let Error = Expect_Err(&Parsed, &Deep_Value);

	assert!(Error.message.contains("depth cap"), "error: {Error}");

	// A manually built shape deeper than the cap is also rejected cleanly.
	let mut Manual = Shape::String;

	for _ in 0..(MAX_DEPTH + 10) {
		Manual = Shape::Array(Box::new(Manual));
	}

	let mut Manual_Value = json!("leaf");

	for _ in 0..(MAX_DEPTH + 10) {
		Manual_Value = Value::Array(vec![Manual_Value]);
	}

	let Error = Expect_Err(&Manual, &Manual_Value);

	assert!(Error.message.contains("depth cap"), "error: {Error}");

	// A shape at exactly the cap still validates.
	let mut At_Cap = Shape::String;

	for _ in 0..MAX_DEPTH {
		At_Cap = Shape::Array(Box::new(At_Cap));
	}

	let mut At_Cap_Value = json!("leaf");

	for _ in 0..MAX_DEPTH {
		At_Cap_Value = Value::Array(vec![At_Cap_Value]);
	}

	assert!(At_Cap.Validate(&At_Cap_Value).is_ok());

	// Deeply nested unions and tuples also stop cleanly.
	let Deep_Union =
		format!("{}string{}", "(".repeat(300), " | number)".repeat(300));

	let _ = Shape::Parse(&Deep_Union);
}

#[test]
fn Validate_Primitives_And_Literals() {

	assert!(Shape::Any.Validate(&json!(null)).is_ok());

	assert!(Shape::Any.Validate(&json!({"a": 1})).is_ok());

	assert!(Shape::Unknown.Validate(&json!([1, 2])).is_ok());

	for Value in
		[json!(null), json!(false), json!(0), json!(""), json!([]), json!({})]
	{
		assert!(Shape::Never.Validate(&Value).is_err());

		assert!(Shape::Boolean.Validate(&Value).is_ok() == Value.is_boolean());

		assert!(Shape::Number.Validate(&Value).is_ok() == Value.is_number());

		assert!(Shape::String.Validate(&Value).is_ok() == Value.is_string());

		assert!(Shape::Null.Validate(&Value).is_ok() == Value.is_null());

		// Undefined and Void both accept JSON null only.
		assert!(Shape::Undefined.Validate(&Value).is_ok() == Value.is_null());

		assert!(Shape::Void.Validate(&Value).is_ok() == Value.is_null());
	}

	assert!(Shape::Number.Validate(&json!(1)).is_ok());

	assert!(Shape::Number.Validate(&json!(1.5)).is_ok());

	assert!(Shape::Number.Validate(&json!(-2)).is_ok());

	assert_eq!(Expect_Err(&Shape::Number, &json!("1")).expected, "number");

	assert_eq!(Expect_Err(&Shape::Number, &json!("1")).actual, "\"1\"");

	assert_eq!(
		Expect_Err(&Shape::String, &json!(1)).path,

		Vec::<String>::new()
	);

	let Literal = Shape::LiteralString("file".to_string());

	assert!(Literal.Validate(&json!("file")).is_ok());

	assert_eq!(Expect_Err(&Literal, &json!("other")).expected, "\"file\"");

	assert_eq!(Expect_Err(&Literal, &json!("other")).actual, "\"other\"");

	assert!(Literal.Validate(&json!(1)).is_err());

	let Number_Literal = Num("1");

	assert!(Number_Literal.Validate(&json!(1)).is_ok());

	// Numeric comparison is by value: 1.0 equals 1.
	assert!(Number_Literal.Validate(&json!(1.0)).is_ok());

	assert!(Number_Literal.Validate(&json!(2)).is_err());

	assert!(Number_Literal.Validate(&json!("1")).is_err());

	let Bool_Literal = Shape::LiteralBoolean(true);

	assert!(Bool_Literal.Validate(&json!(true)).is_ok());

	assert!(Bool_Literal.Validate(&json!(false)).is_err());

	assert!(Bool_Literal.Validate(&json!(1)).is_err());

	// Literal unions validate each member.
	let Literal_Union = Shape::Parse("1 | 2 | 64");

	assert!(Literal_Union.Validate(&json!(1)).is_ok());

	assert!(Literal_Union.Validate(&json!(2)).is_ok());

	assert!(Literal_Union.Validate(&json!(64)).is_ok());

	assert!(Literal_Union.Validate(&json!(3)).is_err());

	assert!(Literal_Union.Validate(&json!("1")).is_err());

	let String_Union = Shape::Parse("\"file\" | 'directory'");

	assert!(String_Union.Validate(&json!("file")).is_ok());

	assert!(String_Union.Validate(&json!("directory")).is_ok());

	assert!(String_Union.Validate(&json!("other")).is_err());
}

#[test]
fn Validate_Arrays_Tuples_Unions_And_Intersections() {

	let Strings = Shape::Parse("string[]");

	assert!(Strings.Validate(&json!([])).is_ok());

	assert!(Strings.Validate(&json!(["a", "b"])).is_ok());

	let Error = Expect_Err(&Strings, &json!(["a", 1]));

	assert_eq!(Error.path, Path(&["[1]"]));

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "1");

	let Error = Expect_Err(&Strings, &json!({"a": "b"}));

	assert_eq!(Error.path, Vec::<String>::new());

	assert_eq!(Error.expected, "string[]");

	assert_eq!(Error.actual, "object");

	let Tuple = Shape::Parse("[string, number]");

	assert!(Tuple.Validate(&json!(["a", 1])).is_ok());

	let Error = Expect_Err(&Tuple, &json!(["a"]));

	assert_eq!(Error.expected, "[string, number]");

	assert_eq!(Error.actual, "array of length 1");

	assert!(Error.message.contains("tuple length mismatch"));

	assert!(
		Expect_Err(&Tuple, &json!(["a", 1, true]))
			.message
			.contains("tuple length mismatch")
	);

	let Error = Expect_Err(&Tuple, &json!(["a", "b"]));

	assert_eq!(Error.path, Path(&["[1]"]));

	assert_eq!(Error.expected, "number");

	// A labeled tuple from a command result layout.
	let Labeled = Shape::Parse("[name: string, fileType: 1|2|64]");

	assert!(Labeled.Validate(&json!(["a", 1])).is_ok());

	assert!(Labeled.Validate(&json!(["a", 64])).is_ok());

	assert!(Labeled.Validate(&json!(["a", 3])).is_err());

	assert!(Labeled.Validate(&json!([1, 1])).is_err());

	assert!(Labeled.Validate(&json!(["a"])).is_err());

	// Nested tuples validate at the full path.
	let Nested = Shape::Parse("[[name: string, fileType: 1|2|64]]");

	assert!(Nested.Validate(&json!([["a", 1]])).is_ok());

	// The outer tuple has exactly one element, which is the inner tuple.
	assert!(Nested.Validate(&json!([["a", 1], ["b", 2]])).is_err());

	let Error = Expect_Err(&Nested, &json!([["a", 3]]));

	assert_eq!(Error.path, Path(&["[0]", "[1]"]));

	assert_eq!(Error.expected, "1 | 2 | 64");

	// An array of tuples validates every pair at its own path.
	let Array_Of_Tuples = Shape::Parse("[name: string, fileType: 1|2|64][]");

	assert!(Array_Of_Tuples.Validate(&json!([["a", 1], ["b", 64]])).is_ok());

	let Error = Expect_Err(&Array_Of_Tuples, &json!([["a", 1], ["b", 3]]));

	assert_eq!(Error.path, Path(&["[1]", "[1]"]));

	assert_eq!(Error.expected, "1 | 2 | 64");

	let Union = Shape::Parse("string | number");

	assert!(Union.Validate(&json!("a")).is_ok());

	assert!(Union.Validate(&json!(1)).is_ok());

	let Error = Expect_Err(&Union, &json!(true));

	assert_eq!(Error.expected, "string | number");

	assert_eq!(Error.actual, "true");

	assert!(Error.message.contains("union"));

	// Empty union rejects; empty intersection accepts.
	let Empty_Union = Shape::Union(Vec::new());

	assert!(Empty_Union.Validate(&json!(null)).is_err());

	assert!(Shape::Intersection(Vec::new()).Validate(&json!(null)).is_ok());

	let Both = Shape::Parse("{ a: string } & { b: number }");

	assert!(Both.Validate(&json!({"a": "x", "b": 1})).is_ok());

	let Error = Expect_Err(&Both, &json!({"a": "x"}));

	assert_eq!(Error.path, Path(&["b"]));

	assert_eq!(Error.actual, "missing");

	assert!(Error.message.contains("missing required field \"b\""));

	let Error = Expect_Err(&Both, &json!({"a": 1, "b": 1}));

	assert_eq!(Error.path, Path(&["a"]));

	assert_eq!(Error.expected, "string");
}

#[test]
fn Validate_Objects_And_Records() {

	let Options = Shape::Parse("{ a: string; b?: number }");

	assert!(Options.Validate(&json!({"a": "x"})).is_ok());

	assert!(Options.Validate(&json!({"a": "x", "b": 2})).is_ok());

	// Extra fields are allowed by default.
	assert!(Options.Validate(&json!({"a": "x", "extra": [1, 2, 3]})).is_ok());

	// A present optional field is still validated.
	let Error = Expect_Err(&Options, &json!({"a": "x", "b": "no"}));

	assert_eq!(Error.path, Path(&["b"]));

	assert_eq!(Error.expected, "number");

	assert_eq!(Error.actual, "\"no\"");

	let Error = Expect_Err(&Options, &json!({"b": 2}));

	assert_eq!(Error.path, Path(&["a"]));

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "missing");

	assert_eq!(Error.message, "missing required field \"a\"");

	let Error = Expect_Err(&Options, &json!([]));

	assert_eq!(Error.path, Vec::<String>::new());

	assert_eq!(Error.actual, "array");

	assert!(Error.expected.contains("a: string"));

	// A present optional field with null is validated, not treated as missing.
	let Optional_Null = Shape::Parse("{ a: string | null; b?: number }");

	assert!(Optional_Null.Validate(&json!({"a": null})).is_ok());

	assert!(Options.Validate(&json!({"a": null})).is_err());

	// Nested object paths accumulate.
	let Nested = Shape::Parse("{ outer: { inner: { value: number } } }");

	assert!(
		Nested.Validate(&json!({"outer": {"inner": {"value": 1}}})).is_ok()
	);

	let Error =
		Expect_Err(&Nested, &json!({"outer": {"inner": {"value": "x"}}}));

	assert_eq!(Error.path, Path(&["outer", "inner", "value"]));

	assert_eq!(
		Error.to_string(),

		"at outer.inner.value: expected number, got \"x\": expected number"
	);

	// Quoted keys are ordinary fields.
	let Quoted = Shape::Parse("{ \"quoted-key\": string; '$mid': 1 }");

	assert!(Quoted.Validate(&json!({"quoted-key": "x", "$mid": 1})).is_ok());

	assert!(
		Expect_Err(&Quoted, &json!({"quoted-key": "x", "$mid": 2})).path
			== Path(&["$mid"])
	);

	// Records validate every value in sorted key order.
	let Record = Shape::Parse("{ [key: string]: number }");

	assert!(Record.Validate(&json!({})).is_ok());

	assert!(Record.Validate(&json!({"a": 1, "b": 2})).is_ok());

	let Error = Expect_Err(&Record, &json!({"a": 1, "b": "x"}));

	assert_eq!(Error.path, Path(&["b"]));

	assert_eq!(Error.expected, "number");

	assert_eq!(Error.actual, "\"x\"");

	// The first failing key in sorted order is reported deterministically.
	let Error = Expect_Err(&Record, &json!({"a": "bad", "z": "bad"}));

	assert_eq!(Error.path, Path(&["a"]));

	assert!(Record.Validate(&json!([1, 2])).is_err());

	// Fields plus an index signature validate both parts.
	let Mixed = Shape::Parse("{ a: string; [key: string]: unknown }");

	assert!(Mixed.Validate(&json!({"a": "x", "other": 1})).is_ok());

	assert!(Expect_Err(&Mixed, &json!({"a": 1})).path == Path(&["a"]));

	assert!(
		Shape::Parse("{ a: string; [key: string]: number }")
			.Validate(&json!({"a": 1}))
			.is_err()
	);

	// The read-file result layout: `{ "buffer": base64 string }`; the informal
	// `base64 string` type is unknown, so the buffer value is not rejected.
	let Buffer = Shape::Parse("{ \"buffer\": base64 string }");

	assert!(Buffer.Validate(&json!({"buffer": "aGk="})).is_ok());

	assert!(Buffer.Validate(&json!({"buffer": [104, 105]})).is_ok());

	assert!(Expect_Err(&Buffer, &json!({})).message.contains("buffer"));
}

#[test]
fn Validate_Metadata_Only_Shapes_Accept_Any_JSON() {

	let Permissive = [
		Shape::Any,

		Shape::Unknown,

		Shape::Disposable,

		Named("Uri"),

		Named("Partial<Options>"),

		Shape::Function(vec![Shape::String], Box::new(Shape::Void)),

		Shape::Thenable(Box::new(Shape::String)),

		Shape::Promise(Box::new(Shape::Array(Box::new(Shape::Number)))),
	];

	let Values = [
		json!(null),

		json!(true),

		json!(false),

		json!(0),

		json!(1.5),

		json!("text"),

		json!([]),

		json!([1, 2, 3]),

		json!({}),

		json!({"any": ["thing", null]}),
	];

	for Shape in &Permissive {
		for Value in &Values {
			assert!(
				Shape.Validate(Value).is_ok(),

				"shape {Shape} rejected {Value}"
			);

			assert!(Shape.Accepts_JSON(Value));
		}
	}

	// A thenable's inner shape is metadata: mismatched payloads still pass.
	let Thenable = Shape::Thenable(Box::new(Shape::String));

	assert!(Thenable.Validate(&json!(42)).is_ok());
}

#[test]
fn Validate_At_Prefixes_Paths_And_Errors_Are_Deterministic() {

	let Shape = Shape::Parse("{ name: string; tags?: string[] }");

	let Prefix = Path(&["args", "[0]"]);

	assert!(Shape.Validate_At(&json!({"name": "a"}), &Prefix).is_ok());

	let Error = Shape
		.Validate_At(&json!({"name": 1}), &Prefix)
		.expect_err("expected failure");

	assert_eq!(Error.path, Path(&["args", "[0]", "name"]));

	assert_eq!(Error.Location(), "args[0].name");

	assert_eq!(
		Error.to_string(),

		"at args[0].name: expected string, got 1: expected string"
	);

	let Error = Shape
		.Validate_At(&json!({"name": "a", "tags": ["ok", 2]}), &Prefix)
		.expect_err("expected failure");

	assert_eq!(Error.path, Path(&["args", "[0]", "tags", "[1]"]));

	assert_eq!(Error.Location(), "args[0].tags[1]");

	// Repeating the same validation yields an equal error.
	let First = Shape.Validate(&json!({"name": 5})).unwrap_err();

	assert_eq!(First, Shape.Validate(&json!({"name": 5})).unwrap_err());

	assert_eq!(First.path, Path(&["name"]));

	// Root errors render with `$`.
	let Root = Expect_Err(&Shape::String, &json!(1));

	assert_eq!(Root.Location(), "$");

	assert_eq!(
		Root.to_string(),

		"at $: expected string, got 1: expected string"
	);

	// `Accepts_JSON` is the boolean form of `Validate`.
	for Value in
		[json!(null), json!({"name": "a"}), json!({"name": 1}), json!({})]
	{
		assert_eq!(Shape.Accepts_JSON(&Value), Shape.Validate(&Value).is_ok());
	}

	// Long strings are truncated in the `actual` description.
	let Long = "x".repeat(100);

	let Error = Expect_Err(&Shape::Number, &json!(Long));

	assert_eq!(Error.expected, "number");

	assert!(Error.actual.len() < 50);

	assert!(Error.actual.ends_with("...\""), "actual: {}", Error.actual);
}

#[test]
fn Describe_Is_Stable_And_Round_Trips() {

	assert_eq!(Shape::String.Describe(), "string");

	assert_eq!(Shape::Never.Describe(), "never");

	assert_eq!(Shape::Parse("string[]").Describe(), "string[]");

	assert_eq!(
		Shape::Parse("Array<string | number>").Describe(),

		"(string | number)[]"
	);

	assert_eq!(
		Shape::Parse("{ a: string; b?: number }").Describe(),

		"{ a: string; b?: number }"
	);

	assert_eq!(
		Shape::Parse("{ [key: string]: number }").Describe(),

		"{ [key: string]: number }"
	);

	assert_eq!(
		Shape::Parse("(a: string, b?: number) => void").Describe(),

		"(arg0: string, arg1: number) => void"
	);

	assert_eq!(
		Shape::Parse("Thenable<readonly Uri[]>").Describe(),

		"Thenable<Uri[]>"
	);

	assert_eq!(
		Shape::Parse("Record<string, Uri>").Describe(),

		"{ [key: string]: Uri }"
	);

	assert_eq!(
		Shape::Parse("{ a: string; [key: string]: unknown }").Describe(),

		"{ a: string } & { [key: string]: unknown }"
	);

	assert_eq!(
		Shape::Parse("\"file\" | 'directory'").Describe(),

		"\"file\" | \"directory\""
	);

	assert_eq!(
		Shape::Parse("{ \"quoted-key\": string }").Describe(),

		"{ \"quoted-key\": string }"
	);

	// Round-trip a broad sample of real-world and synthetic type texts.
	for Text in [
		"any",

		"unknown",

		"never",

		"null",

		"undefined",

		"void",

		"boolean",

		"number",

		"string",

		"42",

		"-1.5",

		"true",

		"false",

		"\"file\"",

		"Uri",

		"T",

		"Foo.Bar",

		"Disposable",

		"string[]",

		"string[][]",

		"(string | number)[]",

		"Array<string | number | boolean>",

		"ReadonlyArray<Uri>",

		"readonly AuthenticationSessionAccountInformation[]",

		"Thenable<readonly AuthenticationSessionAccountInformation[]>",

		"Thenable<string | undefined>",

		"Promise<void>",

		"Promise<Array<Uri>>",

		"Record<string, number>",

		"Partial<Options>",

		"Pick<Options, \"a\" | \"b\">",

		"Map<string, Array<number>>",

		"Event<Uri>",

		"string | undefined",

		"A & B & C",

		"(string | number) | boolean",

		"string | number & boolean",

		"[string, number]",

		"[]",

		"[name: string, fileType: 1|2|64]",

		"[[name: string, fileType: 1|2|64]]",

		"{ a: string; b?: number }",

		"{ a: string; nested: { c: boolean; d: string[] } }",

		"{ \"quoted-key\": string; 'single': number }",

		"{ [key: string]: number }",

		"{ a: string; [key: string]: unknown }",

		"{ run(a: string, b?: number): boolean }",

		"AuthenticationGetSessionOptions & { /** */createIfNone: true | AuthenticationGetSessionPresentationOptions }",

		"(a: string, b?: number) => void",

		"(...args: any[]) => any",

		"(a: string) => void | Thenable<void>",

		"(cells: NotebookCell[], notebook: NotebookDocument, controller: NotebookController) => void | Thenable<void>",

		"(textEditor: TextEditor, edit: TextEditorEdit, ...args: any[]) => void",

		"<T>(value: T) => Promise<T>",

		"((a: string) => void)[]",

		"string | ((a: number) => void)",

		"new (a: string) => Foo",

		"keyof T",

		"typeof value",

		"`prefix-${string}`",

		"T extends U ? X : Y",

		"{ \"buffer\": base64 string }",

		"{ \"$mid\": 1, \"scheme\": \"file\", \"authority\": string, \"path\": string, \"query\": \"\", \"fragment\": \"\" }",
	] {
		let _ = Round_Trip(Text);
	}

	// Empty containers.
	assert_eq!(Shape::Object(Vec::new()).Describe(), "{}");

	assert_eq!(Shape::Tuple(Vec::new()).Describe(), "[]");

	assert_eq!(Round_Trip("{}"), Shape::Object(Vec::new()));
}

#[test]
fn Analyze_Counts_Unknowns_And_Named_References() {

	assert_eq!(Shape::String.Unknown_Count(), 0);

	assert_eq!(Shape::String.Named_Ref_Count(), 0);

	assert!(Shape::String.Named_Refs().is_empty());

	assert_eq!(Shape::Unknown.Unknown_Count(), 1);

	assert_eq!(Shape::Any.Unknown_Count(), 0);

	assert_eq!(Named("Uri").Named_Ref_Count(), 1);

	assert_eq!(Named("Uri").Unknown_Count(), 0);

	assert_eq!(Named("Uri").Named_Refs(), vec!["Uri".to_string()]);

	let Nested = Shape::Parse("Array<Uri | MissingThing | Uri>");

	assert_eq!(Nested.Unknown_Count(), 0);

	// Duplicates are counted per node, but `Named_Refs` is unique and sorted.
	assert_eq!(Nested.Named_Ref_Count(), 3);

	assert_eq!(
		Nested.Named_Refs(),

		vec!["MissingThing".to_string(), "Uri".to_string()]
	);

	let Mixed = Shape::Parse("{ a: unknown; b: Array<Uri>; c: Partial<Foo> }");

	assert_eq!(Mixed.Unknown_Count(), 1);

	assert_eq!(Mixed.Named_Ref_Count(), 2);

	assert_eq!(
		Mixed.Named_Refs(),

		vec!["Partial<Foo>".to_string(), "Uri".to_string()]
	);

	let Function = Shape::Parse("(a: unknown, b: Uri) => Promise<Missing>");

	assert_eq!(Function.Unknown_Count(), 1);

	// `Uri` and `Missing` are named references; `Promise` is a wrapper.
	assert_eq!(Function.Named_Ref_Count(), 2);

	assert_eq!(
		Function.Named_Refs(),

		vec!["Missing".to_string(), "Uri".to_string()]
	);

	assert_eq!(Shape::Parse("string[]").Unknown_Count(), 0);

	// Deeply nested shapes are analyzed iteratively without overflowing.
	let Deep_Arrays = Shape::Parse(&format!("string{}", "[]".repeat(300)));

	assert_eq!(Deep_Arrays.Unknown_Count(), 1);

	assert_eq!(Deep_Arrays.Named_Ref_Count(), 0);
}

#[test]
fn Parse_Decodes_Unicode_And_Hex_Escapes() {

	assert_eq!(
		Shape::Parse("\"\\x41\\x62\""),

		Shape::LiteralString("Ab".to_string())
	);

	assert_eq!(
		Shape::Parse("'\\u0041\\u00e9'"),

		Shape::LiteralString("Aé".to_string())
	);

	// Surrogate pairs combine into one scalar value; code-point escapes accept
	// up to six hex digits.
	assert_eq!(
		Shape::Parse("\"\\uD83D\\uDE00\""),

		Shape::LiteralString("😀".to_string())
	);

	assert_eq!(
		Shape::Parse("\"\\u{1F600}\""),

		Shape::LiteralString("😀".to_string())
	);

	assert_eq!(
		Shape::Parse("\"\\u{41}\\b\\f\\v\""),

		Shape::LiteralString("A\u{0008}\u{000C}\u{000B}".to_string())
	);

	// Control characters survive Describe -> Parse round trips.
	let Control = Shape::Parse("\"\\u{1}\\u{7F}\"");

	assert_eq!(Control, Shape::LiteralString("\u{0001}\u{007F}".to_string()));

	assert_eq!(Round_Trip("\"\\u{1}\\u{7F}\""), Control);

	assert!(Control.Accepts_JSON(&json!("\u{0001}\u{007F}")));

	assert!(!Control.Accepts_JSON(&json!("\u{0001}")));

	// Invalid escapes degrade to Unknown instead of panicking.
	for Text in [
		"\"\\x4\"",

		"\"\\xZZ\"",

		"\"\\u12\"",

		"\"\\u{110000}\"",

		"\"\\u{}\"",

		"\"\\uD83D\"",

		"\"\\uD83D\\u0041\"",
	] {
		assert_eq!(Shape::Parse(Text), Shape::Unknown, "text: {Text:?}");
	}

	// Escapes round-trip through Describe.
	assert_eq!(
		Round_Trip("\"\\u0041\""),

		Shape::LiteralString("A".to_string())
	);

	assert_eq!(
		Round_Trip("\"\\uD83D\\uDE00\""),

		Shape::LiteralString("😀".to_string())
	);
}

#[test]
fn Parse_Extended_Numeric_Literals_And_Numeric_Field_Names() {

	// Radix literals and digit separators are recognized as numeric literals.
	for (Text, Value) in [
		("0x10", 16.0),

		("0XFF", 255.0),

		("0b1010", 10.0),

		("0B11", 3.0),

		("0o17", 15.0),

		("0O20", 16.0),

		("1_000", 1000.0),

		("1_000.5", 1000.5),

		("1e1_0", 1e10),

		("0xFF_FF", 65535.0),

		("-0x10", -16.0),
	] {
		let Parsed = Shape::Parse(Text);

		assert_eq!(Parsed, Num(Text), "text: {Text:?}");

		assert!(Parsed.Accepts_JSON(&json!(Value)), "text: {Text:?}");

		assert_eq!(Round_Trip(Text), Num(Text), "text: {Text:?}");
	}

	// Numeric equality ignores the literal spelling.
	assert!(Num("0x10").Accepts_JSON(&json!(16.0)));

	assert!(!Num("0x10").Accepts_JSON(&json!(17)));

	assert!(!Num("1_000").Accepts_JSON(&json!("1000")));

	// Malformed separators and radix digits are not numeric literals.
	for Text in [
		"0x", "0x_1", "0x1_", "0x__1", "0b102", "0o18", "1__0", "_1", "1_",

		"1e_3", "1_.0",
	] {
		let Parsed = Shape::Parse(Text);

		assert_ne!(Parsed, Num(Text), "text: {Text:?}");

		assert!(
			matches!(Parsed, Shape::Unknown | Shape::UnknownNamed(_)),

			"text: {Text:?}"
		);
	}

	// Numeric property names parse as object fields and round-trip.
	let Numeric_Fields =
		Shape::Parse("{ 0: string; 0x10?: number; 1.5: boolean }");

	assert_eq!(
		Numeric_Fields,

		Obj(vec![
			("0", Shape::String, false),

			("0x10", Shape::Number, true),

			("1.5", Shape::Boolean, false),
		])
	);

	assert!(
		Numeric_Fields
			.Accepts_JSON(&json!({ "0": "x", "0x10": 4, "1.5": true }))
	);

	// The optional numeric field may be absent, but the required one may not.
	assert!(Numeric_Fields.Accepts_JSON(&json!({ "0": "x", "1.5": true })));

	assert!(
		Numeric_Fields.Validate(&json!({ "0x10": 4, "1.5": true })).is_err()
	);

	assert_eq!(
		Round_Trip("{ 0: string; 0x10?: number; 1.5: boolean }"),

		Numeric_Fields
	);
}
