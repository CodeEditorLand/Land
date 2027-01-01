//! # Graph::Macro::Assembly::Element_Assembly_Test: Element_Assembly_Test

#[macro_export]
macro_rules! Element_Assembly_Test {
	($Crate:ident, $Name:literal) => {
		#[test]
		fn Assembly_Graph_Validates() {
			let Graph = $Crate::Assembly::Graph()
				.expect("the Element graph folds and validates");

			assert!(!Graph.Body.Nodes.is_empty());

			assert!(
				$crate::Graph::Structure::Connective::Validate::Fn(&Graph)
					.is_ok()
			);

			assert!(!$Crate::Assembly::Materials().is_empty());

			assert!(!$Crate::Assembly::Addresses().is_empty());

			$Crate::Assembly::Declaration()
				.Check()
				.expect("the Element declaration passes Check");

			let Declaration = $Crate::Assembly::Declaration();

			let Root = $crate::Graph::Vocabulary::Node::From_Kind::Fn(
				"assembly", $Name,
			)
			.expect("assembly node kind");

			let Closed = $crate::Graph::Structure::Connective::Closure::Fn(
				&Graph, &Root,
			);

			for Each in &Declaration.Materials {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::From_Kind::Fn(
							"material", Each,
						)
						.expect("material node kind")
					}),
					"material `{Each}` is in the closure"
				);
			}

			for Each in &Declaration.Provides {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::From_Kind::Fn(
							"provider", Each,
						)
						.expect("provider node kind")
					}),
					"provider `{Each}` is in the closure"
				);
			}

			for Each in &$Crate::Assembly::Providers() {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::From_Kind::Fn(
							"provider", &Each.Name,
						)
						.expect("provider node kind")
					}),
					"material provider `{}` is in the closure",
					Each.Name
				);
			}
		}
	};
}
