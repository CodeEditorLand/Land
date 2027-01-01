//! # Hosted::Code::Table: ordered generated table rows over a shared string pool
//!
//! ## Contract
//!
//! - `Table` holds typed columns (text, unsigned, flag or text list) and
//!   ordered rows; `Add_Column`/`Add_Row` validate column arity and cell kind,
//!   `Sort` orders rows deterministically by their cell values, and `Count` is
//!   the row count.
//! - `Render(Build_Name, Tuple_Type) -> Result<TokenStream, String>` emits the
//!   `quote!` tokens of one generated table: the shared `STRINGS` pool, the
//!   packed column declarations, the `const fn Text` decoder for text columns
//!   and `const fn <Build_Name>() -> [<Tuple_Type>; Count]`; the caller
//!   composes those tokens into one Rust file through `Try_Pretty`/`Render`.
//! - Text columns are packed as `u16` indices into the shared pool; text-list
//!   columns stay literal `&'static [&'static str]` row arrays; no manual
//!   `push_str` source text is produced.
//! - `MUST` refuse a row whose cell count or kind disagrees with the columns,
//!   an empty column set, an unparseable tuple type and a pool above `u16::MAX`
//!   entries.
//!
//! ## Limits
//!
//! - Schema-free projection rows only; row derivation, validation and naming of
//!   the public `ALL`/lookup items stay with the owning generator.
//! - Numeric columns are `u64`, flags are `bool` and text lists are `&'static
//!   [&'static str]`; other column types use a typed generator projection.

/// One typed table cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cell {
	/// One pooled string value.
	Text(String),

	/// One unsigned integer value.
	Unsigned(u64),

	/// One boolean flag value.
	Flag(bool),

	/// One inline list of string values.
	Text_List(Vec<String>),
}

/// One table column kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column_Kind {
	/// A string packed into the shared `STRINGS` pool.
	Text,

	/// An unsigned integer column.
	Unsigned,

	/// A boolean flag column.
	Flag,

	/// A literal string-list column.
	Text_List,
}

/// One ordered generated table backed by a shared string pool.
#[derive(Debug, Default)]
pub struct Table {
	Columns: Vec<(String, Column_Kind)>,

	Rows: Vec<Vec<Cell>>,
}

impl Table {
	/// An empty table with no columns and no rows.
	pub fn New() -> Self { Self { Columns: Vec::new(), Rows: Vec::new() } }

	/// Append one named column of the given kind.
	pub fn Add_Column(&mut self, Name: &str, Kind: Column_Kind) {
		self.Columns.push((Name.to_string(), Kind));
	}

	/// Append one row after validating its arity and cell kinds.
	pub fn Add_Row(&mut self, Cells: Vec<Cell>) -> Result<(), String> {
		if Cells.len() != self.Columns.len() {
			return Err(format!(
				"table row has {} cells for {} columns",
				Cells.len(),
				self.Columns.len()
			));
		}

		for (Index, (Cell, (Name, Kind))) in
			Cells.iter().zip(self.Columns.iter()).enumerate()
		{
			let Matched = match (Cell, Kind) {
				(Cell::Text(_), Column_Kind::Text) => true,

				(Cell::Unsigned(_), Column_Kind::Unsigned) => true,

				(Cell::Flag(_), Column_Kind::Flag) => true,

				(Cell::Text_List(_), Column_Kind::Text_List) => true,

				_ => false,
			};

			if !Matched {
				return Err(format!(
					"table column `{Name}` cell {Index} has the wrong kind"
				));
			}
		}

		self.Rows.push(Cells);

		Ok(())
	}

	/// Sort rows deterministically by their cell values.
	pub fn Sort(&mut self) { self.Rows.sort(); }

	/// The number of table rows.
	pub fn Count(&self) -> usize { self.Rows.len() }

