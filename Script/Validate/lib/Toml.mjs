/**
 * # Script/Validate/lib/Toml: small dependency-free TOML reader
 *
 * Covers the subset the repository's manifests use: tables (`[a.b]`),
 * array-of-tables (`[[permission]]`), dotted and quoted keys, basic/literal
 * strings (single- and multi-line), booleans, numbers, arrays, inline tables
 * and comments. Duplicate keys throw `TomlError` so a repeated alias or
 * feature is reported instead of silently overwritten.
 *
 * Not supported (throws): dates are kept as strings, and exotic TOML
 * constructs outside the subset above (e.g. hex/octal numbers) are kept as
 * strings rather than decoded. That is deliberate: validators only read
 * string/array/table shapes.
 */

export class TomlError extends Error {
	constructor(Message, Line, Source) {
		super(`${Source ?? "<toml>"}:${Line}: ${Message}`);
		this.name = "TomlError";
		this.line = Line;
	}
}

const BareKey = /[A-Za-z0-9_-]/;
const IntegerPattern = /^[+-]?\d(?:_?\d)*$/;
const FloatPattern = /^[+-]?\d(?:_?\d)*(?:\.\d(?:_?\d)*)?(?:[eE][+-]?\d(?:_?\d)*)?$/;

/**
 * Parse TOML text into plain objects/arrays.
 *
 * @param {string} Input
 * @param {string} [Source] label used in error messages.
 * @returns {Record<string, any>}
 */
