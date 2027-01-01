//! # Hosted::Test::Remap: deterministic remap core and parallel gates
//!
//! ## Contract
//!
//! - Descriptor identity, permutation, widening residue, composition and
//!   component product satisfy their stated laws and structural proofs.
//! - Layouts and dense views check dimensions, strides, bounds and overflow;
//!   axis permutation copies no elements.
//! - Entry adapters lift key-only descriptors and widen by key and value.
//! - Injectivity verification reports the deterministic minimum collision and
//!   never relies on hash or iteration order.
//! - Reject, Reduce and LastWinsSequential are explicit; no path silently
//!   overwrites; canonical balanced-tree float bits are fixed.
//! - Native-only parallel tests compare `None` (sequential) with pooled runs at
//!   1, 2 and 4 workers for identical outputs and error selection.
//!
//! ## Limits
//!
//! - Core tests are sequential; parallel tests are native-only and wasm uses
//!   the sequential core. No runtime or compile claim is made here.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AddCount;

impl Combine for AddCount {

	type Value = usize;

	fn Combine(&self, Left: usize, Right: usize) -> usize { Left + Right }
}

impl AssociativeCombine for AddCount {}

impl CommutativeCombine for AddCount {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AddFloat;

impl Combine for AddFloat {

	type Value = f64;

	fn Combine(&self, Left: f64, Right: f64) -> f64 { Left + Right }
}

impl AssociativeCombine for AddFloat {}

impl CommutativeCombine for AddFloat {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct JoinText;

impl Combine for JoinText {

	type Value = String;

	fn Combine(&self, Left: String, Right: String) -> String {
		Left + Right.as_str()
	}
}

struct CountedCombine {

	Calls: std::cell::Cell<usize>,
}

impl Combine for CountedCombine {

	type Value = usize;

