//! # LibraryStore::Build::Emit::Command_Registry::Acronym: acronym casing for generated and first-party identifiers
//!
//! ## Contract
//!
//! - `Registry_Mappings`: the canonical mixed-case acronym token table (`Json`
//!   → `JSON`, `Id` → `ID`, `Grpc` → `gRPC`, ...). `Fn` uses exactly this table
//!   so generated command identifiers stay byte-identical.
//! - `Internal_Mappings`: the first-party internal tokens outside the registry
//!   baseline (`Scm` → `SCM`, `Llm` → `LLM`, `Ai` → `AI`, `Ml` → `ML`, `Mlir` →
//!   `MLIR`, `Dce` → `DCE`, `Nls` → `NLS`, `Dap` → `DAP`, `Ffi` → `FFI`, `Utc`
//!   → `UTC`, `Rfc` → `RFC`, `Pid` → `PID`, `Cwd` → `CWD`, `Jsonc` → `JSONC`,
//!   `GraphQl` → `GraphQL`, `Acl` → `ACL`).
//! - `All_Caps_Improper`: the all-caps improper variants (`GRPC`, `OTEL`,
//!   `VSCODE`, `GITHUB`, `WEBSOCKET`, `OAUTH`, `GRAPHQL`) that normalize to the
//!   same canonical forms.
//! - `Valid`: boundary rule shared by every consumer — a token matches at the
//!   end of an identifier or before `_`, `.`, an ASCII digit or an ASCII
//!   uppercase letter; a plural `s` is accepted only before a boundary; `Os` at
//!   the end is not matched when preceded by an uppercase letter.
//! - `Fn`: normalize one generated command identifier with `Registry_Mappings`
//!   only (unchanged output).
//! - `Find_Improper`: the first non-canonical token in an identifier with its
//!   canonical replacement (`Registry_Mappings`, `Internal_Mappings`,
//!   `All_Caps_Improper` in that order).
//! - `Normalize`: apply all three tables repeatedly until stable; used for
//!   canonical suggestions and by naming checks.
//! - `Replace`: boundary-aware single-token replacement used by `Fn`,
//!   `Normalize` and `Find_Improper`; it never rewrites inside a word where the
//!   boundary rule rejects the token.
//!
//! ## Limits
//!
//! - Matching is ASCII and case-sensitive; non-ASCII identifiers are returned
//!   unchanged. SCREAMING_SNAKE_CASE environment-variable names are preserved
//!   by callers that scan identifiers, not by this module.

/// The canonical mixed-case acronym mappings used by generated command
/// identifiers (`Fn`) and by every first-party naming check.
pub const Registry_Mappings:&[(&str, &str)] = &[
	("Websocket", "WebSocket"),

	("Github", "GitHub"),

	("Vscode", "VSCode"),

	("Ascii", "ASCII"),

	("Https", "HTTPS"),

	("Oauth", "OAuth"),

	("Grpc", "gRPC"),

	("Html", "HTML"),

	("Http", "HTTP"),

	("Jpeg", "JPEG"),

	("Json", "JSON"),

	("Mime", "MIME"),

	("Otel", "OTel"),

	("Rgba", "RGBA"),

	("Toml", "TOML"),

	("Uuid", "UUID"),

	("Wasm", "WASM"),

	("Yaml", "YAML"),

	("Aes", "AES"),

	("Api", "API"),

	("Cli", "CLI"),

	("Cpu", "CPU"),

	("Crc", "CRC"),

	("Css", "CSS"),

	("Dns", "DNS"),

	("Dto", "DTO"),

	("Gpu", "GPU"),

	("Icp", "ICP"),

	("Ipc", "IPC"),

	("Jwt", "JWT"),

	("Lsp", "LSP"),

	("Mcp", "MCP"),

	("Pdf", "PDF"),

	("Pem", "PEM"),

	("Png", "PNG"),

	("Pty", "PTY"),

	("Rgb", "RGB"),

	("Rpc", "RPC"),

	("Rsa", "RSA"),

	("Sdk", "SDK"),

	("Sha", "SHA"),

	("Sql", "SQL"),

	("Ssl", "SSL"),

	("Svg", "SVG"),

	("Tcp", "TCP"),

	("Tls", "TLS"),

	("Tty", "TTY"),

	("Udp", "UDP"),

	("Uri", "URI"),

	("Url", "URL"),

	("Utf", "UTF"),

	("Xhr", "XHR"),

	("Xml", "XML"),

	("Fs", "FS"),

	("Id", "ID"),

	("Io", "IO"),

	("Ip", "IP"),

	("Os", "OS"),

	("Ui", "UI"),
];

