//! # Hosted::Platform::Process::Test::Collect_Descendants_Without_Cycles: collect descendants without cycles

#[test]
fn Fn() {
	let Rows = [
		(10, 1),
		(11, 10),
		(12, 10),
		(13, 11),
		(14, 99),
		(15, 15),
		(16, 15),
	];

	let Descendants = Collect_Descendants(&Rows, 10);

	let Unique: BBTreeSet<u32> = Descendants.iter().copied().collect();

	assert_eq!(Unique, BBTreeSet::from([11, 12, 13]));

	assert_eq!(Descendants.len(), 3);

	assert!(!Descendants.contains(&10));

	assert!(!Descendants.contains(&14));

	assert!(!Descendants.contains(&15));

	assert_eq!(Collect_Descendants(&Rows, 99), vec![14]);

	assert_eq!(Collect_Descendants(&Rows, 15), vec![16]);

	assert!(Collect_Descendants(&Rows, 1234).is_empty());
}

use bbtree::unsync::BBTreeSet;

use crate::Platform::Process::Native::Collect_Descendants::Fn as Collect_Descendants;
