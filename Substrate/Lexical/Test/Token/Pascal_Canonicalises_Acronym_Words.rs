//! # Lexical::Test::Token::Pascal_Canonicalises_Acronym_Words: pascal canonicalises acronym words, separators and dotted filenames

#[test]
fn Fn() {
	assert_eq!(Pascal("aiEmbeddingVector"), "AIEmbeddingVector");

	assert_eq!(Pascal("aiRelatedInformation"), "AIRelatedInformation");

	assert_eq!(Pascal("aiSettingsSearch"), "AISettingsSearch");

	assert_eq!(Pascal("aiToolUsage"), "AIToolUsage");

	assert_eq!(Pascal("mcp"), "MCP");

	assert_eq!(Pascal("cssDev"), "CSSDev");

	assert_eq!(Pascal("uriIdentity"), "URIIdentity");

	assert_eq!(Pascal("url"), "URL");

	assert_eq!(Pascal("scm"), "SCM");

	assert_eq!(Pascal("otel"), "OTel");

	assert_eq!(Pascal("github"), "GitHub");

	assert_eq!(Pascal("ipc"), "IPC");

	assert_eq!(Pascal("api"), "API");

	assert_eq!(Pascal("externalUriOpener"), "ExternalURIOpener");

	assert_eq!(Pascal("gpu"), "GPU");

	assert_eq!(Pascal("base-browser"), "BaseBrowser");

	assert_eq!(Pascal("textMate"), "TextMate");

	assert_eq!(Pascal("editor-editor.api.ts"), "EditorEditor.api.ts");

	assert_eq!(Pascal("rest"), "Rest");

	assert_eq!(Pascal("apis"), "APIs");
}

use Lexical::Lexeme::Token::Pascal::Fn as Pascal;
