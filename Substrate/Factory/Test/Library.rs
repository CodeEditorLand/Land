//! # Factory tests: authored lexemes expand to ordinary Rust
//!
//! ## Contract
//!
//! - Tests MUST expand authored snippets with `Factory::Expand` and check named
//!   shapes, pipes, local lexemes, declaration parser, provider hook and old
//!   macro examples; S2 domain lexicon is a local fixture.
//! - Expanded tokens MUST be pinned whitespace-normalised with the reference
//!   table, declarations and provider bindings, without a consumer crate.
//!
//! ## Limits
//!
//! - Tests only; no production code.
//! - Wrong chain or wrong accepted shape is a defect.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Factory::Expand;
use Lexical::Piece::{Leaf, Piece};

struct Flags;

impl Factory::Provider::Provider for Flags {
	fn Resolve(&self, Key:&str) -> Result<Option<Vec<Piece>>, String> {
		match Key {
			"enabled" => Ok(Some(vec![Piece::Leaf(Leaf::Ident("true"))])),

			_ => Ok(None),
		}
	}
}

fn Expand_Only(Source:&str) -> String {
	Expand::Fn(Source, &[], "test.rs").expect("expansion")
}

/// Strip whitespace so token-stream spelling differences do not make the
/// semantic assertions brittle.
fn Compact(Text:&str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

fn Has(Out:&str, Needle:&str) -> bool {
	Compact(Out).contains(&Compact(Needle))
}

#[test]
fn named_shape_expands() {
	let Out = Expand_Only(
		r#"//! doc
use Factory::T;

fn f(Param:&serde_json::Value) -> &str {
	T!(Texted(Param, "commandId", ""))
}
"#,
	);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(
		Has(
			&Out,
			"(Param).get(\"commandId\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}

#[test]
fn lossy_shape_expands() {
	let Out = Expand_Only(
		r#"use Factory::T;

fn f(Path:&std::path::Path) -> String {
	T!(Path |> Lossy)
}
"#,
	);

	assert!(Has(&Out, "(Path).to_string_lossy().to_string()"), "{Out}");
}

#[test]
fn control_flow_shapes_expand() {
	let Take = Expand_Only(
		r#"use Factory::T;

fn f(Result:Result<u32, String>) -> u32 {
	T!(Take_Ok_Or(Result, Value, _, 0))
}
"#,
	);

	assert!(
		Has(&Take, "match (Result) { Ok (Value) => Value, Err (_) => 0 }"),
		"{Take}"
	);

	let Body = Expand_Only(
		r#"use Factory::T;

fn f(Result:Result<u32, String>) -> u32 {
	T!(Take_Ok(Result, Value, Error, {
		tracing::debug!("{Error}");

		break;
	}))
}
"#,
	);

	let Some_Or = Expand_Only(
		r#"use Factory::T;

fn f(Value:Option<u32>) -> u32 {
	T!(Take_Some_Or(Value, Inner, 0))
}
"#,
	);

	assert!(
		Has(&Some_Or, "match (Value) { Some (Inner) => Inner, None => 0 }"),
		"{Some_Or}"
	);

	assert!(
		Has(
			&Body,
			"match (Result) { Ok (Value) => Value, Err (Error) => { \
			 tracing::debug! (\"{Error}\"); break; } }"
		),
		"{Body}"
	);

	let Let = Expand_Only(
		r#"use Factory::T;

fn f(Value:Option<u32>) {
	let Inner = T!(Let_Some(Value, Inner, { return; }));
}
"#,
	);

	assert!(
		Has(&Let, "{ let Some (Inner) = (Value) else { return; }; Inner }"),
		"{Let}"
	);

	let Guard = Expand_Only(
		r#"use Factory::T;

fn f(Empty:bool) -> Result<(), String> {
	T!(Guard(Empty, "empty".to_string()));
	Ok(())
}
"#,
	);

	assert!(
		Has(&Guard, "if ! (Empty) { return Err (\"empty\".to_string ()); }"),
		"{Guard}"
	);
}

#[test]
fn pipe_form_expands() {
	let Out = Expand_Only(
		r#"fn f(Param:&serde_json::Value) {
	let _ = T!(Param |> Key("value") |> Texted |> Or(""));
}
"#,
	);

	assert!(
		Has(
			&Out,
			"(Param).get(\"value\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}

#[test]
fn then_pipe_form_expands() {
	let Out = Expand_Only(
		r#"fn f(Param:&serde_json::Value) {
	let _ = T!(Param Then Key("value") Then Texted Then Or(""));
}
"#,
	);

	assert!(
		Has(
			&Out,
			"(Param).get(\"value\").and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"\")"
		),
		"{Out}"
	);
}

#[test]
fn local_lexeme_expands() {
	let Local = Factory::Local::Fn(
		r#"
use Lexeme::L;

L! {
	local V

	shape Alias_Text(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
	};
}

pub(crate) use V;
"#,
	)
	.expect("local lexemes");

	let Out = Expand::Fn(
		r#"use crate::{Runtime::Host, Template::V, dev_log};

fn f(Parameter:&serde_json::Value) -> &str {
	V!(Alias_Text(Parameter, "channel", "name", "?"))
}
"#,
		&Local,
		"test.rs",
	)
	.expect("expansion");

	assert!(!Out.contains("V!("), "{Out}");

	assert!(
		Has(
			&Out,
			"(Parameter).get(\"channel\").or_else(|| \
			 (Parameter).get(\"name\")).and_then(::serde_json::Value::as_str).\
			 unwrap_or(\"?\")"
		),
		"{Out}"
	);
}

#[test]
fn local_lexeme_inherits_shared_shapes() {
	let Local = Factory::Local::Fn(
		r#"
use Lexeme::L;

L! {
	local V

	shape Twice(Value) = quote { (#Value) * 2 };
}
"#,
	)
	.expect("local lexemes");

	let Out = Expand::Fn(
		r#"fn f(Param:Option<u32>) {
	let _ = V!(Twice(2));
	let _ = V!(Param |> Default);
}
"#,
		&Local,
		"test.rs",
	)
	.expect("expansion");

	assert!(!Out.contains("V!("), "{Out}");

	assert!(Has(&Out, "(2) * 2"), "{Out}");

	assert!(Has(&Out, "(Param).unwrap_or_default()"), "{Out}");
}

#[test]
fn old_macro_examples_expand() {
	let Texted = Expand_Only(
		r#"fn f(P:&serde_json::Value) { let _ = T!(Texted(P, "k", "")); }"#,
	);
	assert!(
		Has(
			&Texted,
			".get(\"k\").and_then(::serde_json::Value::as_str).unwrap_or(\"\")"
		),
		"{Texted}"
	);

	let Digest =
		Expand_Only(r#"fn f(P:&[u8]) { let _ = T!(Digest(P, "Digest")); }"#);
	assert!(
		Has(
			&Digest,
			"::serde_json::from_slice::<::serde_json::Value>(&P).ok()"
		),
		"{Digest}"
	);

	let Locked = Expand_Only(
		r#"fn f(C:&std::sync::Mutex<u32>) { let _ = T!(Locked(C)); }"#,
	);
	assert!(
		Has(&Locked, ".lock().unwrap_or_else(|Each| Each.into_inner())"),
		"{Locked}"
	);

	let Since = Expand_Only(
		r#"fn f(T:std::time::SystemTime) { let _ = T!(Since(T)); }"#,
	);
	assert!(Has(&Since, "duration_since(::std::time::UNIX_EPOCH)"), "{Since}");
	assert!(Has(&Since, ".as_secs()"), "{Since}");

	let Spanned = Expand_Only(
		r#"fn f(B:&[u8]) { let _ = T!(Spanned(serde_json::from_slice(B), "diagnostic `{}`: {}", "K")); }"#,
	);
	assert!(
		Has(&Spanned, "format!(\"diagnostic `{}`: {}\", \"K\", Problem)"),
		"{Spanned}"
	);
}

#[test]
fn unknown_shape_is_refused_by_name() {
	let Why =
		Expand::Fn("fn f() { let _ = T!(Missing(Value)); }", &[], "test.rs")
			.expect_err("unknown shape must refuse");

	assert!(Why.contains("unknown shape"), "{Why}");
	assert!(Why.contains("Missing"), "{Why}");
}

#[test]
fn wrong_arity_is_refused() {
	let Why = Expand::Fn(
		"fn f(P:&serde_json::Value) { let _ = T!(Texted(P, \"k\")); }",
		&[],
		"test.rs",
	)
	.expect_err("wrong arity must refuse");

	assert!(Why.contains("expects 3 arguments"), "{Why}");
}

#[test]
fn s2_lexicon_authored_only_in_factory() {
	let Local = Factory::Local::Fn(r#"
use Lexeme::L;

L! {
	local V

	atom LatLng(Lat, Lng) = quote {
		::s2rst::s2::LatLng::from_degrees(#Lat, #Lng).to_point()
	};
	atom Normalize = quote { ::s2rst::s2::Point::normalize(#Input) };
	atom Genic = quote { #Input.to_string() };
	atom Cell(Token) = quote {
		::s2rst::s2::Cell::from_cell_id(::s2rst::s2::CellId::from_token(#Token))
	};
	atom Face = quote { #Input.face() };
	atom Level = quote { #Input.level() };
	atom Parent = quote { #Input.parent() };
	atom Child(Index) = quote { #Input.children()[#Index] };
	atom Cover(Level) = quote {
		::s2rst::s2::RegionCoverer::new()
			.min_level(::s2rst::s2::Level::new(#Level))
			.max_level(::s2rst::s2::Level::new(#Level))
			.covering(&#Input)
	};
	atom Cap(Radius) = quote {
		::s2rst::s2::Cap::from_center_angle(#Input, ::s2rst::s2::Angle::from_degrees(#Radius))
	};
	atom Rect(Size) = quote {
		::s2rst::s2::Rect::from_center_size(#Input, #Size)
	};
	atom Union(Other) = quote { #Input.union(&#Other) };
	atom Intersect(Other) = quote { #Input.intersection(&#Other) };
	atom Difference(Other) = quote { #Input.difference(&#Other) };
	atom Contains(Point) = quote { #Input.contains_point(#Point) };
	atom Distance(Other) = quote { #Input.distance(#Other) };
	atom Area = quote { #Input.area() };
	atom Iterate = quote { #Input.iter() };
	atom Collect = quote { #Input.collect() };
	atom Map(Fn) = quote { #Input.map(#Fn) };
	atom Default = quote { #Input.unwrap_or_default() };
	atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

	shape Point(Lat, Lng) = quote {
		::s2rst::s2::LatLng::from_degrees(#Lat, #Lng).to_point()
	};
	shape Cell_From(Token) = quote {
		::s2rst::s2::Cell::from_cell_id(::s2rst::s2::CellId::from_token(#Token))
	};
	shape Cover_At(Region, Level) = Region |> Cover(Level);
	shape Parent_Cell(Cell) = Cell |> Parent;
	shape Child_Of(Cell, Index) = Cell |> Child(Index);
	shape Contains_Point(Region, Point) = Region |> Contains(Point);
	shape Distance_Between(A, B) = A |> Distance(B);
	shape Area_Of(Region) = Region |> Area;
	shape Union_Of(A, B) = A |> Union(B);
	shape Intersect_Of(A, B) = A |> Intersect(B);
	shape Difference_Of(A, B) = A |> Difference(B);
	shape Cap_Around(Center, Radius) = Center |> Cap(Radius);
	shape Rect_Around(Center, Size) = Center |> Rect(Size);
	shape Cell_Level(Cell) = Cell |> Level;
	shape Face_Of(Cell) = Cell |> Face;
	shape Cells_To_Tokens(Cells) = Cells |> Iterate |> Map(|Each| Each.to_string()) |> Collect;
	shape Genic_Default(Value) = Value |> Map(|Each| Each.to_string()) |> Default;
}

pub(crate) use V;
"#).expect("s2 local lexicon");

	let Out = Expand::Fn(r#"
fn f(Lat:f64, Lng:f64, Token:&str, Region:&dyn ::s2rst::s2::Region, Point: ::s2rst::s2::Point) {
	let P = V!(Point(Lat, Lng));
	let C = V!(Cell_From(Token));
	let Parent = V!(Parent_Cell(C));
	let Inside = V!(Contains_Point(Region, Point));
	let Cover = V!(Cover_At(Region, 10));
	let Cap = V!(Cap_Around(Point, 5.0));
	let Cells = V!(Cells_To_Tokens(Region));
	let Text = V!(Genic_Default(Some(P)));
}
"#, &Local, "test.rs").expect("s2 expansion");

	assert!(
		Has(&Out, "::s2rst::s2::LatLng::from_degrees(Lat, Lng).to_point()"),
		"{Out}"
	);
	assert!(Has(&Out, "::s2rst::s2::CellId::from_token(Token)"), "{Out}");
	assert!(Has(&Out, "contains_point(Point)"), "{Out}");
	assert!(Has(&Out, "::s2rst::s2::RegionCoverer::new()"), "{Out}");
	assert!(
		Has(
			&Out,
			"::s2rst::s2::Cap::from_center_angle((Point), \
			 ::s2rst::s2::Angle::from_degrees(5.0))"
		),
		"{Out}"
	);
	assert!(
		Has(&Out, ".map(|Each| Each.to_string()).unwrap_or_default()"),
		"{Out}"
	);
	assert!(!Out.contains("V!("), "{Out}");
}

#[test]
fn reference_is_derived_from_the_tables() {
	let Reference =
		Factory::Reference::Fn().expect("the shared lexicon compiles");

	assert!(
		Reference.contains("| 1 | `Texted` | `Value, Key, Fallback` |"),
		"{Reference}"
	);

	assert!(
		Reference.contains("Key(Key) |> Texted |> Or(Fallback)"),
		"{Reference}"
	);

	assert!(Reference.contains("T!(Digest(Prior, Key))"), "{Reference}");

	assert!(
		Reference.contains("Atom: Key(Key), Child(Key), First, Texted"),
		"{Reference}"
	);
}

#[test]
fn local_loader_finds_named_table() {
	let Root = std::env::temp_dir()
		.join(format!("FactoryLocalProbe-{}", std::process::id()));

	let Source = Root.join("Source/Template.rs");

	std::fs::create_dir_all(Source.parent().expect("parent")).expect("dir");

	std::fs::write(
		&Source,
		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}"#,
	)
	.expect("template");

	let Table = Factory::Local::Find(&Root, "V").expect("local table");

	assert_eq!(Table.Name.as_deref(), Some("V"));

	assert_eq!(Table.Shape.len(), 1);

	assert_eq!(Table.Shape[0].Name, "Twice");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn provider_bind_resolves_at_build_time() {
	let Out = Factory::Expand::With(
		r#"//! doc
use Factory::T;

fn f() -> bool {
	T!(Bind("enabled"))
}
"#,
		&[],
		"test.rs",
		&Flags,
	)
	.expect("expansion");

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Out.contains("true"), "{Out}");
}

#[test]
fn missing_provider_bind_refuses_by_key() {
	let Why = Factory::Expand::With(
		r#"fn f() -> bool {
	T!(Bind("absent"))
}
"#,
		&[],
		"test.rs",
		&Flags,
	)
	.expect_err("missing bind must refuse");

	assert!(Why.contains("no provider value"), "{Why}");

	assert!(Why.contains("absent"), "{Why}");
}

#[test]
fn nested_lexeme_expands_to_fixpoint() {
	let Out = Expand_Only(r#"fn f() -> i32 { T!(Or(T!(Or(Some(1), 0)), 2)) }"#);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Has(&Out, "((Some(1)).unwrap_or(0)).unwrap_or(2)"), "{Out}");
}

#[test]
fn qualified_lexeme_path_expands() {
	let Out = Expand_Only(r#"fn f() -> i32 { Lexeme::T!(Or(Some(1), 0)) }"#);

	assert!(!Out.contains("T!("), "{Out}");

	assert!(!Out.contains("Lexeme"), "{Out}");

	assert!(Has(&Out, "(Some(1)).unwrap_or(0)"), "{Out}");
}

#[test]
fn build_emitter_writes_out_dir() {
	let Root = std::env::temp_dir()
		.join(format!("FactoryBuildProbe-{}", std::process::id()));

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	std::fs::create_dir_all(&Authored).expect("authored dir");

	std::fs::write(
		Authored.join("Library.rs"),
		r#"pub fn f(Param:&serde_json::Value) -> &str {
	T!(Param |> Key("value") |> Texted |> Or("fallback"))
}"#,
	)
	.expect("authored file");

	let Summary = Factory::Build::Fn(
		Authored.to_str().expect("path"),
		Out.to_str().expect("path"),
		&["Library.rs"],
	)
	.expect("build expands");

	assert!(Summary.Changed >= 1, "{Summary:?}");

	let Generated = std::fs::read_to_string(Out.join("Factory/Library.rs"))
		.expect("generated");

	assert!(Has(&Generated, "(Param).get(\"value\")"), "{Generated}");

	assert!(!Generated.contains("T!("), "{Generated}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn mapped_shapes_expand() {
	let Out = Expand_Only(
		r#"fn f(Item:Vec<i32>) -> Vec<i32> { T!(Item |> Mapped(|Each| Each * 2)) }"#,
	);

	assert!(Has(&Out, ".iter().map(|Each| Each * 2).collect()"), "{Out}");

	let Out = Expand_Only(
		r#"fn g(Item:Vec<i32>) -> Vec<i32> { T!(Item |> Mapped_Into(|Each| Each + 1)) }"#,
	);

	assert!(Has(&Out, ".into_iter().map(|Each| Each + 1).collect()"), "{Out}");
}

#[test]
fn counted_shape_expands() {
	let Out = Expand_Only(
		r#"fn f(Item:&[i32]) -> usize { T!(Item |> Counted(|Each| *Each > 0)) }"#,
	);

	assert!(Has(&Out, ".iter().filter(|Each| *Each > 0).count()"), "{Out}");
}

#[test]
fn declaration_parses_kind_name_and_fields() {
	let Rows = Factory::Declaration::All(
		r#"
Declare! {
	Flag Alpha {
		Enabled: "yes",
		Count: 3,
	}
}
"#,
	)
	.expect("declarations");

	assert_eq!(Rows.len(), 1, "{Rows:?}");

	let One = &Rows[0];

	assert_eq!(One.Kind, "Flag");

	assert_eq!(One.Name, "Alpha");

	assert_eq!(
		One.Field,
		vec![
			Factory::Declaration::Binding {
				Name:String::from("Enabled"),
				Value:String::from("\"yes\""),
			},
			Factory::Declaration::Binding {
				Name:String::from("Count"),
				Value:String::from("3"),
			},
		]
	);
}

#[test]
fn Manifest_Round_Trips() {

	let mut Manifest = Factory::Report::Manifest::New();

	Manifest.Push(Factory::Report::Record::New(
		Evidential::Word::Expanded,

		"Texted",

		3,

		"Source/Library.rs:1:1",

		"Target/Out.rs:1:1",

		"Provider",

		"in",

		"out",
	));

	let Text = Manifest.Text();

	let Parsed = Factory::Report::Manifest::Parse(&Text).expect("parse");

	assert_eq!(Parsed, Manifest);

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Manifest.Digest());

	assert!(Parsed.Check().is_ok());

	assert!(Factory::Report::Manifest::Parse("bad\tline").is_err());
}

#[test]
fn Errors_Refuse_Duplicates() {

	let Source = r#"
		Declare! { Error First { Code: "Land.Maintain.One", Message: "first message" } }
		Declare! { Error Second { Code: "Land.Maintain.One", Message: "second message" } }
	"#;

	let Why = Factory::Declaration::Errors(Source)
		.expect_err("duplicate code refused");

	assert!(Why.contains("declared twice"), "{Why}");

	let Names = r#"
		Declare! { Error Same { Code: "Land.Maintain.One", Message: "first message" } }
		Declare! { Error Same { Code: "Land.Maintain.Two", Message: "second message" } }
	"#;

	let Why = Factory::Declaration::Errors(Names)
		.expect_err("duplicate name refused");

	assert!(Why.contains("declared twice"), "{Why}");
}