/// First-party internal acronym tokens outside the registry baseline.
pub const Internal_Mappings:&[(&str, &str)] = &[
	("Scm", "SCM"),

	("Llm", "LLM"),

	("Ai", "AI"),

	("Ml", "ML"),

	("Mlir", "MLIR"),

	("Dce", "DCE"),

	("Nls", "NLS"),

	("Dap", "DAP"),

	("Ffi", "FFI"),

	("Utc", "UTC"),

	("Rfc", "RFC"),

	("Pid", "PID"),

	("Cwd", "CWD"),

	("Jsonc", "JSONC"),

	("GraphQl", "GraphQL"),

	("Acl", "ACL"),
];

/// All-caps improper variants that normalize to the same canonical forms.
pub const All_Caps_Improper:&[(&str, &str)] = &[
	("GRPC", "gRPC"),

	("OTEL", "OTel"),

	("VSCODE", "VSCode"),

	("GITHUB", "GitHub"),

	("WEBSOCKET", "WebSocket"),

	("OAUTH", "OAuth"),

	("GRAPHQL", "GraphQL"),
];

/// Normalise acronym segments in one generated command identifier using the
/// registry mappings only; output stays byte-identical to the generator
/// contract.
pub fn Fn(Name:&str) -> String {

	let mut Current = Name.to_string();

	for (Old, New) in Registry_Mappings {
		if !Current.contains(Old) {
			continue;
		}

		Current = Replace(&Current, Old, New);
	}

	Current
}

/// Whether the acronym occurrence ends at an identifier boundary.
pub fn Valid(Bytes:&[u8], Index:usize, End:usize, Old:&str) -> bool {

	if End == Bytes.len() {
		return !(Old == "Os"
			&& Index > 0
			&& Bytes[Index - 1].is_ascii_uppercase());
	}

	let Character = Bytes[End];

	if Character == b'_'
		|| Character == b'.'
		|| Character.is_ascii_digit()

		|| Character.is_ascii_uppercase()

	{
		return true;
	}

	if Character == b's' {
		if Old != "Id" && Index > 0 && Bytes[Index - 1].is_ascii_uppercase() {
			return false;
		}

		let After = End + 1;

		return After == Bytes.len()

			|| Bytes[After] == b'_'
			|| Bytes[After] == b'.'
			|| Bytes[After].is_ascii_digit()

			|| Bytes[After].is_ascii_uppercase();
	}

	false
}

/// Replace every boundary-valid occurrence of `Old` with `New`.
pub fn Replace(Name:&str, Old:&str, New:&str) -> String {

	if !Name.contains(Old) {
		return Name.to_string();
	}

	let Bytes = Name.as_bytes();

	let OldBytes = Old.as_bytes();

	let mut Out = String::with_capacity(Name.len());

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if Bytes[Index..].starts_with(OldBytes) {
			let End = Index + OldBytes.len();

			if Valid(Bytes, Index, End, Old) {
				Out.push_str(New);

				Index = End;

				continue;
			}
		}

		let Some((Character, Width)) = Hosted::Text::Next_Char::Fn(Name, Index)

		else {
			break;
		};

		Out.push(Character);

		Index += Width;
	}

	Out
}

/// The first non-canonical acronym token in `Identifier`, with its canonical
/// replacement; `None` when the identifier is canonical.
pub fn Find_Improper(Identifier:&str) -> Option<(&'static str, &'static str)> {

	let Bytes = Identifier.as_bytes();

	for (Old, New) in Registry_Mappings
		.iter()
		.chain(Internal_Mappings.iter())
		.chain(All_Caps_Improper.iter())

	{
		let OldBytes = Old.as_bytes();

		let mut Index = 0usize;

		while Index + OldBytes.len() <= Bytes.len() {
			if Bytes[Index..].starts_with(OldBytes)

				&& Valid(Bytes, Index, Index + OldBytes.len(), Old)

			{
				return Some((*Old, *New));
			}

			Index += 1;
		}
	}

	None
}

/// Normalize one identifier with every mapping table until stable.
pub fn Normalize(Identifier:&str) -> String {

	let mut Current = Identifier.to_string();

	for _ in 0..8 {
		let mut Next = Current.clone();

		for (Old, New) in Registry_Mappings
			.iter()
			.chain(Internal_Mappings.iter())
			.chain(All_Caps_Improper.iter())

		{
			Next = Replace(&Next, Old, New);
		}

		if Next == Current {
			break;
		}

		Current = Next;
	}

	Current
}
