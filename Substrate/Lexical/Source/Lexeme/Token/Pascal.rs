//! # Lexical::Lexeme::Token::Pascal: Pascal
//!
//! Splits on `-`/`_` and camelCase boundaries, capitalises each word, and
//! canonicalises acronym words (`aiEmbeddingVector` -> `AIEmbeddingVector`,
//! `otel` -> `OTel`, `github` -> `GitHub`).

/// Splits on `-`/`_` and capitalises each part with canonical acronym casing.
pub fn Fn(Text: &str) -> String {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	for Part in Text.split(['-', '_']) {
		let Capitalised = Capitalise(Part);

		for Word in Words(&Capitalised) {
			Out.Text(&Canonical(Word));
		}
	}

	Out.Finish()
}

/// Splits a capitalised part at camelCase word boundaries.
fn Words(Text: &str) -> Vec<&str> {
	let Chars: Vec<(usize, char)> = Text.char_indices().collect();

	let mut Out = Vec::new();

	let mut Start = 0usize;

	for Index in 1..Chars.len() {
		let (At, Character) = Chars[Index];

		let Previous = Chars[Index - 1].1;

		let Next = Chars.get(Index + 1).map(|Each| Each.1);

		let Boundary = Character.is_uppercase()
			&& (Previous.is_lowercase()
				|| Previous.is_ascii_digit()
				|| (Previous.is_uppercase()
					&& Next.is_some_and(|One| One.is_lowercase())));

		if Boundary {
			Out.push(&Text[Start..At]);

			Start = At;
		}
	}

	if Start < Text.len() {
		Out.push(&Text[Start..]);
	}

	Out
}

/// Canonicalises one word, including a plural `s` suffix.
fn Canonical(Word: &str) -> String {
	let Lower = Word.to_lowercase();

	if let Some(Canonical) = Lookup(&Lower) {
		return Canonical.to_string();
	}

	if let Some(Stem) = Lower.strip_suffix('s') {
		if let Some(Canonical) = Lookup(Stem) {
			return format!("{Canonical}s");
		}
	}

	Capitalise(Word)
}

/// The canonical acronym for a lowercase word, when it is one.
fn Lookup(Word: &str) -> Option<&'static str> {
	match Word {
		"aes" => Some("AES"),

		"ai" => Some("AI"),

		"api" => Some("API"),

		"ascii" => Some("ASCII"),

		"cli" => Some("CLI"),

		"cpu" => Some("CPU"),

		"crc" => Some("CRC"),

		"css" => Some("CSS"),

		"cwd" => Some("CWD"),

		"dap" => Some("DAP"),

		"dce" => Some("DCE"),

		"dns" => Some("DNS"),

		"dto" => Some("DTO"),

		"ffi" => Some("FFI"),

		"fs" => Some("FS"),

		"github" => Some("GitHub"),

		"gpu" => Some("GPU"),

		"graphql" => Some("GraphQL"),

		"grpc" => Some("gRPC"),

		"html" => Some("HTML"),

		"http" => Some("HTTP"),

		"https" => Some("HTTPS"),

		"icp" => Some("ICP"),

		"id" => Some("ID"),

		"io" => Some("IO"),

		"ip" => Some("IP"),

		"ipc" => Some("IPC"),

		"jpeg" => Some("JPEG"),

		"json" => Some("JSON"),

		"jsonc" => Some("JSONC"),

		"jwt" => Some("JWT"),

		"llm" => Some("LLM"),

		"lsp" => Some("LSP"),

		"mcp" => Some("MCP"),

		"mime" => Some("MIME"),

		"ml" => Some("ML"),

		"mlir" => Some("MLIR"),

		"nls" => Some("NLS"),

		"oauth" => Some("OAuth"),

		"os" => Some("OS"),

		"otel" => Some("OTel"),

		"pdf" => Some("PDF"),

		"pem" => Some("PEM"),

		"pid" => Some("PID"),

		"png" => Some("PNG"),

		"pty" => Some("PTY"),

		"rfc" => Some("RFC"),

		"rgb" => Some("RGB"),

		"rgba" => Some("RGBA"),

		"rpc" => Some("RPC"),

		"rsa" => Some("RSA"),

		"scm" => Some("SCM"),

		"sdk" => Some("SDK"),

		"sha" => Some("SHA"),

		"sql" => Some("SQL"),

		"ssl" => Some("SSL"),

		"svg" => Some("SVG"),

		"tcp" => Some("TCP"),

		"tls" => Some("TLS"),

		"toml" => Some("TOML"),

		"tty" => Some("TTY"),

		"udp" => Some("UDP"),

		"ui" => Some("UI"),

		"uri" => Some("URI"),

		"url" => Some("URL"),

		"utc" => Some("UTC"),

		"utf" => Some("UTF"),

		"uuid" => Some("UUID"),

		"vscode" => Some("VSCode"),

		"wasm" => Some("WASM"),

		"websocket" => Some("WebSocket"),

		"xhr" => Some("XHR"),

		"xml" => Some("XML"),

		"yaml" => Some("YAML"),

		_ => None,
	}
}

use crate::Lexeme::Token::Capitalise::Fn as Capitalise;
