//! # Hosted::Code::Pool: one shared string pool and packed index columns
//!
//! ## Contract
//!
//! - `Pool` interns each distinct string once and returns its `u16` index;
//!   `New` seeds index 0 with the empty string (the absent value), while
//!   `Empty` starts with no entries; `With_Absent` is an explicit alias of
//!   `New`.
//! - `Render_Strings`/`Render_Column_u16`/`Render_Column_u8`/`Render_Text_Fn`
//!   emit `quote!` tokens for the `STRINGS` pool, packed columns and the `const
//!   fn Text` decoder; callers compose the tokens into one Rust file rendered
//!   through `Hosted::Code::Try_Pretty`/`Render`.
//! - `Render_Const_Pool` and `Render_Const_Column` are the compatibility text
//!   forms used by the Maintain Container projection emitter; they render the
//!   same token declarations through `Pretty::Fn` (no manual string splicing).
//! - `MUST` refuse a pool larger than `u16::MAX` entries.
//!
//! ## Limits
//!
//! - Pooling only; row ordering and the `Build_*` table builder stay in
//!   `Hosted::Code::Table` or the owning generator.
//! - `Render_Const_Column` uppercases the column identifier for compatibility
//!   with the existing projection callers.

/// One shared string pool with a `u16` index per distinct string.
#[derive(Debug, Default)]
pub struct Pool {
	/// Interned strings; index 0 is the empty string when `New` seeded it.
	pub Strings: Vec<String>,

	/// Index by string value.
	pub Seen: BBTreeMap<String, u16>,
}

impl Pool {
	/// An empty pool seeded with the absent-value index 0 (the empty string).
	pub fn New() -> Self {
		let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

		Seen.insert(String::new(), 0);

		Self { Strings: vec![String::new()], Seen }
	}

	/// An explicit absent-value pool alias for `New`.
	pub fn With_Absent() -> Self { Self::New() }

	/// A pool with no entries; the first interned string receives index 0.
	pub fn Empty() -> Self {
		Self { Strings: Vec::new(), Seen: BBTreeMap::new() }
	}

	/// The interned strings in index order.
	pub fn Strings(&self) -> &[String] { &self.Strings }

	/// The number of interned strings.
	pub fn Len(&self) -> usize { self.Strings.len() }

	/// Intern one string and return its `u16` index.
	pub fn Intern(&mut self, Text: &str) -> u16 {
		if let Some(Index) = self.Seen.get(Text) {
			return *Index;
		}

		let Index = u16::try_from(self.Strings.len())
			.expect("Hosted::Code::Pool exceeds u16::MAX entries");

		self.Strings.push(Text.to_string());

		self.Seen.insert(Text.to_string(), Index);

		Index
	}

	/// Pack one column of strings into interned indices.
	pub fn Column(
		&mut self,

		Values: impl IntoIterator<Item = String>,
	) -> Vec<u16> {
		Values.into_iter().map(|Each| self.Intern(&Each)).collect()
	}

	/// Emit the `const <Name>: &[&'static str]` pool declaration as tokens.
	pub fn Render_Strings(&self, Name: &str) -> TokenStream {
		let Ident = Column_Ident(Name);

		let Values: Vec<Literal> =
			self.Strings.iter().map(|Each| Literal::string(Each)).collect();

		quote! {
			const #Ident:&[&'static str] = &[ #(#Values),* ];
		}
	}

	/// Emit one packed `u16` column declaration as tokens.
	pub fn Render_Column_u16(Name: &str, Values: &[u16]) -> TokenStream {
		let Ident = Column_Ident(Name);

		let Values: Vec<Literal> =
			Values.iter().map(|Each| Literal::u16_unsuffixed(*Each)).collect();

		quote! {
			const #Ident:&[u16] = &[ #(#Values),* ];
		}
	}

	/// Emit one packed `u8` column declaration as tokens.
	pub fn Render_Column_u8(Name: &str, Values: &[u8]) -> TokenStream {
		let Ident = Column_Ident(Name);

		let Values: Vec<Literal> =
			Values.iter().map(|Each| Literal::u8_unsuffixed(*Each)).collect();

		quote! {
			const #Ident:&[u8] = &[ #(#Values),* ];
		}
	}

	/// Emit the `const fn <Name>` decoder for one packed string column.
	pub fn Render_Text_Fn(Name: &str) -> TokenStream {
		let Ident = Column_Ident(Name);

		quote! {
			const fn #Ident(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {
				Pool[Column[Index] as usize]
			}
		}
	}

	/// Compatibility text form of the `STRINGS` pool declaration: the same
	/// tokens rendered through `Pretty::Fn`.
	pub fn Render_Const_Pool(&self) -> String {
		super::Pretty::Fn(self.Render_Strings("STRINGS"), "")
	}

	/// Compatibility text form of one uppercase `u16` column declaration.
	pub fn Render_Const_Column(Name: &str, Indices: &[u16]) -> String {
		super::Pretty::Fn(
			Self::Render_Column_u16(&Name.to_uppercase(), Indices),
			"",
		)
	}
}

/// Parse one generated column identifier for token interpolation.
fn Column_Ident(Name: &str) -> proc_macro2::Ident {
	proc_macro2::Ident::new(Name, proc_macro2::Span::call_site())
}

use bbtree::unsync::BBTreeMap;
use proc_macro2::{Literal, TokenStream};
use quote::quote;
