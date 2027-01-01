//! # Eliminate::Transform::Analyze::Count::IsTopLevelShadow: a shadowing statement

/// Whether the statement re-declares `Target` at this scope depth: a `let`
/// whose pattern binds it anywhere (plain, typed, `mut`, by-ref, or
/// destructured), a block-level item with that name, or a `use` that imports
/// it.
pub(super) fn Fn(Stmt: &Stmt, Target: &str) -> bool {
	match Stmt {
		Stmt::Local(Local) => super::Pat_Binds::Fn(&Local.pat, Target),

		_ => Is_Item_Shadow(Stmt, Target),
	}
}

/// Whether the statement is a block-level item (a `const`, `static`, `fn` or
/// `use`) that declares `Target` for the whole block, regardless of its
/// position among the statements.
pub(super) fn Is_Item_Shadow(Stmt: &Stmt, Target: &str) -> bool {
	match Stmt {
		Stmt::Item(Item::Const(Item)) => Item.ident == Target,

		Stmt::Item(Item::Static(Item)) => Item.ident == Target,

		Stmt::Item(Item::Fn(Item)) => Item.sig.ident == Target,

		Stmt::Item(Item::Use(Item)) => Use_Binds(&Item.tree, Target),

		_ => false,
	}
}

/// Whether a `use` tree can bind `Target` in this scope; a glob import is
/// treated as binding every name, because it can.
fn Use_Binds(Tree: &UseTree, Target: &str) -> bool {
	match Tree {
		UseTree::Path(Path) => Use_Binds(&Path.tree, Target),

		UseTree::Name(Name) => Name.ident == Target,

		UseTree::Rename(Rename) => Rename.rename == Target,

		UseTree::Group(Group) => {
			Group.items.iter().any(|Each| Use_Binds(Each, Target))
		},

		UseTree::Glob(_) => true,
	}
}

use syn::{Item, Stmt, UseTree};
