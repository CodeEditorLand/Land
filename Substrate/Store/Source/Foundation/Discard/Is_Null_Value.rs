//! # LibraryStore::Foundation::Discard::Is_Null_Value: whether an expression is a null value

/// Whether the expression is `Value::Null` or `json!(null)`.
pub(in super::super) fn Fn(Expr:&syn::Expr) -> bool {

	match Expr {
		syn::Expr::Path(Path) => Path_Ends::Fn(&Path.path, &["Value", "Null"]),

		syn::Expr::Macro(Macro) => {
			Path_Ends::Fn(&Macro.mac.path, &["json"])

				&& Macro.mac.tokens.to_string().trim() == "null"
		},

		_ => false,
	}
}

use super::Path_Ends;
