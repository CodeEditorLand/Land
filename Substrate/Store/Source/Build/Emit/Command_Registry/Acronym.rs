//! # LibraryStore::Build::Emit::Command_Registry::Acronym: acronym casing for generated command identifiers

/// Normalise acronym segments in one generated command identifier.
pub fn Fn(Name:&str) -> String {

	const ACRONYMS:&[(&str, &str)] = &[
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

	let mut Current = Name.to_string();

	for (Old, New) in ACRONYMS {
		if !Current.contains(Old) {
			continue;
		}

		let Bytes = Current.as_bytes();

		let OldBytes = Old.as_bytes();

		let mut Out = String::new();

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

			let Character = Current[Index..].chars().next().unwrap();

			Out.push(Character);

			Index += Character.len_utf8();
		}

		Current = Out;
	}

	Current
}

/// Whether the acronym occurrence ends at an identifier boundary.
fn Valid(Bytes:&[u8], Index:usize, End:usize, Old:&str) -> bool {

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