	/// Emit the pool, packed columns, `Text` decoder and `Build_*` const fn.
	pub fn Render(
		&self,

		Build_Name: &str,

		Tuple_Type: &str,
	) -> Result<TokenStream, String> {
		if self.Columns.is_empty() {
			return Err(String::from("table needs at least one column"));
		}

		let Tuple = syn::parse_str::<syn::Type>(Tuple_Type).map_err(|Why| {
			format!("table tuple type `{Tuple_Type}` does not parse: {Why}")
		})?;

		let Count = self.Rows.len();

		let mut Pool = Pool::Empty();

		let mut Column_Tokens: Vec<TokenStream> = Vec::new();

		let mut Accessors: Vec<TokenStream> = Vec::new();

		let mut Defaults: Vec<TokenStream> = Vec::new();

		let mut Has_Text = false;

		for (Position, (Name, Kind)) in self.Columns.iter().enumerate() {
			let Ident =
				proc_macro2::Ident::new(Name, proc_macro2::Span::call_site());

			match Kind {
				Column_Kind::Text => {
					Has_Text = true;

					let Values: Vec<String> = self
						.Rows
						.iter()
						.map(|Row| {
							match &Row[Position] {
								Cell::Text(Text) => Text.clone(),
								_ => String::new(),
							}
						})
						.collect();

					let Indices = Pool.Column(Values);

					Column_Tokens.push(Pool::Render_Column_u16(Name, &Indices));

					Accessors.push(quote! { Text(STRINGS, #Ident, Index) });

					Defaults.push(quote! { "" });
				},

				Column_Kind::Unsigned => {
					let Values: Vec<Literal> = self
						.Rows
						.iter()
						.map(|Row| {
							match &Row[Position] {
								Cell::Unsigned(Value) => {
									Literal::u64_unsuffixed(*Value)
								},
								_ => Literal::u64_unsuffixed(0),
							}
						})
						.collect();

					Column_Tokens.push(
						quote! { const #Ident:&[u64] = &[ #(#Values),* ]; },
					);

					Accessors.push(quote! { #Ident[Index] });

					Defaults.push(quote! { 0 });
				},

				Column_Kind::Flag => {
					let Values: Vec<bool> = self
						.Rows
						.iter()
						.map(|Row| {
							match &Row[Position] {
								Cell::Flag(Value) => *Value,
								_ => false,
							}
						})
						.collect();

					Column_Tokens.push(
						quote! { const #Ident:&[bool] = &[ #(#Values),* ]; },
					);

					Accessors.push(quote! { #Ident[Index] });

					Defaults.push(quote! { false });
				},

				Column_Kind::Text_List => {
					let Values: Vec<TokenStream> = self
						.Rows
						.iter()
						.map(|Row| {
							match &Row[Position] {
								Cell::Text_List(Items) => {
									let Literals: Vec<Literal> = Items
										.iter()
										.map(|Each| Literal::string(Each))
										.collect();

									quote! { &[ #(#Literals),* ] }
								},

								_ => quote! { &[] },
							}
						})
						.collect();

					Column_Tokens.push(
						quote! { const #Ident:&[&'static [&'static str]] = &[ #(#Values),* ]; },
					);

					Accessors.push(quote! { #Ident[Index] });

					Defaults.push(quote! { &[] });
				},
			}
		}

		let Build_Ident =
			proc_macro2::Ident::new(Build_Name, proc_macro2::Span::call_site());

		let Pool_Tokens = match Has_Text {
			true => {
				let Strings = Pool.Render_Strings("STRINGS");

				let Text = Pool::Render_Text_Fn("Text");

				quote! { #Strings #Text }
			},

			false => quote! {},
		};

		let Build = quote! {
			const fn #Build_Ident() -> [#Tuple; #Count] {
				let mut Rows:[#Tuple; #Count] = [(#(#Defaults,)*); #Count];

				let mut Index = 0usize;

				while Index < #Count {
					Rows[Index] = (#(#Accessors,)*);

					Index += 1;
				}

				Rows
			}
		};

		Ok(quote! { #Pool_Tokens #(#Column_Tokens)* #Build })
	}
}

use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::Pool::Pool;
