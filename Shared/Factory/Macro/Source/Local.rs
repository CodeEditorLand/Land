//! # Local: generic local-lexeme expansion
//!
//! ## What this is
//!
//! One proc macro for every local lexicon: `Local!(V, Alias_Text(...))` reads
//! the calling crate's `L! { local V ... }` block and expands the call with
//! the call-site shape-name span, so rust-analyzer can map the click through
//! the expansion just like `T!`.
//!
//! Step 1: named `quote { ... }` shapes only; pipes and atom composition come
//! next, and the parser/folder will be condensed into the Lexicon library.
//!
//! ## Why it exists
//!
//! `macro_rules! V` keeps definition-site spans on its template tokens and
//! never emits the arm's shape name, so `Alias_Text` has nothing to map.
//! A proc macro can stamp the template with the call-site name span.
//!
//! ## What it refuses
//!
//! - A call that is not `Name(Arg, ...)`.
//! - A local lexicon file with no matching `local <Name>` block.
//! - An unknown shape or wrong arity.

use proc_macro::TokenStream;
use proc_macro2::{
	Group as Pm_Group, Ident as Pm_Ident, Literal as Pm_Literal,
	Punct as Pm_Punct, Span, TokenStream as Stream, TokenTree as Pm_Tree,
};
use quote::{ToTokens, quote};
use syn::{
	Expr, Ident as SynIdent, Token,
	parse::{Parse, ParseStream},
	punctuated::Punctuated,
};

/// Expand one local lexeme call.
pub(crate) fn Fn(Input:TokenStream) -> TokenStream {
	let Stream = Stream::from(Input);

	match Expand(Stream) {
		Ok(Output) => Output.into(),

		Err(Why) => {
			let Literal = Pm_Literal::string(&Why);

			quote! { compile_error!(#Literal) }.into()
		},
	}
}

fn Expand(Stream:Stream) -> Result<Stream, String> {
	let Request:Request = syn::parse2(Stream).map_err(|Why| Why.to_string())?;

	let Table = Local_Table(&Request.Name.to_string())?;

	let Call:Call = syn::parse2(Request.Body).map_err(|Why| Why.to_string())?;

	let Shape = Table
		.Shape
		.into_iter()
		.find(|Each| Each.Name == Call.Name.to_string())
		.ok_or_else(|| format!("unknown local shape `{}`", Call.Name))?;

	if Shape.Parameter.len() != Call.Argument.len() {
		return Err(format!(
			"shape `{}` expects {} arguments, got {}",
			Shape.Name,
			Shape.Parameter.len(),
			Call.Argument.len()
		));
	}

	let Mutations:Vec<(String, Stream)> = Shape
		.Parameter
		.iter()
		.zip(Call.Argument.iter())
		.map(|(Param, Arg)| (Param.clone(), Arg.to_token_stream()))
		.collect();

	let Span = Call.Name.span();

	Substitute(&Shape.Template, &Mutations, Span)
}

struct Request {
	Name:SynIdent,

	Body:Stream,
}

impl Parse for Request {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:SynIdent = Input.parse()?;

		Input.parse::<Token![,]>()?;

		let Body:Stream = Input.parse()?;

		Ok(Self { Name, Body })
	}
}

struct Call {
	Name:SynIdent,

	Argument:Vec<Expr>,
}

impl Parse for Call {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:SynIdent = Input.parse()?;

		let Content;

		syn::parenthesized!(Content in Input);

		let Argument = Punctuated::<Expr, Token![,]>::parse_terminated(&Content)?
			.into_iter()
			.collect();

		if !Input.is_empty() {
			return Err(Input.error("local call takes `Name(Arg, ...)`"));
		}

		Ok(Self { Name, Argument })
	}
}

struct Local_Table {
	Shape:Vec<Local_Shape>,
}

struct Local_Shape {
	Name:String,

	Parameter:Vec<String>,

	Template:Stream,
}

