//! # Hosted::Platform::Process::Native::Collect_Descendants: collect every descendant of a root from (PID, Parent_PID) rows

/// Collects every descendant of `Root` from `(PID, Parent_PID)` rows.
pub fn Fn(Rows: &[(u32, u32)], Root: u32) -> Vec<u32> {
	let mut Children: BBTreeMap<u32, Vec<u32>> = BBTreeMap::new();

	for &(PID, Parent) in Rows {
		if PID != 0 && PID != Parent {
			Children.entry(Parent).or_default().push(PID);
		}
	}

	let mut Seen = BBTreeSet::new();

	let mut Pending = vec![Root];

	let mut Out = Vec::new();

	while let Some(Current) = Pending.pop() {
		if let Some(List) = Children.get(&Current) {
			for &Child in List {
				if Child != Root && Seen.insert(Child) {
					Out.push(Child);

					Pending.push(Child);
				}
			}
		}
	}

	Out
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
