//! # Syntactic::Test::Library::emit_escapes_script_json_css_and_html

#[test]
fn Fn() {
	assert_eq!(Emit::String::Fn("a\"b\n\u{2028}"), "\"a\\\"b\\n\\u2028\"");

	assert_eq!(Emit::String::Quote::Fn("a'b", true), "'a\\'b'");

	assert_eq!(Emit::Expression::Fn("2").expect("expression"), "2");

	assert!(Emit::Expression::Fn("const = ;").is_err());

	let Json =
		Emit::Json::Fn(&serde_json::json!({"tag":"</script>&"})).expect("json");

	assert_eq!(Json, "{\"tag\":\"</script>&\"}");

	let Html = Emit::Html_Json::Fn(&serde_json::json!({"tag":"</script>&"}))
		.expect("html json");

	assert_eq!(Html, "{\"tag\":\"\\u003c/script\\u003e\\u0026\"}");

	assert_eq!(
		Emit::Html_Text::Fn("<a & \"b\">"),
		"&lt;a &amp; &quot;b&quot;&gt;"
	);

	assert_eq!(Emit::Html_Attribute::Fn("a'b"), "a&#39;b");

	let Css = Emit::Css_String::Fn("a\"b\n").expect("css");

	assert!(Css.starts_with('"') && Css.ends_with('"'));

	assert!(!Css.contains('\n'));
}

use Syntactic::TypeScript::Emit;
