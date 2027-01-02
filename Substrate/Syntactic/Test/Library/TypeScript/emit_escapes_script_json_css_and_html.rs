//! # Syntactic::Test::Library::emit_escapes_script_json_css_and_html: emit escapes script json css and html

#[test]
fn Fn() {
	assert_eq!(Emit::String::Fn("a\"b\n\u{2028}"), "\"a\\\"b\\n\\u2028\"");

	assert_eq!(Emit::String::Quote::Fn("a'b", true), "'a\\'b'");

	assert_eq!(Emit::Expression::Fn("2").expect("expression"), "2");

	assert!(Emit::Expression::Fn("const = ;").is_err());

	let JSON =
		Emit::JSON::Fn(&serde_json::json!({"tag":"</script>&"})).expect("json");

	assert_eq!(JSON, "{\"tag\":\"</script>&\"}");

	let HTML = Emit::HTML_JSON::Fn(&serde_json::json!({"tag":"</script>&"}))
		.expect("html json");

	assert_eq!(HTML, "{\"tag\":\"\\u003c/script\\u003e\\u0026\"}");

	assert_eq!(
		Emit::HTML_Text::Fn("<a & \"b\">"),
		"&lt;a &amp; &quot;b&quot;&gt;"
	);

	assert_eq!(Emit::HTML_Attribute::Fn("a'b"), "a&#39;b");

	assert_eq!(
		Emit::Template::Fn("a`b${c}\\d\ne\r\t\u{2028}\u{2029}$"),
		"a\\`b\\${c}\\\\d\\ne\\r\\t\\u2028\\u2029\\$"
	);

	assert_eq!(Emit::Template::Fn("plain text"), "plain text");

	assert_eq!(
		Emit::Regex::Fn("vscode-file://vscode-app/Static/Application/"),
		"vscode-file:\\/\\/vscode-app\\/Static\\/Application\\/"
	);

	assert_eq!(
		Emit::Regex::Fn("a.b*c?d+e(f)[g]{h}|i^j$k\\l"),
		"a\\.b\\*c\\?d\\+e\\(f\\)\\[g\\]\\{h\\}\\|i\\^j\\$k\\\\l"
	);

	assert_eq!(Emit::Regex::Fn("plain-text"), "plain-text");

	let CSS = Emit::CSS_String::Fn("a\"b\n").expect("css");

	assert!(CSS.starts_with('"') && CSS.ends_with('"'));

	assert!(!CSS.contains('\n'));
}

use Syntactic::TypeScript::Emit;
