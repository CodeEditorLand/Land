//! # Lexicon: the definition compiler for `L`
//!
//! ## What this is
//!
//! `L!` - the lexicon language: granular atoms and the shapes composed from
//! them, in one block:
//!
//! `There` is the declaration span (the item's own `Name.span()` in the block);
//! `Here` is the call-site span (`Call.Name.span()` in `T!`). A refusal is
//! reported at `Here`; a fold error names the path through `There`.
//!
//! ```ignore
//! L! {
//!     atom Key(Key) = quote { #Input.get(#Key) };
//!     atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
//!     atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
//!
//!     shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
//!
//!     shape Digest(Prior, Key) = quote {
//!         ::serde_json::from_slice::<::serde_json::Value>(&#Prior)
//!             .ok()
//!             .and_then(|Each| Each.get(#Key).and_then(::serde_json::Value::as_str).map(|Each| Each.to_string()))
//!             .unwrap_or_default()
//!     };
//! }
//! ```
//!
//! `atom` declares a single-step template with an implicit `#Input` hole; it is
//! not callable, it is composed. `shape` declares a callable lexeme: either a
//! `quote { ... }` template or a pipe of atoms, `Value |> At(Key) |> As_Str`,
//! where the first step is a parameter and each later step receives the
//! previous tokens as `#Input`. A pipe argument that names a shape parameter is
//! passed as a hole (`#Key`); any other argument (a literal, a path, a closure)
//! passes through as written.
//!
//! A pipe step resolves as an atom first, then as a shape: a shape step binds
//! its first parameter to the accumulated input and its remaining parameters
//! to the step's arguments, so shapes fold into shapes recursively until the
//! final shape. A cycle is refused with its path; a fold deeper than 64 is
//! refused.
//!
//! `L! { local atom ...; shape ...; }` is the local form: no tables, no
//! emitters, just `macro_rules! T` with one arm per shape, so a crate can
//! declare its own lexemes without touching the shared lexicon.
//!
//! Each `shape` becomes its emitter function and its descriptor row, with `Id`
//! assigned in declaration order. The generated `quote_spanned!` wrapper owns
//! the arity check, the span and the interpolation of `#Param`.
//!
//! ## Why it exists
//!
//! A proc macro cannot be invoked in the crate that defines it, so the
//! definition compiler lives in its own host crate, below `L`. It is a
//! build-time tool for the library author, not part of the call surface.
//!
//! ## What it refuses
//!
//! - An item that is not `atom Name(..) = quote { .. };` or `shape Name(..) =
//!   quote { .. } | pipe;`.
//! - A pipe whose first step is not a parameter, or that names an unknown atom
//!   or shape.
//! - An atom or shape step with the wrong number of arguments.
//! - A shape that folds into itself (the error names the cycle path), or a fold
//!   deeper than 64.
//! - Any trailing tokens after the last item.

#![allow(non_snake_case, non_upper_case_globals)]

