//! # Reactor::Codec::Shape::Analyze: structural summary counts over a shape
//!
//! ## Contract
//!
//! - `Unknown_Count` counts every `Shape::Unknown` node.
//! - `Named_Ref_Count` counts every `Shape::UnknownNamed` node.
//! - `Named_Refs` returns the sorted, duplicate-free names of `UnknownNamed`
//!   nodes.
//! - Traversal is iterative, so arbitrarily deep shapes cannot overflow the
//!   stack.
//!
//! ## Limits
//!
//! - `Any`, `Function`, `Thenable`, `Promise` and `Disposable` are permissive
//!   but are not counted as unknown; callers that need "opaque" counts combine
//!   the accessors they care about.

use bbtree::unsync::BBTreeSet;

use super::Shape;

/// Count `Unknown` nodes in `Root`.
pub fn Unknown_Count(Root:&Shape) -> usize {

	let mut Count = 0usize;

	let mut Stack:Vec<&Shape> = vec![Root];

	while let Some(This) = Stack.pop() {
		if matches!(This, Shape::Unknown) {
			Count += 1;
		}

		Push_Children(This, &mut Stack);
	}

	Count
}

/// Count `UnknownNamed` nodes in `Root`.
pub fn Named_Ref_Count(Root:&Shape) -> usize {

	let mut Count = 0usize;

	let mut Stack:Vec<&Shape> = vec![Root];

	while let Some(This) = Stack.pop() {
		if matches!(This, Shape::UnknownNamed(_)) {
			Count += 1;
		}

		Push_Children(This, &mut Stack);
	}

	Count
}

/// Sorted, duplicate-free `UnknownNamed` names in `Root`.
pub fn Named_Refs(Root:&Shape) -> Vec<String> {

	let mut Names:BBTreeSet<String> = BBTreeSet::new();

	let mut Stack:Vec<&Shape> = vec![Root];

	while let Some(This) = Stack.pop() {
		if let Shape::UnknownNamed(Name) = This {
			Names.insert(Name.clone());
		}

		Push_Children(This, &mut Stack);
	}

	Names.into_iter().collect()
}

/// Push the direct children of `This` onto `Stack`.
fn Push_Children<'a>(This:&'a Shape, Stack:&mut Vec<&'a Shape>) {

	match This {
		Shape::Array(Inner)

		| Shape::Record(Inner)

		| Shape::Thenable(Inner)

		| Shape::Promise(Inner) => Stack.push(Inner),

		Shape::Tuple(Items)

		| Shape::Union(Items)

		| Shape::Intersection(Items) => {
			for Item in Items {
				Stack.push(Item);
			}
		},

		Shape::Object(Fields) => {
			for (_, Field_Shape, _) in Fields {
				Stack.push(Field_Shape);
			}
		},

		Shape::Function(Params, Returns) => {
			for Param in Params {
				Stack.push(Param);
			}

			Stack.push(Returns);
		},

		_ => {},
	}
}