fn Local_Table(Name:&str) -> Result<Local_Table, String> {
	let Root = std::env::var("CARGO_MANIFEST_DIR")
		.map_err(|Why| format!("FactoryMacro::Local! needs CARGO_MANIFEST_DIR: {Why}"))?;

	let Candidates = [
		"Configuration/Source/Template.rs",
		"Source/Template.rs",
		"Configuration/Source/Lexeme.rs",
		"Source/Lexeme.rs",
	];

	let mut Seen:Vec<String> = Vec::new();

	for Relative in Candidates {
		let At = std::path::Path::new(&Root).join(Relative);

		if !At.is_file() {
			continue;
		}

		Seen.push(Relative.to_string());

		let Source = std::fs::read_to_string(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		if let Some(Table) = Find_Table(&Source, Name)? {
			return Ok(Table);
		}
	}

	Err(format!(
		"FactoryMacro::Local! found no local `L! {{ local {Name} ... }}` block (looked in: {})",
		match Seen.is_empty() {
			true => String::from("none present"),

			false => Seen.join(", "),
		}
	))
}

fn Find_Table(Source:&str, Name:&str) -> Result<Option<Local_Table>, String> {
	let Stream:Stream = Source
		.parse()
		.map_err(|Why| format!("local lexicon lex error: {Why}"))?;

	let Tokens:Vec<Pm_Tree> = Stream.into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Is_L = matches!(&Tokens[Index], Pm_Tree::Ident(Each) if Each == "L");

		let Is_Bang = matches!(Tokens.get(Index + 1), Some(Pm_Tree::Punct(Each)) if Each.as_char() == '!');

		if Is_L && Is_Bang {
			if let Some(Pm_Tree::Group(Group)) = Tokens.get(Index + 2) {
				let Block:Local_Block = syn::parse2(Group.stream())
					.map_err(|Why| format!("local lexicon parse error: {Why}"))?;

				if Block.Name.as_deref() == Some(Name) {
					return Ok(Some(Local_Table {
						Shape:Block.Shape,
					}));
				}

				Index += 3;

				continue;
			}
		}

		Index += 1;
	}

	Ok(None)
}

struct Local_Block {
	Name:Option<String>,

	Shape:Vec<Local_Shape>,
}

impl Parse for Local_Block {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Local:SynIdent = Input.parse()?;

		if Local != "local" {
			return Err(Input.error("expected `local`"));
		}

		let mut Name:Option<String> = None;

		if Input.peek(SynIdent) {
			let Fork = Input.fork();

			let Word:SynIdent = Fork.parse()?;

			let Word_Text = Word.to_string();

			if Word_Text != "atom" && Word_Text != "shape" {
				let Name_Ident:SynIdent = Input.parse()?;

				Name = Some(Name_Ident.to_string());
			}
		}

		let mut Shape:Vec<Local_Shape> = Vec::new();

		while !Input.is_empty() {
			let Kind:SynIdent = Input.parse()?;

			let Kind_Text = Kind.to_string();

			if Kind_Text != "shape" && Kind_Text != "atom" {
				return Err(Input.error("expected `shape` or `atom`"));
			}

			let Shape_Name:SynIdent = Input.parse()?;

			let mut Parameter:Vec<String> = Vec::new();

			if Input.peek(syn::token::Paren) {
				let Content;

				syn::parenthesized!(Content in Input);

				while !Content.is_empty() {
					let Param:SynIdent = Content.parse()?;

					Parameter.push(Param.to_string());

					if Content.is_empty() {
						break;
					}

					Content.parse::<Token![,]>()?;
				}
			}

			Input.parse::<Token![=]>()?;

			let Quote:SynIdent = Input.parse()?;

			if Quote != "quote" {
				return Err(Input.error(
					"step 1 supports `quote { ... }` local shapes only",
				));
			}

			let Content;

			syn::braced!(Content in Input);

			let Template:Stream = Content.parse()?;

			Input.parse::<Token![;]>()?;

			if Kind_Text == "shape" {
				Shape.push(Local_Shape {
					Name:Shape_Name.to_string(),

					Parameter,

					Template,
				});
			}
		}

		Ok(Self { Name, Shape })
	}
}

fn Substitute(
	Template:&Stream,
	Mutations:&[(String, Stream)],
	Span:Span,
) -> Result<Stream, String> {
	let Tokens:Vec<Pm_Tree> = Template.clone().into_iter().collect();

	let mut Output = Stream::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if let Pm_Tree::Punct(Punct) = &Tokens[Index] {
			if Punct.as_char() == '#' {
				if let Some(Pm_Tree::Ident(Ident)) = Tokens.get(Index + 1) {
					let Name = Ident.to_string();

					if let Some((_, Value)) = Mutations.iter().find(|(Each, _)| *Each == Name)
					{
						Output.extend(Value.clone());

						Index += 2;

						continue;
					}
				}
			}
		}

		match &Tokens[Index] {
			Pm_Tree::Group(Group) => {
				let Inner = Substitute(&Group.stream(), Mutations, Span)?;

				let mut New = Pm_Group::new(Group.delimiter(), Inner);

				New.set_span(Span);

				Output.extend(Some(Pm_Tree::Group(New)));
			},

			Each => {
				let mut Token = Each.clone();

				Token.set_span(Span);

				Output.extend(Some(Token));
			},
		}

		Index += 1;
	}

	Ok(Output)
}
