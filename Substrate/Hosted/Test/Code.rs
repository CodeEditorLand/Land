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
//!   across lines and a file larger than one buffered read, and MUST return
//!   an error for a missing file without inserting partial keys.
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

	let Dir = std::env::temp_dir().join(format!(
		"hosted-envkeys-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(&Dir).expect("scratch");

	let File = Dir.join("source.ts");

	let Prefixes = ["Tier", "Product", "Network"];

	let Tricky = "option_env!(\"TierOne\") env!(\"ProductA\") env::var(\"NetworkB\") process.env[\"ProductC\"] process.env.ProductD env!(\"env!(\"TierInner\") env!(\"TierOpen\nProductX\") env!(\"TierAfter\")\nprocess.env.ProductTail";

	std::fs::write(&File, Tricky).expect("tricky source");

	let mut Expected:BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Fn(Tricky, &Prefixes, &mut Expected);

	let mut Actual:BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Read(&File, &Prefixes, &mut Actual).expect("tricky read");

	assert_eq!(Actual, Expected);

	let mut Large = String::new();

	for Index in 0..3000 {
		Large.push_str(&format!("const Value{Index} = {Index};\n"));
	}

	Large.push_str("env!(\"TierTail\")\nprocess.env.ProductTail\n");

	std::fs::write(&File, &Large).expect("large source");

	let mut Expected:BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Fn(&Large, &Prefixes, &mut Expected);

	let mut Actual:BBTreeSet<String> = BBTreeSet::new();

	Code::EnvKeys::Read(&File, &Prefixes, &mut Actual).expect("large read");

	assert_eq!(Actual, Expected);

	let mut Unchanged:BBTreeSet<String> = BBTreeSet::new();

	Unchanged.insert("TierKept".to_string());

	assert!(
		Code::EnvKeys::Read(&Dir.join("missing.ts"), &Prefixes, &mut Unchanged)
			.is_err()
	);

	assert_eq!(Unchanged.len(), 1);

	let _ = std::fs::remove_dir_all(&Dir);
}
use Hosted::Code;