use proc_macro::TokenStream;
use proc_macro2::{
	Group,
	Punct,
	Spacing,
	Span,
	TokenStream as Stream,
	TokenTree,
};
use quote::{ToTokens, quote};
use syn::{
	Expr,
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

/// The deepest shape-of-shapes fold the compiler follows.
const Max_Depth:usize = 64;

/// One step of a pipe: `Atom`, `Atom(Arg, ...)`, or the same for a shape.
struct Step {
	Name:SynIdent,

	Argument:Vec<Expr>,
}

/// The body of an item: a template, or a pipe of atoms and shapes.
enum Body {
	Template(Stream),

	Pipe(Vec<Step>),
}

/// One item: an atom (not callable, composed) or a shape (callable).
struct Declaration {
	Is_Atom:bool,

	Name:SynIdent,

	Parameter:Vec<SynIdent>,

	Body:Body,
}

impl Parse for Declaration {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Kind:SynIdent = Input.parse()?;

		let Is_Atom = match Kind.to_string().as_str() {
			"atom" => true,

			"shape" => false,

			_ => {
				return Err(syn::Error::new(
					Kind.span(),
					"expected `atom` or `shape`",
				));
			},
		};

		let Name:SynIdent = Input.parse()?;

		let mut Parameter:Vec<SynIdent> = Vec::new();

		if Input.peek(syn::token::Paren) {
			let Parameter_Stream;
			syn::parenthesized!(Parameter_Stream in Input);

			while !Parameter_Stream.is_empty() {
				Parameter.push(Parameter_Stream.parse()?);

				if Parameter_Stream.is_empty() {
					break;
				}

				Parameter_Stream.parse::<Token![,]>()?;
			}
		}

		Input.parse::<Token![=]>()?;

		let Body = if Input.peek(SynIdent) && Input.peek2(syn::token::Brace) {
			let Quote:SynIdent = Input.parse()?;

			if Quote != "quote" {
				return Err(syn::Error::new(
					Quote.span(),
					"expected `quote { ... }` or a pipe of atoms and shapes",
				));
			}

			let Brace;
			syn::braced!(Brace in Input);

			let Template:Stream = Brace.parse()?;

			Body::Template(Template)
		} else {
			let mut Step_List:Vec<Step> = Vec::new();

			loop {
				let Name:SynIdent = Input.parse()?;

				let mut Argument:Vec<Expr> = Vec::new();

				if Input.peek(syn::token::Paren) {
					let Content;
					syn::parenthesized!(Content in Input);

					while !Content.is_empty() {
						Argument.push(Content.parse()?);

						if Content.is_empty() {
							break;
						}

						Content.parse::<Token![,]>()?;
					}
				}

				Step_List.push(Step { Name, Argument });

				let Next_Then = if Input.peek(SynIdent) {
					let Fork = Input.fork();

					let Word:SynIdent = Fork.parse()?;

					Word == "Then"
				} else {
					false
				};

				if Input.peek(Token![|]) {
					Input.parse::<Token![|]>()?;

					Input.parse::<Token![>]>()?;
				} else if Next_Then {
					let _:SynIdent = Input.parse()?;
				} else {
					break;
				}
			}

			Body::Pipe(Step_List)
		};

		Input.parse::<Token![;]>()?;

		Ok(Self { Is_Atom, Name, Parameter, Body })
	}
}

/// Every item in one input, with the optional `local` marker.
struct Block {
	Local:bool,

	Entry:Vec<Declaration>,
}

impl Parse for Block {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Local = false;

		if Input.peek(SynIdent) {
			let Fork = Input.fork();

			let Word:SynIdent = Fork.parse()?;

			if Word == "local" {
				let _:SynIdent = Input.parse()?;

				Local = true;
			}
		}

		let mut Output:Vec<Declaration> = Vec::new();

		while !Input.is_empty() {
			Output.push(Input.parse()?);
		}

		Ok(Self { Local, Entry:Output })
	}
}

/// Split the parsed items into the atoms and the shapes (in `Id` order).
fn Split<'A>(
	Entry:&'A [Declaration],
) -> (Vec<Declaration>, Vec<&'A Declaration>) {
	let Atom:Vec<Declaration> = Entry
		.iter()
		.filter(|Each| Each.Is_Atom)
		.map(|Each| {
			Declaration {
				Is_Atom:true,

				Name:Each.Name.clone(),

				Parameter:Each.Parameter.clone(),

				Body:match &Each.Body {
					Body::Template(Template) => {
						Body::Template(Template.clone())
					},

					Body::Pipe(_) => unreachable!(),
				},
			}
		})
		.collect();

	let Shape:Vec<&'A Declaration> =
		Entry.iter().filter(|Each| !Each.Is_Atom).collect();

	(Atom, Shape)
}