	fn Combine(&self, Left: usize, Right: usize) -> usize {
		self.Calls.set(self.Calls.get() + 1);

		Left + Right
	}
}

#[test]
fn Descriptor_Laws_And_Structural_Witnesses() {

	let Keep = KeepKey::<u32>::New();

	assert_eq!(Keep.Project(&7), Ok(7));

	assert_eq!(Keep.Is_Affine(), true);

	assert_eq!(Keep.Structural_Proof(), Ok(StructuralProof::Identity));

	let Certified =
		Verified::<KeepKey<u32>>::Certify(Keep).expect("identity certifies");

	assert_eq!(Certified.Proof(), StructuralProof::Identity);

	assert_eq!(Certified.Is_Affine(), true);

	let Permutation = Permute::<3>::New([1, 2, 0]).expect("valid permutation");

	assert_eq!(Permutation.Project(&[1usize, 2, 3]), Ok([2, 3, 1]));

	assert_eq!(
		Permutation.Structural_Proof(),

		Ok(StructuralProof::Permutation)
	);

	assert_eq!(
		Permute::<3>::New([0, 0, 1]).err(),

		Some(ProjectError::InvalidKey)
	);

	let Widened = Widen::New(Keep);

	assert_eq!(Widened.Project(&5), Ok((5, 5)));

	assert_eq!(Widened.Structural_Proof(), Ok(StructuralProof::Residue));

	assert_eq!(Widened.Is_Affine(), false);

	let Composed = Compose::New(Keep, Keep);

	assert_eq!(Composed.Project(&9), Ok(9));

	assert_eq!(Composed.Structural_Proof(), Ok(StructuralProof::Composition));

	let Product = ComponentProduct::New(Keep, Keep);

	assert_eq!(Product.Project(&(1u32, 2u32)), Ok((1, 2)));

	assert_eq!(
		Product.Structural_Proof(),

		Ok(StructuralProof::ComponentProduct)
	);
}

#[test]
fn Affine_Modulo_FullRank_And_BitSwizzle() {

	let Packing = AffinePacking::New(4).expect("width");

	assert_eq!(Packing.Project(&(2usize, 3)), Ok(11));

	assert_eq!(Packing.Project(&(2usize, 4)), Err(ProjectError::OutOfBounds));

	assert_eq!(Packing.Structural_Proof(), Ok(StructuralProof::AffinePacking));

	assert_eq!(Packing.Is_Affine(), true);

	assert_eq!(AffinePacking::New(0).err(), Some(ProjectError::InvalidKey));

	let Monotone = MonotoneAffine::New(2, -1).expect("factor");

	assert_eq!(Monotone.Project(&3i64), Ok(5));

	assert_eq!(
		Monotone.Structural_Proof(),

		Ok(StructuralProof::MonotoneAffine)
	);

	assert_eq!(MonotoneAffine::New(0, 1).err(), Some(ProjectError::InvalidKey));

	let Modulo = ContiguousModulo::New(5, 0, 4).expect("interval");

	assert_eq!(Modulo.Project(&3u64), Ok(3));

	assert_eq!(Modulo.Project(&5u64), Err(ProjectError::OutOfBounds));

	assert_eq!(
		Modulo.Structural_Proof(),

		Ok(StructuralProof::ContiguousModulo)
	);

	assert_eq!(
		ContiguousModulo::New(5, 0, 5).err(),

		Some(ProjectError::InvalidKey)
	);

	let Affine =
		FullRankAffine::<2>::New([[1, 2], [0, 1]], [3, 4]).expect("full rank");

	assert_eq!(Affine.Project(&[1i64, 1]), Ok([6, 5]));

	assert_eq!(Affine.Structural_Proof(), Ok(StructuralProof::FullRankAffine));

	assert_eq!(
		FullRankAffine::<2>::New([[1, 2], [2, 4]], [0, 0]).err(),

		Some(ProjectError::InvalidKey)
	);

	let mut Masks = [0u64; 64];

	Masks[0] = 0b11;

	Masks[1] = 0b10;

	let Swizzle = BitSwizzle::New(2, Masks).expect("width");

	assert_eq!(Swizzle.Project(&0b01u64), Ok(0b11));

	assert_eq!(Swizzle.Project(&0b10u64), Ok(0b10));

	assert_eq!(Swizzle.Project(&0b11u64), Ok(0b01));

	assert_eq!(Swizzle.Project(&0b100u64), Err(ProjectError::OutOfBounds));

	assert_eq!(Swizzle.Structural_Proof(), Ok(StructuralProof::BitSwizzle));

	assert_eq!(Swizzle.Is_Affine(), false);

	let mut Deficient = [0u64; 64];

	Deficient[0] = 0b01;

	Deficient[1] = 0b01;

	let Rank_Deficient = BitSwizzle::New(2, Deficient).expect("shape");

	assert_eq!(
		Rank_Deficient.Structural_Proof(),

		Err(Refusal::New(RefusalReason::RankDeficient, RepairHint::Widen))
	);
}

#[test]
fn Layout_And_DenseView_Check_Bounds_And_Permutation() {

	let Row_Major = Layout::RowMajor(vec![2, 3]).expect("layout");

	assert_eq!(Row_Major.Dims().to_vec(), vec![2usize, 3]);

	assert_eq!(Row_Major.Strides().to_vec(), vec![3usize, 1]);

	assert_eq!(Row_Major.Offset(), 0);

	assert_eq!(Row_Major.Length(), 6);

	assert_eq!(Row_Major.Index(&[1, 2]), Ok(5));

	assert_eq!(Row_Major.Index(&[2, 0]), Err(ProjectError::OutOfBounds));

	assert_eq!(Row_Major.Index(&[0]), Err(ProjectError::OutOfBounds));

	let Transposed = Row_Major.Permute_Axes(&[1, 0]).expect("permutation");

	assert_eq!(Transposed.Dims().to_vec(), vec![3usize, 2]);

	assert_eq!(Transposed.Strides().to_vec(), vec![1usize, 3]);

	assert_eq!(Transposed.Index(&[2, 1]), Ok(5));

	assert_eq!(
		Row_Major.Permute_Axes(&[0, 0]).err(),

		Some(ProjectError::InvalidKey)
	);

	assert_eq!(
		Layout::New(vec![2, 3], vec![3], 0).err(),

		Some(ProjectError::InvalidKey)
	);

	assert_eq!(
		Layout::RowMajor(vec![usize::MAX, 2]).err(),

		Some(ProjectError::ArithmeticOverflow)
	);

	let Data = [10u32, 11, 12, 13, 14, 15];

	let View = DenseView::New(&Data, Row_Major.clone()).expect("view");

	assert_eq!(*View.Get(&[1, 2]).expect("value"), 15);

	assert_eq!(View.Get(&[2, 0]), Err(ProjectError::OutOfBounds));

	let Permuted = View.Permute_Axes(&[1, 0]).expect("permuted view");

	assert_eq!(*Permuted.Get(&[2, 1]).expect("permuted value"), 15);

	assert_eq!(
		DenseView::New(&Data[..5], Row_Major.clone()).err(),

		Some(ProjectError::OutOfBounds)
	);
}

#[test]
fn EntryDescriptors_Lift_And_WidenBy() {

	let Keep = KeepKey::<u32>::New();

	let Lift = LiftKeyMap::<KeepKey<u32>, usize>::New(Keep);

	assert_eq!(Lift.Project_Entry(&4u32, 9usize), Ok((4u32, 9usize)));

	assert_eq!(Lift.Is_Affine(), true);

	let Widen_By = WidenBy::<u32, usize, u32, _>::New(
		|Key: &u32, Value: &usize| -> Result<u32, ProjectError> {
			Ok(*Key + *Value as u32)
		},
	);

	assert_eq!(
		Widen_By.Project_Entry(&4u32, 9usize),

		Ok(((13u32, 4u32), 9usize))
	);

	assert_eq!(Widen_By.Is_Affine(), false);
}

#[test]
fn Verify_Injectivity_Reports_Deterministic_Minimum_Collision() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 2)
		});

	let Entries = vec![
		Entry::New(4u32, ()),

		Entry::New(1u32, ()),

		Entry::New(2u32, ()),

		Entry::New(3u32, ()),
	];

	let Error = Hosted::Remap::VerifyInjectivity::Fn(&Plan, &Entries)
		.expect_err("collision");

	assert_eq!(Error, RemapError::Collision(Collision::New(0u32, 2u32, 4u32)));

	let Ok_Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key)
		});

	let Ok_Entries =
		vec![Entry::New(1u32, ()), Entry::New(2u32, ()), Entry::New(3u32, ())];

	let Scan = Scanned::Verify(&Ok_Entries, Ok_Plan).expect("scanned");

	assert_eq!(Scan.Entries().len(), 3);

	assert_eq!(Scan.Plan().Project(&2), Ok(2));

	let Project_Failure =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			if *Key == 9 { Err(ProjectError::InvalidKey) } else { Ok(*Key) }
		});

	let Error = Hosted::Remap::VerifyInjectivity::Fn(
		&Project_Failure,

		&[Entry::New(9u32, ())],
	)
	.expect_err("project");

	assert_eq!(Error, RemapError::Project(ProjectError::InvalidKey));
}

