//! # LibraryStore::Derived::Kind: the closed set of derived Container subjects
//!
//! ## Contract
//!
//! - DerivedKindEnum is the closed set of derived Container subjects, generated
//!   from the one row list in Tabular::Storage::Table::Derived::Declarations.
//! - Name, Schema, Version, Table and All derive from the same rows; Schema
//!   renders the tag from the Derived::Schema registry so the declared version
//!   and metadata tag cannot disagree.
//!
//! ## Limits
//!
//! - No rows, codec or store I/O; those live in the sibling modules and in the
//!   generated Kind::Table descriptor rows.

pub mod Table;

macro_rules! Kind_Rows {
	(
		$(
			$Variant:ident {
				Doc: $Doc:literal,
				$($Rest:tt)*
			}
		),* $(,)?
	) => {
		/// One derived-knowledge table.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
		pub enum DerivedKindEnum {
			$(
				#[doc = $Doc]
				$Variant,
			)*
		}

		impl DerivedKindEnum {
			/// Canonical store selector key for this kind (`Derived<Name>`).
			pub fn Selector_Key(&self) -> String {
				format!("Derived{}", self.Name())
			}

			/// The kind's stable table label.
			pub fn Name(&self) -> &'static str {
				match self {
					$(
						DerivedKindEnum::$Variant => stringify!($Variant),
					)*
				}
			}

			/// The kind's metadata schema tag.
			pub fn Schema(&self) -> String { Schema::For::Fn(*self).Tag() }

			/// The kind's declared schema version.
			pub fn Version(&self) -> u32 { Schema::For::Fn(*self).Version }

			/// The redb table definition that owns the kind's rows.
			pub fn Table(
				&self,
			) -> redb::TableDefinition<'static, &'static str, &'static [u8]> {
				match self {
					$(
						DerivedKindEnum::$Variant => Tabular::Storage::Table::Derived::$Variant::Const,
					)*
				}
			}
		}

		/// Number of derived kinds computed from the declaration rows.
		pub const All_Count: usize = [$( stringify!($Variant) ),*].len();

		/// Every derived kind, in stable table order.
		pub fn All() -> [DerivedKindEnum; All_Count] {
			[
				$(
					DerivedKindEnum::$Variant,
				)*
			]
		}
	};
}

Tabular::Define_Derived_Kind_Table!(Kind_Rows);

/// Canonical Container subject alias: every variant is one derived Container
/// Kind.
pub type Subject = DerivedKindEnum;

use super::Schema;
