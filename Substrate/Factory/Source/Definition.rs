//! # Factory::Definition: the shared lexicon
//!
//! ## Contract
//!
//! - The canonical `L!` block MUST declare Factory's granular atoms and
//!   callable shapes as data compiled through `Lexical` by `Factory::Global`
//!   and `Lexeme::T!`.
//! - An item outside the `L!` grammar MUST be refused by
//!   `Lexical::Declare::Block`; a shape folding into itself or deeper than 64
//!   MUST be refused by `Lexical::Declare::Folder`.
//!
//! ## Limits
//!
//! - One declaration keeps proc macro, library expander and build-time emitter
//!   on the same atoms and shapes.
//! - Data only; no compiled module here.

//! The shared lexicon: granular atoms and the shapes composed from them.
//!
//! This file is data, not a compiled module: `Factory::Lexical` reads it with
//! `include_str!` and `Lexical::Pipeline::Compile` parses the `L!` block.

L! {
	// --- granular atoms: one step each -------------------------------------
	atom Key(Key) = quote { #Input.get(#Key) };

	// Nested JSON read: `#Input.and_then(|Each| Each.get(#Key))`.
	atom Child(Key) = quote { #Input.and_then(|Each| Each.get(#Key)) };

	atom First = quote { #Input.first() };

	atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };

	atom Str = quote { #Input.as_str() };

	atom Numbered = quote { #Input.and_then(::serde_json::Value::as_u64) };

	atom Signed = quote { #Input.and_then(::serde_json::Value::as_i64) };

	atom Flagged = quote { #Input.and_then(::serde_json::Value::as_bool) };

	atom Listed = quote { #Input.and_then(::serde_json::Value::as_array) };

	// A JSON array value: `#Input.as_array()` (no Option wrapper).
	atom Arrayed = quote { #Input.as_array() };

	atom Objected = quote { #Input.and_then(::serde_json::Value::as_object) };

	atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

	atom Default = quote { #Input.unwrap_or_default() };

	atom Null = quote { #Input.unwrap_or(::serde_json::Value::Null) };

	atom Genic = quote { #Input.to_string() };

	// Lossy path/Cow to owned String: `#Input.to_string_lossy().to_string()`.
	atom Lossy = quote { #Input.to_string_lossy().to_string() };

	atom Clone = quote { #Input.cloned() };

	atom Ok = quote { #Input.ok() };

	atom Require(Message) = quote {
		#Input.ok_or_else(|| ::std::string::String::from(#Message))
	};

	atom Map(Fn) = quote { #Input.map(#Fn) };

	atom Text = quote { #Input.map_err(|Each| format!("{Each}")) };

	atom Context(Message) = quote {
		#Input.map_err(|__Context_Cause| {
			format!("{}: {}", #Message, __Context_Cause)
		})
	};

	atom Lock = quote { #Input.lock().unwrap_or_else(|Each| Each.into_inner()) };

	atom Read = quote { #Input.read().unwrap_or_else(|Each| Each.into_inner()) };

	atom Write = quote { #Input.write().unwrap_or_else(|Each| Each.into_inner()) };

	atom Context_Anyhow(Message) = quote {
		#Input.map_err(|Each| ::anyhow::Error::new(Each).context(#Message))
	};

	atom Require_Anyhow_New(Message) = quote {
		#Input.ok_or_else(|| ::anyhow::anyhow!(#Message))
	};

	atom Require_With(Fn) = quote { #Input.ok_or_else(#Fn) };

	atom Or_Else(Fn) = quote { #Input.or_else(#Fn) };

	atom Parent = quote { #Input.parent() };

	atom Up = quote { #Input.and_then(|Each| Each.parent()) };

	atom Name = quote { #Input.file_name().and_then(|Each| Each.to_str()) };

	atom Extension = quote { #Input.extension().and_then(|Each| Each.to_str()) };

	atom Since(Time) = quote { #Input.duration_since(#Time) };

	atom Second = quote { #Input.as_secs() };

	atom Iterate = quote { #Input.iter() };

	atom Into = quote { #Input.into_iter() };

	atom Collect = quote { #Input.collect() };

	atom Filtered(Predicate) = quote { #Input.filter(#Predicate) };

	atom Filtered_Map(Fn) = quote { #Input.filter_map(#Fn) };

	atom Count = quote { #Input.count() };

	// --- shapes: the callable lexemes, composed from the atoms -------------
	shape Texted(Value, Key, Fallback) =
		Value |> Key(Key) |> Texted |> Or(Fallback);

	shape Owned(Value, Key, Fallback) =
		Value |> Key(Key) |> Texted |> Or(Fallback) |> Genic;

	shape Lossy(Value) = Value |> Lossy;

	shape Numbered(Value, Key, Fallback) =
		Value |> Key(Key) |> Numbered |> Or(Fallback);

	shape Flagged(Value, Key, Fallback) =
		Value |> Key(Key) |> Flagged |> Or(Fallback);

	shape Signed(Value, Key) = Value |> Key(Key) |> Signed;

	// Digest keeps the owned conversion inside the closure (borrow law): one
	// template, not a pipe across the temporary `Value`.
	shape Digest(Prior, Key) = quote {
		::serde_json::from_slice::<::serde_json::Value>(&#Prior)
			.ok()
			.and_then(|Each| {
				Each.get(#Key)
					.and_then(::serde_json::Value::as_str)
					.map(|Each| Each.to_string())
			})
			.unwrap_or_default()
	};

	shape Locked(Cell) = Cell |> Lock;

	shape Since(Time) = Time |> Since(::std::time::UNIX_EPOCH) |> Default |> Second;

	shape Head(Item, Message) = Item |> First |> Texted |> Require(Message);

	shape Valued(Value, At) = Value |> Key(At) |> Clone |> Null;

	// A scalar parameter arrives either as a bare string or under a field.
	shape Text_Value(Value, Key) = quote {
		(#Value)
			.as_str()
			.or_else(|| (#Value).get(#Key).and_then(::serde_json::Value::as_str))
			.unwrap_or("")
	};

	// A path parameter arrives either as a bare string or as `{ "path": ... }`.
	shape Path_Value(Value) = Value |> Text_Value("path");

	// A URI parameter arrives as `{ "uri": "file://..." }` or as a bare
	// string. A `file:` URL is decoded to a filesystem path (percent escapes,
	// the Windows `/C:/...` drive form, a `localhost` or UNC host and the
	// query/fragment dropped); any other text is already a path or an opaque
	// URI and passes through unchanged.
	shape URI_Value(Value) = quote {
		{
			let Input = #Value;

			let Text = Input
				.as_str()
				.or_else(|| Input.get("uri").and_then(::serde_json::Value::as_str))
				.unwrap_or("");

			let File = Text
				.get(..5)
				.is_some_and(|Prefix| Prefix.eq_ignore_ascii_case("file:"));

			match File {
				false => Text.to_string(),

				true => {
					let Raw = &Text[5..];

					let (Host, Path) = match Raw.strip_prefix("//") {
						Some(Rest) => match Rest.find('/') {
							Some(At) => (&Rest[..At], &Rest[At..]),

							None => (Rest, ""),
						},

						None => ("", Raw),
					};

					let Path = match Path.find(|Ch| Ch == '?' || Ch == '#') {
						Some(At) => &Path[..At],

						None => Path,
					};

					let Decode = |Text:&str| -> String {
						let Bytes = Text.as_bytes();

						let mut Out:Vec<u8> = Vec::with_capacity(Bytes.len());

						let mut Index = 0usize;

						while Index < Bytes.len() {
							if Bytes[Index] == b'%' && Index + 2 < Bytes.len() {
								let High = (Bytes[Index + 1] as char).to_digit(16);

								let Low = (Bytes[Index + 2] as char).to_digit(16);

								if let (Some(High), Some(Low)) = (High, Low) {
									Out.push((High * 16 + Low) as u8);

									Index += 3;

									continue;
								}
							}

							Out.push(Bytes[Index]);

							Index += 1;
						}

						String::from_utf8_lossy(&Out).into_owned()
					};

					let Host = Decode(Host);

					let Path = Decode(Path);

					match ::std::path::MAIN_SEPARATOR == '\\' {
						true => match Host.is_empty()

							|| Host.eq_ignore_ascii_case("localhost")

						{
							true => {
								let Drive = Path.as_bytes();

								match Drive.len() >= 3
									&& Drive[0] == b'/'
									&& Drive[1].is_ascii_alphabetic()

									&& Drive[2] == b':'
								{
									true => Path[1..].replace('/', "\\"),

									false => Path.replace('/', "\\"),
								}
							},

							false => format!(
								"\\\\{}\\{}",

								Host,

								Path.trim_start_matches('/').replace('/', "\\")
							),
						},

						false => Path,
					}
				},
			}
		}
	};

	// A text field may itself be `{ "value": "..." }`; read either shape.
	shape Text_Nested(Value, Key) = quote {
		(#Value)
			.get(#Key)
			.and_then(|Each| Each.get("value").or(Some(Each)))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or("")
	};

	shape Parented(Path) = Path |> Parent |> Up;

	shape Try(Value) = Value |> Text;

	shape Or_Map(Value, Fn, Fallback) = Value |> Map(Fn) |> Or(Fallback);

	shape Keyed(Table) =
		Table |> Iterate |> Text |> Map(|Rows| Rows
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect());

	shape Identified(Value) =
		Value |> Default |> Into |> Map(|Each| Each.ID) |> Collect;

	shape Spanned(Value, Format, Arg) = quote {
		(#Value).map_err(|Problem| format!(#Format, #Arg, Problem))
	};

	shape Texted_List(Item) = Item |> Iterate |> Map(|Each| Each.to_string()) |> Collect;

	// A JSON byte array (`[0..255]`) becomes `Vec<u8>`; anything else is empty.
	shape Bytes(Value, Key) = quote {
		(#Value)
			.get(#Key)
			.and_then(::serde_json::Value::as_array)
			.map(|A| A.iter().filter_map(|B| B.as_u64().map(|N| N as u8)).collect())
			.unwrap_or_default()
	};

	shape Keyed_List(Item) = Item |> Iterate |> Map(|Each| Each.Key()) |> Collect;

	shape Name(Path) = Path |> Name;

	shape Extension(Path) = Path |> Extension;

	shape Or(Value, Fallback) = Value |> Or(Fallback);

	shape Default(Value) = Value |> Default;

	shape Lift(Value) = Value |> Ok;

	shape Require(Value, Message) = Value |> Require(Message);

	shape Context(Value, Message) = Value |> Context(Message);

	shape Context_Anyhow(Value, Message) = Value |> Context_Anyhow(Message);

	shape Require_Anyhow_New(Value, Message) = Value |> Require_Anyhow_New(Message);

	shape Require_With(Value, Fn) = Value |> Require_With(Fn);

	shape Or_Else(Value, Fn) = Value |> Or_Else(Fn);

	shape Read(Value) = Value |> Read;

	shape Write(Value) = Value |> Write;

	shape Mapped(Item, Fn) = Item |> Iterate |> Map(Fn) |> Collect;

	shape Mapped_Into(Item, Fn) = Item |> Into |> Map(Fn) |> Collect;

	shape Counted(Item, Predicate) = Item |> Iterate |> Filtered(Predicate) |> Count;

	// Anyhow policy: crates that return `anyhow::Result` keep their message
	// and wrap the error as an `anyhow::Error` instead of a formatted String.
	shape Try_Anyhow(Value, Message) = quote {
		(#Value).map_err(|Each| ::anyhow::anyhow!(#Message, Each))
	};

	shape Require_Anyhow(Value, Message) = quote {
		(#Value).ok_or_else(|| ::anyhow::anyhow!(#Message))
	};

	// A field that arrives under two names (camelCase / snake_case, or
	// PascalCase / camelCase): read the first present, then the second.
	shape Alias_Text(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
	};

	shape Alias_Owned(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
			.to_string()
	};

	shape Alias_Number(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_u64)
			.unwrap_or(#Fallback)
	};

	shape Alias_Valued(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.cloned()
			.unwrap_or(#Fallback)
	};

	// --- control flow: the statement shapes reused across Elements ---------

	// `match Value { Ok(Name) => Name, Err(Err_Name) => Body }`
	shape Take_Ok(Value, Name, Err_Name, Body) = quote {
		match (#Value) {
			Ok(#Name) => #Name,

			Err(#Err_Name) => #Body
		}
	};

	// `match Value { Ok(Name) => Name, Err(Err_Name) => Error }`
	shape Take_Ok_Or(Value, Name, Err_Name, Error) = quote {
		match (#Value) {
			Ok(#Name) => #Name,

			Err(#Err_Name) => #Error
		}
	};

	// `match Value { Some(Name) => Name, None => None_Value }`
	shape Take_Some_Or(Value, Name, None_Value) = quote {
		match (#Value) {
			Some(#Name) => #Name,

			None => #None_Value
		}
	};

	// `{ let Some(Name) = Value else Else; Name }`
	shape Let_Some(Value, Name, Else) = quote {
		{
			let Some(#Name) = (#Value) else #Else;

			#Name
		}
	};

	// `while let Some(Name) = Value Body`
	shape While_Some(Value, Name, Body) = quote {
		while let Some(#Name) = (#Value) #Body
	};

	// `if !(Cond) { return Err(Value); }`
	shape Guard(Cond, Value) = quote {
		if !(#Cond) {
			return Err(#Value);
		}
	};

	// Best-effort side effect: run a fallible expression for its effect, hand
	// any `Err` to `Handler`, and discard both values. The failure never
	// propagates and the `Ok` value is ignored, so a best-effort call site
	// states its one error policy instead of hand-writing the `if let Err`
	// match. `Handler` receives the error by value and may be any callable
	// (for example `|Error| dev_log!(...)`).
	shape Best_Effort(Value, Handler) = quote {
		if let Err(Problem) = (#Value) {
			(#Handler)(Problem);
		}
	};
}
