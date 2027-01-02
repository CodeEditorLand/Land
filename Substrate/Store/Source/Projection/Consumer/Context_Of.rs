//! # LibraryStore::Projection::Consumer::Context_Of: the context a module path belongs to: the first matching process segment, else `browser/common`

/// The context a module path belongs to: the first matching process segment,
/// else `browser/common`.
pub fn Fn(Module: &str) -> &'static str {
	for Seg in Module.split('/') {
		match Seg {
			"node" => return "node",

			"electron-main" => return "electron-main",

			"electron-utility" => return "electron-utility",

			"electron-browser" => return "electron-browser",

			"worker" => return "worker",

			_ => {},
		}
	}

	"browser/common"
}

use super::*;
