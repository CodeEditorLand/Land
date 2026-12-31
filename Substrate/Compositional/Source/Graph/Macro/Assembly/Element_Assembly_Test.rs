//! # Graph::Macro::Assembly::Element_Assembly_Test: Element_Assembly_Test

#[macro_export]
macro_rules! Element_Assembly_Test {
	($Crate:ident, $Name:literal) => {
		#[test]
		fn Assembly_Graph_Validates() {
			let Graph = $Crate::Assembly::Graph()
				.expect("the Element graph folds and validates");

			assert!(!Graph.Nodes.is_empty());

			assert!(Graph.Validate().is_ok());

			assert!(!$Crate::Assembly::Materials().is_empty());

			assert!(!$Crate::Assembly::Addresses().is_empty());

			$Crate::Assembly::Declaration()
				.Check()
				.expect("the Element declaration passes Check");

			let Declaration = $Crate::Assembly::Declaration();

			let Root = $crate::Graph::Vocabulary::Node::VocabularyNode::Assembly(
				$Name.to_string(),
			);

			let Closed = Graph.Closure(&Root);

			for Each in &Declaration.Materials {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::VocabularyNode::Material(
							Each.clone(),
						)
					}),
					"material `{Each}` is in the closure"
				);
			}

			for Each in &Declaration.Provides {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::VocabularyNode::Provider(
							Each.clone(),
						)
					}),
					"provider `{Each}` is in the closure"
				);
			}

			for Each in &$Crate::Assembly::Providers() {
				assert!(
					Closed.iter().any(|One| {
						One == &$crate::Graph::Vocabulary::Node::VocabularyNode::Provider(
							Each.Name.clone(),
						)
					}),
					"material provider `{}` is in the closure",
					Each.Name
				);
			}
		}
	};
}
