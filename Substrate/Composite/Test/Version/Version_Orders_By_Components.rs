//! # Composite::Test::Version::Version_Orders_By_Components: version orders by components

#[test]
fn Fn() {
	let A = Version::Parse("0.1").expect("parse");

	let B = Version::Parse("0.1.0").expect("parse");

	let C = Version::Parse("0.1.1").expect("parse");

	let D = Version::Parse("0.2").expect("parse");

	let E = Version::Parse("1.0").expect("parse");

	assert_eq!(A, B, "absent patch equals zero");

	assert!(A < C);

	assert!(C < D);

	assert!(D < E);

	assert!(E > A);

	let mut Sorted = vec![E.clone(), C.clone(), A.clone(), D.clone()];

	Sorted.sort();

	assert_eq!(vec![A, C, D, E], Sorted);
}

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
