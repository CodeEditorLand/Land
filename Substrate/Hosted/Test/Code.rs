//! # Hosted::Test::Code: Rust source rendering, idents and const reading
//!
//! ## Contract
//!
//! - `Code::Ident::Fn(<Name>)` MUST produce an identifier whose `to_string()`
//!   is `<Name>`.
//! - `Code::Render::Fn(<Tokens>, <Header>)` MUST join the header and the token
//!   stream with a newline.
//! - `Code::Pretty::Fn(<Tokens>, <Header>)` MUST parse and format the tokens so
//!   the output contains the header and the formatted item.
//! - `Code::Const::Fn(<Text>, <Name>)` MUST return `Some(<Value>)` for a
//!   top-level string const and `None` for a non-string const or absent name
//!   (mechanism: `Option`).
//! - `Code::EnvKeys::Read` MUST collect the same keys as `Code::EnvKeys::Fn`
//!   over a streamed file, including markers nested in keys, an unclosed quote
//!   across lines and a file larger than one buffered read, and MUST return an
//!   error for a missing file without inserting partial keys.
//!
//! ## Limits
//!
//! - Exercises one const and one token stream plus `Env_Keys::Fn`/`Read`
//!   equivalence; `Env_Key` is covered through the namespace filter.
//! - The rendered text assertion depends on `prettyplease` output spacing.
//!
//! Because: this is the smoke test for the source-rendering helpers other
//! generators rely on.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[test]
fn Fn() {
	assert_eq!(Code::Ident::Fn("Hosted_Node").to_string(), "Hosted_Node");

	assert_eq!(
		Code::Render::Fn(
			quote::quote! { pub const A:&str = "a"; },
			"// header",
		),
		"// header\npub const A : & str = \"a\" ;\n"
	);

	assert_eq!(
		Code::Pretty::Fn(
			quote::quote! { pub const A:&str = "a"; },
			"// header",
		),
		"// header\npub const A: &str = \"a\";\n"
	);

	assert_eq!(
		Code::Const::Fn("pub const TILE:&str = \"Hosted/A\";\n", "TILE")
			.as_deref(),
		Some("Hosted/A")
	);

	assert_eq!(Code::Const::Fn("pub const N:usize = 1;\n", "N"), None);
}

#[test]
fn Env_Keys_Read_Streams_Equivalently() {
	use bbtree::unsync::BBTreeSet;

	let Dir = TestSupport::Scratch::Dir::Fn("hosted-envkeys", "root");

	let File = TestSupport::Scratch::Write::Fn(&Dir, "source.ts", "");

	let Prefixes = ["Tier", "Product", "Network"];

	let Tricky = "option_env!(\"TierOne\") env!(\"ProductA\") env::var(\"NetworkB\") process.env[\"ProductC\"] process.env.ProductD env!(\"env!(\"TierInner\") env!(\"TierOpen\nProductX\") env!(\"TierAfter\")\nprocess.env.ProductTail";

	TestSupport::Scratch::Write::Fn(&Dir, "source.ts", Tricky);

	let mut Expected: BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Fn(Tricky, &Prefixes, &mut Expected);

	let mut Actual: BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Read(&File, &Prefixes, &mut Actual).expect("tricky read");

	assert_eq!(Actual, Expected);

	let mut Large = String::new();

	for Index in 0..3000 {
		Large.push_str(&format!("const Value{Index} = {Index};\n"));
	}

	Large.push_str("env!(\"TierTail\")\nprocess.env.ProductTail\n");

	TestSupport::Scratch::Write::Fn(&Dir, "source.ts", &Large);

	let mut Expected: BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Fn(&Large, &Prefixes, &mut Expected);

	let mut Actual: BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Read(&File, &Prefixes, &mut Actual).expect("large read");

	assert_eq!(Actual, Expected);

	let mut Unchanged: BBTreeSet<String> = BBTreeSet::new();

	Unchanged.insert("TierKept".to_string());

	assert!(
		Code::EnvKeys::Read(&Dir.join("missing.ts"), &Prefixes, &mut Unchanged)
			.is_err()
	);

	assert_eq!(Unchanged.len(), 1);

	TestSupport::Scratch::Clean::Fn(&Dir);
}

#[test]
fn Strict_Pretty_Literal_Pool_And_Table() {
	assert_eq!(
		Code::Pretty::Fn(
			quote::quote! { pub const A:&str = "a"; },
			"// header",
		),
		"// header\npub const A: &str = \"a\";\n"
	);

	assert_eq!(
		Code::Try_Pretty::Fn(quote::quote! { pub const A:&str = "a"; })
			.as_deref(),
		Ok("pub const A: &str = \"a\";\n")
	);

	assert!(
		Code::Try_Pretty::Fn(quote::quote! { pub const Broken:&str = ; })
			.is_err(),
		"strict parse failure is an error"
	);

	assert!(
		Code::Pretty::Fn(
			quote::quote! { pub const Broken:&str = ; },
			"// header",
		)
		.starts_with("// header\n")
	);

	assert_eq!(
		Code::Literal::Fn("a\"b\\c\n\t\u{0001}"),
		"\"a\\\"b\\\\c\\n\\t\\u0001\""
	);

	assert_eq!(
		Code::Literal::TypeScript_Fn("a\"b\\c\n\r\t"),
		"\"a\\\"b\\\\c\\n\\r\\t\""
	);

	let mut Pool = Code::Pool::Pool::New();

	assert_eq!(Pool.Intern(""), 0);

	assert_eq!(Pool.Intern("Alpha"), 1);

	assert_eq!(Pool.Intern("Alpha"), 1);

	assert_eq!(Pool.Intern("Beta"), 2);

	let Strings = Pool.Render_Strings("STRINGS").to_string();

	assert!(Strings.contains("\"Alpha\""));

	assert!(
		Code::Pool::Pool::Render_Text_Fn("Text")
			.to_string()
			.contains("const fn Text")
	);

	assert!(Pool.Render_Const_Pool().contains("const STRINGS"));

	assert!(
		Code::Pool::Pool::Render_Const_Column("alpha", &[1, 2])
			.contains("const ALPHA")
	);

	let mut Table = Code::Table::Table::New();

	Table.Add_Column("NAME", Code::Table::Column_Kind::Text);

	Table.Add_Column("TAGS", Code::Table::Column_Kind::Text_List);

	Table
		.Add_Row(vec![
			Code::Table::Cell::Text(String::from("Beta")),
			Code::Table::Cell::Text_List(vec![String::from("x")]),
		])
		.expect("row");

	Table
		.Add_Row(vec![
			Code::Table::Cell::Text(String::from("Alpha")),
			Code::Table::Cell::Text_List(Vec::new()),
		])
		.expect("row");

	Table.Sort();

	let Rendered = Table
		.Render("Build_Fixture", "(&'static str, &'static [&'static str])")
		.expect("table renders")
		.to_string();

	let Alpha = Rendered.find("Alpha").expect("alpha");

	let Beta = Rendered.find("Beta").expect("beta");

	assert!(Alpha < Beta, "rows sort deterministically: {Rendered}");

	assert!(Rendered.contains("const fn Build_Fixture"));

	let mut Invalid = Code::Table::Table::New();

	Invalid.Add_Column("NAME", Code::Table::Column_Kind::Text);

	assert!(
		Invalid.Add_Row(vec![Code::Table::Cell::Flag(true)]).is_err(),
		"wrong cell kind is refused"
	);

	assert!(Invalid.Add_Row(Vec::new()).is_err(), "wrong arity is refused");
}

use Hosted::Code;