#[test]
fn Policy_Reject_Reduce_LastWins_And_No_Silent_Overwrite() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 3)
		});

	let Entries = vec![
		Entry::New(0u32, 1usize),

		Entry::New(1u32, 2usize),

		Entry::New(2u32, 3usize),

		Entry::New(3u32, 4usize),

		Entry::New(4u32, 5usize),
	];

	let Rejected = Hosted::Remap::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::Reject,
	)
	.expect_err("reject");

	assert_eq!(
		Rejected,

		RemapError::Collision(Collision::New(0u32, 0u32, 3u32))
	);

	let Reduced = Hosted::Remap::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::Reduce {
			Combine: AddCount,

			Order: FoldOrder::SourceOrder,
		},
	)
	.expect("reduce");

	assert_eq!(Reduced.get(&0), Some(&5));

	assert_eq!(Reduced.get(&1), Some(&7));

	assert_eq!(Reduced.get(&2), Some(&3));

	let Last = Hosted::Remap::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::LastWinsSequential,
	)
	.expect("last wins");

	assert_eq!(Last.get(&0), Some(&4));

	assert_eq!(Last.get(&1), Some(&5));

	assert_eq!(Last.get(&2), Some(&3));

	let Groups =
		Hosted::Remap::SortGroup::Fn(Entries.clone(), &Plan).expect("groups");

	assert_eq!(Groups.len(), 3);

	assert_eq!(Groups[0].Destination, 0);

	assert_eq!(Groups[0].Items, vec![(0u32, 1usize), (3u32, 4usize)]);

	let Folded = Hosted::Remap::FoldGrouped::Fn(
		Groups,

		&AddCount,

		FoldOrder::SourceOrder,
	)
	.expect("fold");

	assert_eq!(Folded.get(&0), Some(&5));

	let Values = vec![1e16f64, 1.0, -1e16, 1.0];

	let Left = Hosted::Remap::FoldCanonical::Fn(
		Values.clone(),

		&AddFloat,

		FoldOrder::SourceOrder,
	)
	.expect("left fold");

	let Balanced = Hosted::Remap::FoldCanonical::Fn(
		Values,

		&AddFloat,

		FoldOrder::BalancedTree,
	)
	.expect("balanced fold");

	assert_eq!(Left.to_bits(), 1.0f64.to_bits());

	assert_eq!(Balanced.to_bits(), 0.0f64.to_bits());

	assert_eq!(
		Hosted::Remap::FoldCanonical::Fn(
			Vec::<f64>::new(),

			&AddFloat,

			FoldOrder::BalancedTree
		),

		None
	);

	let Tree =
		Hosted::Remap::ReduceTree::Fn(vec![1.0f64, 2.0, 3.0, 4.0], &AddFloat)
			.expect("tree");

	assert_eq!(Tree, 10.0);

	let Truncated = Truncate::New(Plan, AddCount, FoldOrder::SourceOrder);

	assert_eq!(Truncated.Project(&4u32), Ok(1u32));

	assert_eq!(Truncated.Combine().Combine(1, 2), 3);

	assert_eq!(Truncated.Order(), FoldOrder::SourceOrder);

	assert_eq!(
		Truncated.Policy(),

		CollisionPolicy::Reduce {
			Combine: AddCount,

			Order: FoldOrder::SourceOrder,
		}
	);
}

#[test]
fn FoldGrouped_Rejects_Duplicate_Destinations_Even_With_Empty_Groups() {

	let Empty = Hosted::Remap::FoldGrouped::Fn(
		vec![Grouped::New(0u32, Vec::<(u32, usize)>::new())],

		&AddCount,

		FoldOrder::SourceOrder,
	)
	.expect("empty group");

	assert!(Empty.is_empty());

	let Empty_Then_Value = vec![
		Grouped::New(0u32, Vec::<(u32, usize)>::new()),

		Grouped::New(0u32, vec![(0u32, 1usize)]),
	];

	let Error = Hosted::Remap::FoldGrouped::Fn(
		Empty_Then_Value,

		&AddCount,

		FoldOrder::SourceOrder,
	)
	.expect_err("duplicate");

	assert_eq!(Error, RemapError::InvalidPlan("duplicate destination group"));

	let Duplicate_Values = vec![
		Grouped::New(1u32, vec![(0u32, 2usize)]),

		Grouped::New(1u32, vec![(1u32, 3usize)]),
	];

	let Error = Hosted::Remap::FoldGrouped::Fn(
		Duplicate_Values,

		&AddCount,

		FoldOrder::SortedKey,
	)
	.expect_err("duplicate");

	assert_eq!(Error, RemapError::InvalidPlan("duplicate destination group"));
}

