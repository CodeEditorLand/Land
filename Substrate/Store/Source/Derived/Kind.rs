//! # LibraryStore::Derived::Kind: the closed set of derived-knowledge tables
//!
//! ## Contract
//!
//! - `Enum` MUST stay the closed set of derived derivations: `DecisionPolicy`,
//!   `StateAuthority`, `CrossLanguage`, `MainThreadProtocol` and
//!   `ConfigurationModel`.
//! - `Name`, `Schema` and `Table` MUST map each variant to its stable label,
//!   schema tag and redb table definition.
//!
//! ## Limits
//!
//! - No rows, codec or store I/O; those live in the sibling modules.

/// One derived-knowledge table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
	/// RPC ownership and decision policy rows.
	DecisionPolicy,

	/// State-authority matrix rows.
	StateAuthority,

	/// Cross-language contract rows.
	CrossLanguage,

	/// Main-thread protocol rows.
	MainThreadProtocol,

	/// Configuration model rows.
	ConfigurationModel,
}

impl Enum {
	/// The kind's stable table label.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::DecisionPolicy => "DecisionPolicy",
			Enum::StateAuthority => "StateAuthority",
			Enum::CrossLanguage => "CrossLanguage",
			Enum::MainThreadProtocol => "MainThreadProtocol",
			Enum::ConfigurationModel => "ConfigurationModel",
		}
	}

	/// The kind's metadata schema tag.
	pub fn Schema(&self) -> String { format!("Land.Derived.{}/1", self.Name()) }

	/// The redb table definition that owns the kind's rows.
	pub fn Table(
		&self,
	) -> TableDefinition<'static, &'static str, &'static [u8]> {
		match self {
			Enum::DecisionPolicy => {
				Tabular::Storage::Table::Derived::DecisionPolicy::Const
			},

			Enum::StateAuthority => {
				Tabular::Storage::Table::Derived::StateAuthority::Const
			},

			Enum::CrossLanguage => {
				Tabular::Storage::Table::Derived::CrossLanguage::Const
			},

			Enum::MainThreadProtocol => {
				Tabular::Storage::Table::Derived::MainThreadProtocol::Const
			},

			Enum::ConfigurationModel => {
				Tabular::Storage::Table::Derived::ConfigurationModel::Const
			},
		}
	}
}

/// Every derived kind, in stable table order.
pub fn All() -> [Enum; 5] {
	[
		Enum::DecisionPolicy,
		Enum::StateAuthority,
		Enum::CrossLanguage,
		Enum::MainThreadProtocol,
		Enum::ConfigurationModel,
	]
}

use redb::TableDefinition;