/// Build `# Ident` so the generated `quote_spanned!` interpolates the local.
fn Hole(Name:&SynIdent) -> Stream {
	let mut Hash = Punct::new('#', Spacing::Alone);

	Hash.set_span(Span::call_site());

	quote! { #Hash #Name }
}

/// The tokens a pipe passes to a step parameter: a shape parameter becomes a
/// hole (`#Key`), anything else passes through as written.
fn Argument(Value:&Expr, Shape:&Declaration) -> Stream {
	if let Expr::Path(Path) = Value {
		if Path.qself.is_none() && Path.path.segments.len() == 1 {
			let Name = &Path.path.segments[0].ident;

			if Shape.Parameter.iter().any(|Each| Each == Name) {
				return Hole(Name);
			}
		}
	}

	Value.to_token_stream()
}

/// Replace `#Input` and `#Param` holes in a template.
fn Substitute(
	Template:&Stream,
	Input:&Stream,
	Argument:&[(String, Stream)],
) -> Stream {
	let mut Output = Stream::new();

	let mut Cursor = Template.clone().into_iter().peekable();

	while let Some(Token) = Cursor.next() {
		match &Token {
			TokenTree::Punct(Punctuation) if Punctuation.as_char() == '#' => {
				if let Some(TokenTree::Ident(Identifier)) = Cursor.peek() {
					let Name = Identifier.to_string();

					if Name == "Input" {
						Cursor.next();

						Output.extend(Input.clone());

						continue;
					}

					if let Some((_, Replacement)) =
						Argument.iter().find(|(Each, _)| *Each == Name)
					{
						Cursor.next();

						Output.extend(Replacement.clone());

						continue;
					}
				}

				Output.extend(Some(Token));
			},

			TokenTree::Group(Nested) => {
				let Inner = Substitute(&Nested.stream(), Input, Argument);

				let mut New = Group::new(Nested.delimiter(), Inner);

				New.set_span(Nested.span());

				Output.extend(Some(TokenTree::Group(New)));
			},

			_ => Output.extend(Some(Token)),
		}
	}

	Output
}

/// Drop one redundant outer pair of parentheses around an accumulated input.
fn Strip_Paren(Input:&Stream) -> Stream {
	let Tree:Vec<TokenTree> = Input.clone().into_iter().collect();

	if Tree.len() == 1 {
		if let TokenTree::Group(Nested) = &Tree[0] {
			if Nested.delimiter() == proc_macro2::Delimiter::Parenthesis {
				return Nested.stream();
			}
		}
	}

	Input.clone()
}

/// Resolve a block's shapes against its atoms, folding shape steps
/// recursively until atoms and templates produce the tokens.
struct Folder<'A> {
	Atom:&'A [Declaration],

	Shape:&'A [&'A Declaration],
}