#[test]
fn FoldOrder_SortedKey_And_BalancedTree_Use_Source_Key_Order() {

	let Groups = vec![Grouped::New(
		0u32,

		vec![
			(3u32, "d".to_string()),

			(0u32, "a".to_string()),

			(1u32, "b".to_string()),
		],
	)];

	let Source = Hosted::Remap::FoldGrouped::Fn(
		Groups.clone(),

		&JoinText,

		FoldOrder::SourceOrder,
	)
	.expect("source");

	assert_eq!(Source.get(&0).map(String::as_str), Some("dab"));

	let Sorted = Hosted::Remap::FoldGrouped::Fn(
		Groups.clone(),

		&JoinText,

		FoldOrder::SortedKey,
	)
	.expect("sorted");

	assert_eq!(Sorted.get(&0).map(String::as_str), Some("abd"));

	let Balanced = Hosted::Remap::FoldGrouped::Fn(
		Groups,

		&JoinText,

		FoldOrder::BalancedTree,
	)
	.expect("balanced");

	assert_eq!(Balanced.get(&0).map(String::as_str), Some("abd"));

	let Direct = Hosted::Remap::FoldCanonical::Fn(
		vec!["d".to_string(), "a".to_string(), "b".to_string()],

		&JoinText,

		FoldOrder::SortedKey,
	)
	.expect("direct");

	assert_eq!(Direct, "dab");
}

#[test]
fn GroupByKey_Reduce_Respects_SortedKey_And_BalancedTree() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 2)
		});

	let Entries = vec![
		Entry::New(3u32, "d".to_string()),

		Entry::New(0u32, "a".to_string()),

		Entry::New(1u32, "b".to_string()),

		Entry::New(2u32, "c".to_string()),

		Entry::New(5u32, "f".to_string()),

		Entry::New(4u32, "e".to_string()),
	];

	let Sorted = Hosted::Remap::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<JoinText>::Reduce {
			Combine: JoinText,

			Order: FoldOrder::SortedKey,
		},
	)
	.expect("sorted");

	assert_eq!(Sorted.get(&0).map(String::as_str), Some("ace"));

	assert_eq!(Sorted.get(&1).map(String::as_str), Some("bdf"));

	let Balanced = Hosted::Remap::GroupByKey::Fn(
		Entries,

		&Plan,

		CollisionPolicy::<JoinText>::Reduce {
			Combine: JoinText,

			Order: FoldOrder::BalancedTree,
		},
	)
	.expect("balanced");

	assert_eq!(Balanced.get(&0).map(String::as_str), Some("ace"));

	assert_eq!(Balanced.get(&1).map(String::as_str), Some("bdf"));
}

#[test]
fn Scanned_Reports_Deterministic_Minimum_Collision() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 2)
		});

	let Entries = vec![
		Entry::New(4u32, ()),

		Entry::New(1u32, ()),

		Entry::New(2u32, ()),

		Entry::New(3u32, ()),
	];

	let Error = match Scanned::Verify(&Entries, Plan) {
		Ok(_) => panic!("expected collision"),

		Err(Error) => Error,
	};

	assert_eq!(Error, RemapError::Collision(Collision::New(0u32, 2u32, 4u32)));
}

#[test]
fn Constructor_Overflow_And_Refusal_Edges() {

	assert_eq!(
		BitSwizzle::New(0, [0u64; 64]).err(),

		Some(ProjectError::InvalidKey)
	);

	assert_eq!(
		BitSwizzle::New(65, [0u64; 64]).err(),

		Some(ProjectError::InvalidKey)
	);

	let mut Outside = [0u64; 64];

	Outside[2] = 1;

	assert_eq!(
		BitSwizzle::New(2, Outside).err(),

		Some(ProjectError::InvalidKey)
	);

	let Packing = AffinePacking::New(usize::MAX).expect("width");

	assert_eq!(
		Packing.Project(&(2usize, 0)),

		Err(ProjectError::ArithmeticOverflow)
	);

	let Monotone = MonotoneAffine::New(2, 0).expect("factor");

	assert_eq!(
		Monotone.Project(&i64::MAX),

		Err(ProjectError::ArithmeticOverflow)
	);

	assert_eq!(
		ContiguousModulo::New(0, 0, 0).err(),

		Some(ProjectError::InvalidKey)
	);

	assert_eq!(
		ContiguousModulo::New(5, 5, 0).err(),

		Some(ProjectError::InvalidKey)
	);

	assert_eq!(
		Permute::<3>::New([3, 0, 1]).err(),

		Some(ProjectError::InvalidKey)
	);
}

#[test]
fn Layout_And_DenseView_Edge_Cases() {

	let Scalar = Layout::RowMajor(Vec::new()).expect("scalar");

	assert_eq!(Scalar.Length(), 1);

	assert_eq!(Scalar.Index(&[]), Ok(0));

	let Scalar_View = DenseView::New(&[42u32], Scalar).expect("scalar view");

	assert_eq!(*Scalar_View.Get(&[]).expect("scalar value"), 42);

	let Zero = Layout::RowMajor(vec![0, 3]).expect("zero");

	assert_eq!(Zero.Length(), 0);

	assert_eq!(Zero.Index(&[0, 0]), Err(ProjectError::OutOfBounds));

	let Empty_Data: [u32; 0] = [];

	let Empty_View = DenseView::New(&Empty_Data, Zero).expect("empty view");

	assert!(Empty_View.Is_Empty());

	let Offset = Layout::New(vec![2], vec![1], 1).expect("offset");

	assert_eq!(Offset.Index(&[0]), Ok(1));

	assert_eq!(Offset.Index(&[1]), Ok(2));

	let Data = [0u32, 10, 20];

	let View = DenseView::New(&Data, Offset).expect("offset view");

	assert_eq!(*View.Get(&[0]).expect("first"), 10);

	assert_eq!(*View.Get(&[1]).expect("second"), 20);

	assert_eq!(View.Get(&[2]), Err(ProjectError::OutOfBounds));

	let Overflow = Layout::New(vec![2, 2], vec![usize::MAX, 1], 0)
		.expect("overflow layout");

	assert_eq!(Overflow.Index(&[1, 1]), Err(ProjectError::ArithmeticOverflow));

	assert_eq!(
		Layout::RowMajor(vec![2, 2])
			.expect("row-major layout")
			.Permute_Axes(&[0])
			.err(),

		Some(ProjectError::InvalidKey)
	);
}