export function ParseToml(Input, Source = "<toml>") {
	const Text = Input.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n");
	const Length = Text.length;
	let Pos = 0;
	const Root = {};
	let Current = Root;

	const Line = (At = Pos) => {
		let Number = 1;

		for (let Index = 0; Index < At && Index < Length; Index++) {
			if (Text.charCodeAt(Index) === 10) Number++;
		}

		return Number;
	};

	const Fail = (Message, At = Pos) => {
		throw new TomlError(Message, Line(At), Source);
	};

	const SkipInlineSpaces = () => {
		while (Pos < Length) {
			const Code = Text.charCodeAt(Pos);

			if (Code === 32 || Code === 9) Pos++;
			else break;
		}
	};

	const SkipWhitespaceAndComments = () => {
		while (Pos < Length) {
			const Code = Text.charCodeAt(Pos);

			if (Code === 32 || Code === 9 || Code === 10 || Code === 13) {
				Pos++;
				continue;
			}

			if (Code === 35) {
				while (Pos < Length && Text[Pos] !== "\n") Pos++;

				continue;
			}

			break;
		}
	};

	const ReadEscape = () => {
		// `Pos` points at the character after the backslash.
		const Char = Text[Pos++];

		switch (Char) {
			case "b":
				return "\b";
			case "t":
				return "\t";
			case "n":
				return "\n";
			case "f":
				return "\f";
			case "r":
				return "\r";
			case '"':
				return '"';
			case "\\":
				return "\\";
			case "u":
			case "U": {
				const Width = Char === "u" ? 4 : 8;
				const Hex = Text.slice(Pos, Pos + Width);

				if (!new RegExp(`^[0-9A-Fa-f]{${Width}}$`).test(Hex)) {
					Fail(`invalid \\${Char} escape`);
				}

				Pos += Width;

				return String.fromCodePoint(parseInt(Hex, 16));
			}
			default:
				Fail(`unknown escape \\${Char}`);
		}

		return "";
	};

	const ReadBasicString = () => {
		// `Pos` points at the opening quote.
		Pos++;
		let Out = "";

		while (Pos < Length) {
			const Char = Text[Pos];

			if (Char === '"') {
				Pos++;

				return Out;
			}

			if (Char === "\n") Fail("unterminated basic string");

			if (Char === "\\") {
				Pos++;
				Out += ReadEscape();
				continue;
			}

			Out += Char;
			Pos++;
		}

		return Fail("unterminated basic string");
	};

	const ReadLiteralString = () => {
		Pos++;
		const Start = Pos;

		while (Pos < Length) {
			const Char = Text[Pos];

			if (Char === "'") {
				const Value = Text.slice(Start, Pos);

				Pos++;

				return Value;
			}

			if (Char === "\n") Fail("unterminated literal string");

			Pos++;
		}

		return Fail("unterminated literal string");
	};

	const ReadMultilineBasicString = () => {
		Pos += 3;

		if (Text[Pos] === "\n") Pos++;

		let Out = "";

		while (Pos < Length) {
			if (
				Text[Pos] === '"' &&
				Text[Pos + 1] === '"' &&
				Text[Pos + 2] === '"'
			) {
				Pos += 3;

				return Out;
			}

			const Char = Text[Pos];

			if (Char === "\\") {
				// A backslash at end of line trims following whitespace.
				let Peek = Pos + 1;

				while (Peek < Length && (Text[Peek] === " " || Text[Peek] === "\t")) {
					Peek++;
				}

				if (Text[Peek] === "\n") {
					Pos = Peek;

					while (
						Pos < Length &&
						(Text[Pos] === "\n" ||
							Text[Pos] === " " ||
							Text[Pos] === "\t")
					) {
						Pos++;
					}

					continue;
				}

				Pos++;
				Out += ReadEscape();
				continue;
			}

			Out += Char;
			Pos++;
		}

		return Fail("unterminated multi-line basic string");
	};

	const ReadMultilineLiteralString = () => {
		Pos += 3;

		if (Text[Pos] === "\n") Pos++;

		const Start = Pos;

		while (Pos < Length) {
			if (
				Text[Pos] === "'" &&
				Text[Pos + 1] === "'" &&
				Text[Pos + 2] === "'"
			) {
				const Value = Text.slice(Start, Pos);

				Pos += 3;

				return Value;
			}

			Pos++;
		}

		return Fail("unterminated multi-line literal string");
	};

	const ReadKeyPath = () => {
		const Keys = [];

		for (;;) {
			SkipInlineSpaces();

			const Char = Text[Pos];

			if (Char === '"') {
				Keys.push(ReadBasicString());
			} else if (Char === "'") {
				Keys.push(ReadLiteralString());
			} else {
				const Start = Pos;

				while (Pos < Length && BareKey.test(Text[Pos])) Pos++;

				if (Pos === Start) Fail("expected a key");

				Keys.push(Text.slice(Start, Pos));
			}

			SkipInlineSpaces();

			if (Text[Pos] === ".") {
				Pos++;
				continue;
			}

			break;
		}

		return Keys;
	};

	const Assign = (Table, Keys, Value, At) => {
		let Target = Table;

		for (let Index = 0; Index < Keys.length - 1; Index++) {
			const Key = Keys[Index];

			if (!(Key in Target)) Target[Key] = {};

			const Next = Target[Key];

			if (
				Next === null ||
				typeof Next !== "object" ||
				Array.isArray(Next)
			) {
				Fail(`key '${Key}' is not a table`, At);
			}

			Target = Next;
		}

		const Last = Keys[Keys.length - 1];

		if (Object.prototype.hasOwnProperty.call(Target, Last)) {
			Fail(`duplicate key '${Keys.join(".")}'`, At);
		}

		Target[Last] = Value;
	};

	const ReadArray = () => {
		// `Pos` points at '['.
		Pos++;
		const Items = [];

		for (;;) {
			SkipWhitespaceAndComments();

			if (Pos >= Length) Fail("unterminated array");

			if (Text[Pos] === "]") {
				Pos++;

				return Items;
			}

			Items.push(ReadValue());
			SkipWhitespaceAndComments();

			if (Text[Pos] === ",") {
				Pos++;
				continue;
			}

			if (Text[Pos] === "]") {
				Pos++;

				return Items;
			}

			Fail("expected ',' or ']' in array");
		}
	};

	const ReadInlineTable = () => {
		// `Pos` points at '{'.
		Pos++;
		const Table = {};

		for (;;) {
			SkipWhitespaceAndComments();

			if (Pos >= Length) Fail("unterminated inline table");

			if (Text[Pos] === "}") {
				Pos++;

				return Table;
			}

			const At = Pos;
			const Keys = ReadKeyPath();

			SkipInlineSpaces();

			if (Text[Pos] !== "=") Fail("expected '=' in inline table");

			Pos++;
			const Value = ReadValue();

			Assign(Table, Keys, Value, At);
			SkipWhitespaceAndComments();

			if (Text[Pos] === ",") {
				Pos++;
				continue;
			}

			if (Text[Pos] === "}") {
				Pos++;

				return Table;
			}

			Fail("expected ',' or '}' in inline table");
		}
	};

	const ReadBareValue = () => {
		const Start = Pos;

		while (Pos < Length) {
			const Char = Text[Pos];

			if (
				Char === "," ||
				Char === "]" ||
				Char === "}" ||
				Char === "#" ||
				Char === "\n" ||
				Char === "\r" ||
				Char === " " ||
				Char === "\t"
			) {
				break;
			}

			Pos++;
		}

		const Token = Text.slice(Start, Pos);

		if (Token.length === 0) Fail("expected a value", Start);

		if (Token === "true") return true;

		if (Token === "false") return false;

		if (IntegerPattern.test(Token)) return Number(Token.replaceAll("_", ""));

		if (FloatPattern.test(Token) && /[.eE]/.test(Token)) {
			return Number(Token.replaceAll("_", ""));
		}

		return Token;
	};

	const ReadValue = () => {
		SkipInlineSpaces();

		if (Pos >= Length) Fail("expected a value");

		const Char = Text[Pos];

		if (Char === '"') {
			if (Text[Pos + 1] === '"' && Text[Pos + 2] === '"') {
				return ReadMultilineBasicString();
			}

			return ReadBasicString();
		}

		if (Char === "'") {
			if (Text[Pos + 1] === "'" && Text[Pos + 2] === "'") {
				return ReadMultilineLiteralString();
			}

			return ReadLiteralString();
		}

		if (Char === "[") return ReadArray();

		if (Char === "{") return ReadInlineTable();

		return ReadBareValue();
	};

	const EnsureTable = (Keys, IsArray, At) => {
		let Target = Root;

		for (let Index = 0; Index < Keys.length; Index++) {
			const Key = Keys[Index];
			const Last = Index === Keys.length - 1;

			if (Last && IsArray) {
				if (!(Key in Target)) Target[Key] = [];

				if (!Array.isArray(Target[Key])) {
					Fail(`key '${Key}' is not an array of tables`, At);
				}

				const Entry = {};

				Target[Key].push(Entry);

				return Entry;
			}

			if (!(Key in Target)) Target[Key] = {};

			let Next = Target[Key];

			if (Array.isArray(Next)) Next = Next[Next.length - 1];

			if (
				Next === null ||
				typeof Next !== "object" ||
				Array.isArray(Next)
			) {
				Fail(`key '${Key}' is not a table`, At);
			}

			Target = Next;
		}

		return Target;
	};

	for (;;) {
		SkipWhitespaceAndComments();

		if (Pos >= Length) break;

		const At = Pos;

		if (Text[Pos] === "[") {
			const IsArray = Text[Pos + 1] === "[";

			Pos += IsArray ? 2 : 1;
			const Keys = ReadKeyPath();

			SkipInlineSpaces();

			if (IsArray) {
				if (Text[Pos] !== "]" || Text[Pos + 1] !== "]") {
					Fail("expected ']]' after array-of-tables header", At);
				}

				Pos += 2;
			} else {
				if (Text[Pos] !== "]") {
					Fail("expected ']' after table header", At);
				}

				Pos++;
			}

			Current = EnsureTable(Keys, IsArray, At);
			continue;
		}

		const Keys = ReadKeyPath();

		SkipInlineSpaces();

		if (Text[Pos] !== "=") Fail("expected '=' after key", At);

		Pos++;
		const Value = ReadValue();

		Assign(Current, Keys, Value, At);
		SkipInlineSpaces();

		if (Pos < Length && Text[Pos] === "#") {
			while (Pos < Length && Text[Pos] !== "\n") Pos++;
		}

		if (Pos < Length && Text[Pos] !== "\n") {
			Fail("unexpected text after value", Pos);
		}
	}

	return Root;
}

/**
 * Read a dotted path from parsed TOML. Returns `undefined` when absent.
 */
export function GetPath(Value, ...Keys) {
	let Target = Value;

	for (const Key of Keys) {
		if (
			Target === null ||
			typeof Target !== "object" ||
			Array.isArray(Target)
		) {
			return undefined;
		}

		Target = Target[Key];
	}

	return Target;
}
