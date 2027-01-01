//! # Cfg::Cfg: a deterministic set of cfg names with optional values

/// A deterministic set of cfg names with optional values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CfgCfg {

	/// Names mapped to an optional value (`None` means the flag is set bare).
	pub Flags:BBTreeMap<String, Option<String>>,
}

pub mod Check;

pub mod Check_Lines;

pub mod Check_Text;

pub mod Digest;

pub mod Equals;

pub mod Flag;

pub mod From_Names;

pub mod Get;

pub mod Has;

pub mod Is_Empty;

pub mod Len;

pub mod Lines;

pub mod Matches;

pub mod Merge;

pub mod Names;

pub mod New;

pub mod Parse;

pub mod Parse_Check;

pub mod Parse_Directives;

pub mod Remove;

pub mod Text;

pub mod Validate;

pub mod Value;

use bbtree::unsync::BBTreeMap;