#[test]
fn Projection_Errors_Propagate_Through_Grouping_And_Entry_Adapters() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			if *Key == 9 { Err(ProjectError::InvalidKey) } else { Ok(*Key) }
		});

	let Error =
		Hosted::Remap::SortGroup::Fn(vec![Entry::New(9u32, 1usize)], &Plan)
			.expect_err("sort error");

	assert_eq!(Error, RemapError::Project(ProjectError::InvalidKey));

	let Error = Hosted::Remap::GroupByKey::Fn(
		vec![Entry::New(9u32, 1usize)],

		&Plan,

		CollisionPolicy::<AddCount>::Reject,
	)
	.expect_err("group error");

	assert_eq!(Error, RemapError::Project(ProjectError::InvalidKey));

	let Widen_By = WidenBy::<u32, usize, u32, _>::New(
		|Key: &u32, Value: &usize| -> Result<u32, ProjectError> {
			if *Key == 9 {
				Err(ProjectError::InvalidKey)
			} else {
				Ok(*Key + *Value as u32)
			}
		},
	);

	assert_eq!(
		Widen_By.Project_Entry(&9u32, 1usize),

		Err(ProjectError::InvalidKey)
	);

	let Truncated = Truncate::New(Plan, AddCount, FoldOrder::SourceOrder);

	assert_eq!(Truncated.Project(&9u32), Err(ProjectError::InvalidKey));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterDense_Verified_Matches_Sequential_Across_Workers() {

	let Layout = Layout::RowMajor(vec![4]).expect("layout");

	let Entries = vec![
		Entry::New(0usize, 10usize),

		Entry::New(2usize, 20usize),

		Entry::New(1usize, 30usize),
	];

	let Plan = Verified::<KeepKey<usize>>::Certify(KeepKey::<usize>::New())
		.expect("verified");

	let Sequential = Hosted::Remap::Parallel::ScatterDense::Verified(
		&Entries, &Plan, &Layout, None,
	)
	.expect("sequential");

	assert_eq!(Sequential, vec![Some(10usize), Some(30), Some(20), None]);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterDense::Verified(
			&Entries,

			&Plan,

			&Layout,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterDense_Scanned_Matches_Sequential_Across_Workers() {

	let Layout = Layout::RowMajor(vec![4]).expect("layout");

	let Entries = vec![
		Entry::New(0u32, 10usize),

		Entry::New(1u32, 20usize),

		Entry::New(2u32, 30usize),

		Entry::New(3u32, 40usize),
	];

	let Plan = MapKey::<u32, usize, _>::New(
		|Key: &u32| -> Result<usize, ProjectError> { Ok(*Key as usize) },
	);

	let Scan = Scanned::Verify(&Entries, Plan).expect("scanned");

	let Sequential =
		Hosted::Remap::Parallel::ScatterDense::Scanned(&Scan, &Layout, None)
			.expect("sequential");

	assert_eq!(Sequential, vec![Some(10usize), Some(20), Some(30), Some(40)]);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterDense::Scanned(
			&Scan,

			&Layout,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterDense_Error_Selection_Is_Deterministic() {

	let Layout = Layout::RowMajor(vec![4]).expect("layout");

	let Entries = vec![
		Entry::New((0usize, 1usize), 10usize),

		Entry::New((1usize, 4usize), 20usize),

		Entry::New((2usize, 5usize), 30usize),
	];

	let Plan = Verified::<AffinePacking>::Certify(
		AffinePacking::New(4).expect("width"),
	)
	.expect("verified");

	let Sequential = Hosted::Remap::Parallel::ScatterDense::Verified(
		&Entries, &Plan, &Layout, None,
	)
	.expect_err("error");

	assert_eq!(Sequential, RemapError::Project(ProjectError::OutOfBounds));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterDense::Verified(
			&Entries,

			&Plan,

			&Layout,

			Some(&Pool),
		)
		.expect_err("error");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterSparse_Verified_Matches_Sequential_Across_Workers() {

	let Entries = vec![
		Entry::New(0usize, 10usize),

		Entry::New(2usize, 20usize),

		Entry::New(1usize, 30usize),
	];

	let Plan = Verified::<KeepKey<usize>>::Certify(KeepKey::<usize>::New())
		.expect("verified");

	let Sequential =
		Hosted::Remap::Parallel::ScatterSparse::Verified(&Entries, &Plan, None)
			.expect("sequential");

	assert_eq!(Sequential.get(&0), Some(&10));

	assert_eq!(Sequential.get(&1), Some(&30));

	assert_eq!(Sequential.get(&2), Some(&20));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterSparse::Verified(
			&Entries,

			&Plan,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldGrouped_Matches_Sequential_Across_Workers() {

	let Groups = vec![
		Grouped::New(0u32, vec![(0u32, 1usize), (3u32, 4usize)]),

		Grouped::New(1u32, vec![(1u32, 2usize), (4u32, 5usize)]),
	];

	let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
		Groups.clone(),

		&AddCount,

		FoldOrder::SourceOrder,

		None,
	)
	.expect("sequential");

	assert_eq!(Sequential.get(&0), Some(&5));

	assert_eq!(Sequential.get(&1), Some(&7));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Groups.clone(),

			&AddCount,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldGrouped_Rejects_Duplicate_Destinations_Even_With_Empty_Groups()

{

	let Empty_Then_Value = vec![
		Grouped::New(0u32, Vec::<(u32, usize)>::new()),

		Grouped::New(0u32, vec![(0u32, 1usize)]),
	];

	let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
		Empty_Then_Value.clone(),

		&AddCount,

		FoldOrder::SourceOrder,

		None,
	)
	.expect_err("duplicate");

	assert_eq!(
		Sequential,

		RemapError::InvalidPlan("duplicate destination group")
	);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Empty_Then_Value.clone(),

			&AddCount,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect_err("duplicate");

		assert_eq!(Parallel, Sequential);
	}

	let Empty_Duplicate = vec![
		Grouped::New(2u32, Vec::<(u32, usize)>::new()),

		Grouped::New(2u32, Vec::<(u32, usize)>::new()),
	];

	let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
		Empty_Duplicate.clone(),

		&AddCount,

		FoldOrder::SourceOrder,

		None,
	)
	.expect_err("duplicate empty");

	assert_eq!(
		Sequential,

		RemapError::InvalidPlan("duplicate destination group")
	);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Empty_Duplicate.clone(),

			&AddCount,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect_err("duplicate empty");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldGrouped_Rejects_Duplicate_NonEmpty_Destinations() {

	let Duplicate_Values = vec![
		Grouped::New(1u32, vec![(0u32, 2usize)]),

		Grouped::New(1u32, vec![(1u32, 3usize)]),
	];

	let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
		Duplicate_Values.clone(),

		&AddCount,

		FoldOrder::SourceOrder,

		None,
	)
	.expect_err("duplicate");

	assert_eq!(
		Sequential,

		RemapError::InvalidPlan("duplicate destination group")
	);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Duplicate_Values.clone(),

			&AddCount,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect_err("duplicate");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldGrouped_Keeps_Empty_Groups_Without_Output_Across_Workers() {

	let Groups = vec![
		Grouped::New(0u32, Vec::<(u32, usize)>::new()),

		Grouped::New(1u32, vec![(0u32, 5usize)]),
	];

	let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
		Groups.clone(),

		&AddCount,

		FoldOrder::SourceOrder,

		None,
	)
	.expect("sequential");

	assert_eq!(Sequential.len(), 1);

	assert_eq!(Sequential.get(&1), Some(&5));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Groups.clone(),

			&AddCount,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldCanonical_Matches_Sequential_Float_Bits() {

	let Values = vec![1e16f64, 1.0, -1e16, 1.0];

	let Sequential = Hosted::Remap::Parallel::FoldCanonical::Fn(
		Values.clone(),

		&AddFloat,

		FoldOrder::BalancedTree,

		None,
	)
	.expect("sequential");

	assert_eq!(Sequential.to_bits(), 0.0f64.to_bits());

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::FoldCanonical::Fn(
			Values.clone(),

			&AddFloat,

			FoldOrder::BalancedTree,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel.to_bits(), Sequential.to_bits());
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_GroupByKey_Matches_Sequential_Across_Workers() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 3)
		});

	let Entries = vec![
		Entry::New(0u32, 1usize),

		Entry::New(1u32, 2usize),

		Entry::New(2u32, 3usize),

		Entry::New(3u32, 4usize),

		Entry::New(4u32, 5usize),
	];

	let Sequential = Hosted::Remap::Parallel::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::Reduce {
			Combine: AddCount,

			Order: FoldOrder::SourceOrder,
		},

		None,
	)
	.expect("sequential");

	assert_eq!(Sequential.get(&0), Some(&5));

	assert_eq!(Sequential.get(&1), Some(&7));

	assert_eq!(Sequential.get(&2), Some(&3));

	let Sequential_Error = Hosted::Remap::Parallel::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::Reject,

		None,
	)
	.expect_err("reject");

	assert_eq!(
		Sequential_Error,

		RemapError::Collision(Collision::New(0u32, 0u32, 3u32))
	);

	let Sequential_Last = Hosted::Remap::Parallel::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::LastWinsSequential,

		None,
	)
	.expect("last wins");

	assert_eq!(Sequential_Last.get(&0), Some(&4));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::GroupByKey::Fn(
			Entries.clone(),

			&Plan,

			CollisionPolicy::<AddCount>::Reduce {
				Combine: AddCount,

				Order: FoldOrder::SourceOrder,
			},

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);

		let Parallel_Error = Hosted::Remap::Parallel::GroupByKey::Fn(
			Entries.clone(),

			&Plan,

			CollisionPolicy::<AddCount>::Reject,

			Some(&Pool),
		)
		.expect_err("reject");

		assert_eq!(Parallel_Error, Sequential_Error);

		let Parallel_Last = Hosted::Remap::Parallel::GroupByKey::Fn(
			Entries.clone(),

			&Plan,

			CollisionPolicy::<AddCount>::LastWinsSequential,

			Some(&Pool),
		)
		.expect("last wins");

		assert_eq!(Parallel_Last, Sequential_Last);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_WidenNested_Matches_Sequential_Across_Workers() {

	let Plan = Widen::New(KeepKey::<usize>::New());

	let Entries = vec![
		Entry::New(0usize, 10usize),

		Entry::New(2usize, 20usize),

		Entry::New(1usize, 30usize),
	];

	let Sequential =
		Hosted::Remap::Parallel::WidenNested::Fn(Entries.clone(), &Plan, None)
			.expect("sequential");

	assert_eq!(Sequential.get(&0).and_then(|Map| Map.get(&0)), Some(&10));

	assert_eq!(Sequential.get(&1).and_then(|Map| Map.get(&1)), Some(&30));

	assert_eq!(Sequential.get(&2).and_then(|Map| Map.get(&2)), Some(&20));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::WidenNested::Fn(
			Entries.clone(),

			&Plan,

			Some(&Pool),
		)
		.expect("parallel");

		assert_eq!(Parallel, Sequential);
	}
}

