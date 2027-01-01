//! # LibraryStore::Foundation::Discard::Counter::ImplVisit: count null returns and typed acks in the AST

impl<'ast> Visit<'ast> for Counter {

	fn visit_expr(&mut self, Expr:&'ast syn::Expr) {
		if let syn::Expr::Call(Call) = Expr {
			if let syn::Expr::Path(Path) = Call.func.as_ref() {
				if Path_Ends::Fn(&Path.path, &["Discard", "Ack"])

					|| Path_Ends::Fn(&Path.path, &["Ack", "Fn"])

					|| Path_Ends::Fn(&Path.path, &["Ack_With", "Fn"])

				{
					self.Typed += 1;
				}

				if Path_Ends::Fn(&Path.path, &["Ok"])

					&& Call.args.len() == 1
					&& Call.args.first().is_some_and(Is_Null_Value::Fn)

				{
					self.Silent += 1;
				}
			}
		}

		visit::visit_expr(self, Expr);
	}

	fn visit_item_macro(&mut self, Item:&'ast syn::ItemMacro) {
		let Tokens:String = Item
			.mac
			.tokens
			.to_string()
			.chars()
			.filter(|C| !C.is_whitespace())
			.collect();

		self.Silent += Tokens.matches("Ok(Value::Null)").count();

		self.Silent += Tokens.matches("Ok(json!(null))").count();

		visit::visit_item_macro(self, Item);
	}
}

use syn::visit::{self, Visit};

use super::{
	super::{Is_Null_Value, Path_Ends},
	DiscardCounter as Counter,
};