impl Folder<'_> {
	/// The template of one shape, composed from atoms and shapes.
	fn Fold(&self, Shape:&Declaration) -> Result<Stream, String> {
		self.Resolve(Shape, &mut Vec::new())
	}

	/// Compose a shape, refusing a cycle by path and a fold beyond the cap.
	fn Resolve(
		&self,
		Shape:&Declaration,
		Stack:&mut Vec<String>,
	) -> Result<Stream, String> {
		let Name = Shape.Name.to_string();

		if Stack.iter().any(|Each| Each == &Name) {
			let mut Path = Stack.clone();

			Path.push(Name.clone());

			return Err(format!(
				"shape `{Name}` folds into itself: {}",
				Path.join(" -> ")
			));
		}

		if Stack.len() >= Max_Depth {
			return Err(format!(
				"shape `{Name}` exceeds the fold depth of {Max_Depth}"
			));
		}

		Stack.push(Name);

		let Output = match &Shape.Body {
			Body::Template(Template) => Ok(Template.clone()),

			Body::Pipe(Step_List) => self.Compose(Shape, Step_List, Stack),
		};

		Stack.pop();

		Output
	}

	/// Compose a pipe of atoms and shapes into one template.
	fn Compose(
		&self,
		Shape:&Declaration,
		Step_List:&[Step],
		Stack:&mut Vec<String>,
	) -> Result<Stream, String> {
		let Some(First) = Step_List.first() else {
			return Err(format!("shape `{}` has an empty pipe", Shape.Name));
		};

		if !First.Argument.is_empty() {
			return Err(format!(
				"pipe of `{}` must start with a parameter, not `{}(...)`",
				Shape.Name, First.Name
			));
		}

		let First_Name = First.Name.to_string();

		if !Shape.Parameter.iter().any(|Each| Each.to_string() == First_Name) {
			return Err(format!(
				"pipe of `{}` must start with a parameter, got `{First_Name}`",
				Shape.Name
			));
		}

		let First_Hole = Hole(&First.Name);

		let mut Accumulator = quote! { ( #First_Hole ) };

		for Step in &Step_List[1..] {
			let Step_Name = Step.Name.to_string();

			if let Some(Atom) = self.Atom.iter().find(|Each| {
				Each.Name == Step.Name
					&& Each.Parameter.len() == Step.Argument.len()
			}) {
				if Atom.Parameter.len() != Step.Argument.len() {
					return Err(format!(
						"atom `{Step_Name}` expects {} arguments, got {}",
						Atom.Parameter.len(),
						Step.Argument.len()
					));
				}

				let Body::Template(Template) = &Atom.Body else {
					unreachable!()
				};

				let Argument_List:Vec<(String, Stream)> = Atom
					.Parameter
					.iter()
					.zip(Step.Argument.iter())
					.map(|(Parameter, Value)| {
						(Parameter.to_string(), Argument(Value, Shape))
					})
					.collect();

				Accumulator =
					Substitute(Template, &Accumulator, &Argument_List);
			} else if let Some(Folded) =
				self.Shape.iter().copied().find(|Each| Each.Name == Step.Name)
			{
				if Folded.Parameter.is_empty() {
					return Err(format!(
						"shape `{Step_Name}` has no parameter to bind the \
						 pipe input"
					));
				}

				let Expected = Folded.Parameter.len() - 1;

				if Step.Argument.len() != Expected {
					return Err(format!(
						"shape `{Step_Name}` expects {Expected} arguments \
						 after the input, got {}",
						Step.Argument.len()
					));
				}

				let Template = self.Resolve(Folded, Stack)?;

				let mut Argument_List:Vec<(String, Stream)> = vec![(
					Folded.Parameter[0].to_string(),
					Strip_Paren(&Accumulator),
				)];

				for (Parameter, Value) in
					Folded.Parameter.iter().skip(1).zip(Step.Argument.iter())
				{
					Argument_List
						.push((Parameter.to_string(), Argument(Value, Shape)));
				}

				Accumulator =
					Substitute(&Template, &Stream::new(), &Argument_List);
			} else {
				return Err(format!(
					"shape `{}` pipes into unknown atom or shape `{Step_Name}`",
					Shape.Name
				));
			}
		}

		Ok(Accumulator)
	}
}

/// The lexicon language: `atom` items (composed, not callable) and `shape`
/// items (callable, in `Id` order), or the `local` form.
///
/// The global form generates `fn Name(Call:&Call) -> Result<Stream, String>`
/// for each shape and `const Shape:&[Shape]`; the invocation site must have
/// `Call`, `Shape`, `Take`, `Stream` and `quote_spanned!` in scope. The local
/// form emits only `macro_rules! T`.
#[proc_macro]
pub fn L(Input:TokenStream) -> TokenStream {
	let Parsed = match syn::parse::<Block>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	if Parsed.Local {
		return Local(Parsed.Entry);
	}

	Global(Parsed.Entry)
}

/// Emit the emitter functions, the descriptor rows and the two consts.
fn Global(Entry:Vec<Declaration>) -> TokenStream {
	let (Atom, Shape) = Split(&Entry);

	let Folder = Folder { Atom:&Atom, Shape:&Shape };

	let mut Atom_Function:Vec<Stream> = Vec::new();

	let mut Atom_Row:Vec<Stream> = Vec::new();

	for Atom in &Atom {
		let Name = &Atom.Name;

		let Name_Text = Name.to_string();

		let Function_Name =
			SynIdent::new(&format!("Atom_{Name_Text}"), Name.span());

		let Parameter = &Atom.Parameter;

		let Count = Parameter.len();

		let Body::Template(Template) = &Atom.Body else {
			unreachable!()
		};

		Atom_Function.push(quote! {
			fn #Function_Name(Input:&Stream, Argument:&[Expr], Span:Span) -> Result<Stream, String> {
				if Argument.len() != #Count {
					return Err(format!(
						"atom `{}` expects {} arguments, got {}",
						#Name_Text,
						#Count,
						Argument.len()
					));
				}

				let [#(#Parameter),*] = Argument else {
					unreachable!()
				};

				Ok(quote_spanned! { Span=> #Template })
			}
		});

		let Parameter_Name:Vec<String> =
			Parameter.iter().map(|Each| Each.to_string()).collect();

		Atom_Row.push(quote! {
			Atom { Name:#Name_Text, Parameter:&[#(#Parameter_Name),*], Emit:#Function_Name }
		});
	}

	let mut Function:Vec<Stream> = Vec::new();

	let mut Row:Vec<Stream> = Vec::new();

	for (Index, Shape) in Shape.iter().enumerate() {
		let Name = &Shape.Name;

		let Name_Text = Name.to_string();

		let Parameter = &Shape.Parameter;

		let Count = Parameter.len();

		let Template = match Folder.Fold(Shape) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(Shape.Name.span(), Why)
					.to_compile_error()
					.into();
			},
		};

		let ID = (Index + 1) as u16;

		Function.push(quote! {
			fn #Name(Call:&Call) -> Result<Stream, String> {
				let [#(#Parameter),*] = Take(Call, #Count)? else {
					unreachable!()
				};

				let Span = Call.Name.span();

				Ok(quote_spanned! { Span=> #Template })
			}
		});

		let Parameter_Name:Vec<String> =
			Parameter.iter().map(|Each| Each.to_string()).collect();

		let Composition = match &Shape.Body {
			Body::Template(_) => String::from("template"),

			Body::Pipe(Step_List) => {
				Step_List
					.iter()
					.map(|Step| {
						let Argument:Vec<String> = Step
							.Argument
							.iter()
							.map(|Each| Each.to_token_stream().to_string())
							.collect();

						if Argument.is_empty() {
							Step.Name.to_string()
						} else {
							format!("{}({})", Step.Name, Argument.join(", "))
						}
					})
					.collect::<Vec<String>>()
					.join(" |> ")
			},
		};

		Row.push(quote! {
			Shape {
				ID:#ID,
				Name:#Name_Text,
				Parameter:&[#(#Parameter_Name),*],
				Composition:#Composition,
				Emit:#Name,
			}
		});
	}

	quote! {
		#(#Atom_Function)*

		#(#Function)*

		const Atom:&[Atom] = &[#(#Atom_Row),*];

		const Shape:&[Shape] = &[#(#Row),*];
	}
	.into()
}

/// Turn `#Param` holes into `$Param` macro metavariables.
fn Dollarize(Template:&Stream) -> Stream {
	let mut Output = Stream::new();

	let mut Cursor = Template.clone().into_iter().peekable();

	while let Some(Token) = Cursor.next() {
		match &Token {
			TokenTree::Punct(Punctuation) if Punctuation.as_char() == '#' => {
				if let Some(TokenTree::Ident(Identifier)) = Cursor.peek() {
					let mut Dollar = Punct::new('$', Spacing::Alone);

					Dollar.set_span(Punctuation.span());

					Output.extend(Some(TokenTree::Punct(Dollar)));

					Output.extend(Some(TokenTree::Ident(Identifier.clone())));

					Cursor.next();

					continue;
				}

				Output.extend(Some(Token));
			},

			TokenTree::Group(Nested) => {
				let Inner = Dollarize(&Nested.stream());

				let mut New = Group::new(Nested.delimiter(), Inner);

				New.set_span(Nested.span());

				Output.extend(Some(TokenTree::Group(New)));
			},

			_ => Output.extend(Some(Token)),
		}
	}

	Output
}

/// Emit a `macro_rules! T` template for the declared shapes: no tables, no
/// emitters, just `T!` with one arm per shape, so a local crate can write
/// `T!(Text_At(Parameter, "key", ""))` without touching the shared lexicon.
fn Local(Entry:Vec<Declaration>) -> TokenStream {
	let (Atom, Shape) = Split(&Entry);

	let Folder = Folder { Atom:&Atom, Shape:&Shape };

	let Dollar = Punct::new('$', Spacing::Alone);

	let mut Arm:Vec<Stream> = Vec::new();

	for Shape in &Shape {
		let Name = &Shape.Name;

		let Parameter = &Shape.Parameter;

		let Template = match Folder.Fold(Shape) {
			Ok(Each) => Each,

			Err(Why) => {
				return syn::Error::new(Shape.Name.span(), Why)
					.to_compile_error()
					.into();
			},
		};

		let Parameter_Pattern:Vec<Stream> = Parameter
			.iter()
			.map(|Each| quote! { #Dollar #Each : expr })
			.collect();

		let Pattern = quote! { ( #Name ( #(#Parameter_Pattern),* ) ) };

		let Body = Dollarize(&Template);

		Arm.push(quote! { #Pattern => { #Body }; });
	}

	quote! {
		#[allow(unused_macros)]
		macro_rules! T {
			#(#Arm)*
		}
	}
	.into()
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Fold one named shape from a block written as source.
	fn Fold(Source:&str, Name:&str) -> Result<Stream, String> {
		let Parsed = syn::parse_str::<Block>(Source).expect("parses");

		let (Atom, Shape) = Split(&Parsed.Entry);

		let Folder = Folder { Atom:&Atom, Shape:&Shape };

		let Some(Found) =
			Shape.iter().copied().find(|Each| Each.Name.to_string() == Name)
		else {
			panic!("no shape `{Name}`");
		};

		Folder.Fold(Found)
	}

	#[test]
	fn a_shape_folds_into_a_shape() {
		let Source = r#"
			atom Key(Key) = quote { #Input.get(#Key) };
			atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
			atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
			atom Genic = quote { #Input.to_string() };
			shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
			shape Flat(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback) |> Genic;
			shape Folded(Value, Key, Fallback) = Value |> Texted(Key, Fallback) |> Genic;
		"#;

		let Flat = Fold(Source, "Flat").expect("flat folds");

		let Folded = Fold(Source, "Folded").expect("folded folds");

		assert_eq!(Flat.to_string(), Folded.to_string());
	}

	#[test]
	fn a_then_pipe_folds_like_the_bar_pipe() {
		let Source = r#"
			atom Key(Key) = quote { #Input.get(#Key) };
			atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
			atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
			shape Bar(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
			shape Then_(Value, Key, Fallback) = Value Then Key(Key) Then Texted Then Or(Fallback);
		"#;

		let Bar = Fold(Source, "Bar").expect("bar folds");

		let Then_ = Fold(Source, "Then_").expect("then folds");

		assert_eq!(Bar.to_string(), Then_.to_string());
	}

	#[test]
	fn a_cycle_is_refused_by_path() {
		let Source = r#"
			atom Key(Key) = quote { #Input.get(#Key) };
			shape A(X) = X |> B;
			shape B(X) = X |> A;
		"#;

		let Why = Fold(Source, "A").expect_err("refused");

		assert!(Why.contains("folds into itself"), "{Why}");

		assert!(Why.contains("A -> B -> A"), "{Why}");
	}

	#[test]
	fn a_fold_deeper_than_64_is_refused() {
		let mut Source =
			String::from("atom Key(Key) = quote { #Input.get(#Key) };\n");

		for Index in 0..80 {
			Source.push_str(&format!(
				"shape S{Index}(X) = X |> S{};\n",
				Index + 1
			));
		}

		Source.push_str("shape S80(X) = X |> Key(\"k\");\n");

		let Why = Fold(&Source, "S0").expect_err("refused");

		assert!(Why.contains("fold depth"), "{Why}");
	}
}