#[test]
fn FoldGrouped_Claims_Duplicate_Destination_Before_Folding() {

	let Combine = CountedCombine { Calls: std::cell::Cell::new(0) };

	let Groups = vec![
		Grouped::New(0u32, vec![(0u32, 1usize), (1u32, 2usize)]),

		Grouped::New(0u32, vec![(2u32, 3usize), (3u32, 4usize)]),
	];

	let Error = Hosted::Remap::FoldGrouped::Fn(
		Groups,

		&Combine,

		FoldOrder::SourceOrder,
	)
	.expect_err("duplicate");

	assert_eq!(Error, RemapError::InvalidPlan("duplicate destination group"));

	assert_eq!(Combine.Calls.get(), 1);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_WidenNested_Duplicate_And_Projection_Error_Parity() {

	let Plan = Widen::New(MapKey::<u32, u32, _>::New(
		|Key: &u32| -> Result<u32, ProjectError> {
			if *Key == 9 { Err(ProjectError::InvalidKey) } else { Ok(*Key) }
		},
	));

	let Duplicate_Then_Failure = vec![
		Entry::New(1u32, 10usize),

		Entry::New(1u32, 20usize),

		Entry::New(9u32, 30usize),
	];

	let Sequential = Hosted::Remap::Parallel::WidenNested::Fn(
		Duplicate_Then_Failure.clone(),

		&Plan,

		None,
	)
	.expect_err("duplicate");

	assert_eq!(Sequential, RemapError::InvalidPlan("duplicate widened entry"));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::WidenNested::Fn(
			Duplicate_Then_Failure.clone(),

			&Plan,

			Some(&Pool),
		)
		.expect_err("duplicate");

		assert_eq!(Parallel, Sequential);
	}

	let Failure_Then_Duplicate = vec![
		Entry::New(9u32, 10usize),

		Entry::New(1u32, 20usize),

		Entry::New(1u32, 30usize),
	];

	let Sequential = Hosted::Remap::Parallel::WidenNested::Fn(
		Failure_Then_Duplicate.clone(),

		&Plan,

		None,
	)
	.expect_err("projection");

	assert_eq!(Sequential, RemapError::Project(ProjectError::InvalidKey));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::WidenNested::Fn(
			Failure_Then_Duplicate.clone(),

			&Plan,

			Some(&Pool),
		)
		.expect_err("projection");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_GroupByKey_Projection_Error_Parity() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			if *Key == 9 { Err(ProjectError::InvalidKey) } else { Ok(*Key) }
		});

	let Entries = vec![
		Entry::New(0u32, 1usize),

		Entry::New(0u32, 2usize),

		Entry::New(9u32, 3usize),
	];

	let Sequential = Hosted::Remap::Parallel::GroupByKey::Fn(
		Entries.clone(),

		&Plan,

		CollisionPolicy::<AddCount>::Reject,

		None,
	)
	.expect_err("projection");

	assert_eq!(Sequential, RemapError::Project(ProjectError::InvalidKey));

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::GroupByKey::Fn(
			Entries.clone(),

			&Plan,

			CollisionPolicy::<AddCount>::Reject,

			Some(&Pool),
		)
		.expect_err("projection");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterDense_Reports_Destination_Out_Of_Bounds() {

	let Layout = Layout::RowMajor(vec![4]).expect("layout");

	let Entries = vec![Entry::New(9usize, 1usize)];

	let Plan = Verified::<KeepKey<usize>>::Certify(KeepKey::<usize>::New())
		.expect("verified");

	let Sequential = Hosted::Remap::Parallel::ScatterDense::Verified(
		&Entries, &Plan, &Layout, None,
	)
	.expect_err("bounds");

	assert_eq!(
		Sequential,

		RemapError::DestinationOutOfBounds { Destination: 9usize, Length: 4 }
	);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterDense::Verified(
			&Entries,

			&Plan,

			&Layout,

			Some(&Pool),
		)
		.expect_err("bounds");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_ScatterDense_Reports_Allocation_Failure() {

	let Layout =
		Layout::New(vec![usize::MAX], vec![1], 0).expect("oversized layout");

	let Entries: Vec<Entry<usize, usize>> = Vec::new();

	let Plan = Verified::<KeepKey<usize>>::Certify(KeepKey::<usize>::New())
		.expect("verified");

	let Sequential = Hosted::Remap::Parallel::ScatterDense::Verified(
		&Entries, &Plan, &Layout, None,
	)
	.expect_err("allocation");

	assert_eq!(
		Sequential,

		RemapError::InvalidPlan("dense destination allocation failed")
	);

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Parallel = Hosted::Remap::Parallel::ScatterDense::Verified(
			&Entries,

			&Plan,

			&Layout,

			Some(&Pool),
		)
		.expect_err("allocation");

		assert_eq!(Parallel, Sequential);
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldGrouped_Respects_SortedKey_And_BalancedTree() {

	let Groups = vec![Grouped::New(
		0u32,

		vec![
			(3u32, "d".to_string()),

			(0u32, "a".to_string()),

			(1u32, "b".to_string()),
		],
	)];

	for Order in [FoldOrder::SortedKey, FoldOrder::BalancedTree] {
		let Sequential = Hosted::Remap::Parallel::FoldGrouped::Fn(
			Groups.clone(),

			&JoinText,

			Order,

			None,
		)
		.expect("sequential");

		assert_eq!(Sequential.get(&0).map(String::as_str), Some("abd"));

		for Workers in [1usize, 2, 4] {
			let Pool = Hosted::Execution::Rayon::Build(
				Workers,

				Hosted::Execution::Topology::RAYON_STACK_BYTES,
			)
			.expect("pool");

			let Parallel = Hosted::Remap::Parallel::FoldGrouped::Fn(
				Groups.clone(),

				&JoinText,

				Order,

				Some(&Pool),
			)
			.expect("parallel");

			assert_eq!(Parallel, Sequential);
		}
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_GroupByKey_Respects_SortedKey_And_BalancedTree() {

	let Plan =
		MapKey::<u32, u32, _>::New(|Key: &u32| -> Result<u32, ProjectError> {
			Ok(*Key % 2)
		});

	let Entries = vec![
		Entry::New(3u32, "d".to_string()),

		Entry::New(0u32, "a".to_string()),

		Entry::New(1u32, "b".to_string()),

		Entry::New(2u32, "c".to_string()),

		Entry::New(5u32, "f".to_string()),

		Entry::New(4u32, "e".to_string()),
	];

	for Order in [FoldOrder::SortedKey, FoldOrder::BalancedTree] {
		let Sequential = Hosted::Remap::Parallel::GroupByKey::Fn(
			Entries.clone(),

			&Plan,

			CollisionPolicy::<JoinText>::Reduce { Combine: JoinText, Order },

			None,
		)
		.expect("sequential");

		assert_eq!(Sequential.get(&0).map(String::as_str), Some("ace"));

		assert_eq!(Sequential.get(&1).map(String::as_str), Some("bdf"));

		for Workers in [1usize, 2, 4] {
			let Pool = Hosted::Execution::Rayon::Build(
				Workers,

				Hosted::Execution::Topology::RAYON_STACK_BYTES,
			)
			.expect("pool");

			let Parallel = Hosted::Remap::Parallel::GroupByKey::Fn(
				Entries.clone(),

				&Plan,

				CollisionPolicy::<JoinText>::Reduce {
					Combine: JoinText,
					Order,
				},

				Some(&Pool),
			)
			.expect("parallel");

			assert_eq!(Parallel, Sequential);
		}
	}
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Parallel_FoldCanonical_Left_Folds_With_Pool_Stay_Sequential() {

	let Values = vec!["d".to_string(), "a".to_string(), "b".to_string()];

	let Sequential = Hosted::Remap::Parallel::FoldCanonical::Fn(
		Values.clone(),

		&JoinText,

		FoldOrder::SourceOrder,

		None,
	)
	.expect("sequential");

	assert_eq!(Sequential, "dab");

	for Workers in [1usize, 2, 4] {
		let Pool = Hosted::Execution::Rayon::Build(
			Workers,

			Hosted::Execution::Topology::RAYON_STACK_BYTES,
		)
		.expect("pool");

		let Source = Hosted::Remap::Parallel::FoldCanonical::Fn(
			Values.clone(),

			&JoinText,

			FoldOrder::SourceOrder,

			Some(&Pool),
		)
		.expect("source");

		assert_eq!(Source, Sequential);

		let Sorted = Hosted::Remap::Parallel::FoldCanonical::Fn(
			Values.clone(),

			&JoinText,

			FoldOrder::SortedKey,

			Some(&Pool),
		)
		.expect("sorted");

		assert_eq!(Sorted, "dab");
	}
}

use Hosted::Remap::{
	AffinePacking::AffinePacking,
	AssociativeCombine::AssociativeCombine,
	BitSwizzle::BitSwizzle,
	Collision::Collision,
	CollisionPolicy::CollisionPolicy,
	Combine::Combine,
	CommutativeCombine::CommutativeCombine,
	ComponentProduct::ComponentProduct,
	Compose::Compose,
	ContiguousModulo::ContiguousModulo,
	DenseView::DenseView,
	Entry::Entry,
	EntryDescriptor::EntryDescriptor,
	FoldOrder::FoldOrder,
	FullRankAffine::FullRankAffine,
	Grouped::Grouped,
	KeepKey::KeepKey,
	Layout::Layout,
	LiftKeyMap::LiftKeyMap,
	MapKey::MapKey,
	MonotoneAffine::MonotoneAffine,
	Permute::Permute,
	ProjectError::ProjectError,
	Refusal::Refusal,
	RefusalReason::RefusalReason,
	RemapDescriptor::RemapDescriptor,
	RemapError::RemapError,
	RepairHint::RepairHint,
	Scanned::Scanned,
	StructuralInjectivity::StructuralInjectivity,
	StructuralProof::StructuralProof,
	Truncate::Truncate,
	Verified::Verified,
	Widen::Widen,
	WidenBy::WidenBy,
};
