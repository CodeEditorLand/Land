//! # Carrier::Ontology::SelfSolution::Description: plane expansion and register extension feed
//!
//! ## Contract
//!
//! - Plane_Categories is the closed self-description category list per
//!   realization plane: Module, Function, Build, Product, Test, Documentation,
//!   Agent, Task.
//! - Plane_Root is the canonical owning source root of one realization plane.
//! - Plane_Requirements(Plane) builds one RequiredContainer row per category
//!   with ContainerID Plane:<Plane>:<Category>, Owner <Plane>, Plane <Plane>
//!   and Status Described (covered, verification pending);
//!   Plane_Projections(Plane) builds one idempotent Projection row per category
//!   with Target <Root>#<Category>, Kind mapped from the category, Generator
//!   Carrier::Ontology::SelfSolution::Description and Realization
//!   Realization:<Plane>.
//! - Extend_Register(Register, Extra_Requirements, Extra_Projections) is the
//!   generic feed: it adds required Containers to the register scope (unique by
//!   ContainerID), registers extra Projection rows, attaches every projection
//!   of a realization to that realization, refreshes the SystemDescriptor
//!   projection list and digest, re-solves, rebuilds realize rows and
//!   conformance rows, re-verifies the digest-keyed fixed point with the
//!   current residual gap count, refreshes the system root and re-validates the
//!   register. No hand-maintained table exists outside the feed.
//! - Feedability: Maintain::Functionality::Catalog rows are projected to
//!   RequiredContainer rows (ContainerID Functionality:<ID>, Kind
//!   <FunctionalityFamily>, Owner <Owner>, Plane LandRust, Status <State>) and
//!   passed through Extend_Register; every module/function/build/product/
//!   test/documentation/agent/task row of the canonical catalog therefore joins
//!   Scope:Land.
//!
//! ## Limits
//!
//! - In-memory register extension only; persistence lives in Store::Derived and
//!   Maintain Derivation/Catalog registration is tracked by follow-up tasks.

/// Closed self-description categories per realization plane.
pub const Plane_Categories: &[&str] = &[
	"Module",
	"Function",
	"Build",
	"Product",
	"Test",
	"Documentation",
	"Agent",
	"Task",
];

/// Canonical owning source root of one realization plane.
pub fn Plane_Root(
	Plane: super::RealizationRow::RealizationPlane::Enum,
) -> &'static str {
	match Plane {
		super::RealizationRow::RealizationPlane::Enum::LandRust => {
			"Substrate/Carrier"
		},

		super::RealizationRow::RealizationPlane::Enum::LandTypeScript => {
			"Element/Common/TypeScript"
		},

		super::RealizationRow::RealizationPlane::Enum::VSCodeRust => "Element",

		super::RealizationRow::RealizationPlane::Enum::VSCodeNode => {
			"Element/Mountain"
		},

		super::RealizationRow::RealizationPlane::Enum::BuildSystem => {
			"Element/Maintain/Configuration/Source/Build"
		},

		super::RealizationRow::RealizationPlane::Enum::ProductPlane => {
			"Element/Mountain/Configuration/Source/ApplicationState"
		},
	}
}

/// Canonical projection kind of one self-description category.
pub fn Category_Projection_Kind(Category: &str) -> crate::ProjectionKind::Enum {
	match Category {
		"Module" => crate::ProjectionKind::Enum::Catalog,

		"Function" => crate::ProjectionKind::Enum::Rust,

		"Build" => crate::ProjectionKind::Enum::BuildArtifact,

		"Product" => crate::ProjectionKind::Enum::Dispatch,

		"Test" => crate::ProjectionKind::Enum::Test,

		"Documentation" => crate::ProjectionKind::Enum::Documentation,

		"Agent" => crate::ProjectionKind::Enum::Catalog,

		"Task" => crate::ProjectionKind::Enum::Catalog,

		_ => crate::ProjectionKind::Enum::Catalog,
	}
}

/// Builds the required Container rows of one realization plane across every
/// category.
pub fn Plane_Requirements(
	Plane: super::RealizationRow::RealizationPlane::Enum,
) -> Vec<super::Scope::RequiredContainer::Struct> {
	let mut Out: Vec<super::Scope::RequiredContainer::Struct> = Vec::new();

	for Category in Plane_Categories {
		Out.push(super::Scope::RequiredContainer::Struct::New(
			&format!("Plane:{}:{}", Plane.As_Str(), Category),
			&format!("{} {}", Plane.As_Str(), Category),
			Category,
			"Plane",
			Plane.As_Str(),
			crate::NoticeStatus::Enum::Described,
			true,
		));
	}

	Out
}

/// Builds the idempotent projection descriptors of one realization plane across
/// every category.
pub fn Plane_Projections(
	Plane: super::RealizationRow::RealizationPlane::Enum,
) -> Vec<crate::Projection> {
	let Root = Plane_Root(Plane);

	let Realization = format!("Realization:{}", Plane.As_Str());

	let Generator = "Carrier::Ontology::SelfSolution::Description";

	let mut Out: Vec<crate::Projection> = Vec::new();

	for Category in Plane_Categories {
		let Target = format!("{Root}#{Category}");

		let Kind = Category_Projection_Kind(Category);

		let Digest = super::Projection::Digest_Of_Projection(
			Kind,
			"SystemDescriptor:Land",
			&Target,
			Generator,
			&Realization,
		);

		Out.push(super::Projection::New_Projection(
			Kind,
			"SystemDescriptor:Land",
			&Target,
			Generator,
			&Realization,
			&Digest,
		));
	}

	Out
}

/// Projects canonical Functionality rows into required Container rows and
/// explicit residual gap Placeholders.
pub fn Functionality_Requirements(
	Rows: &[crate::Functionality],
) -> (Vec<super::Scope::RequiredContainer::Struct>, Vec<crate::Placeholder>) {
	let mut Requirements: Vec<super::Scope::RequiredContainer::Struct> =
		Vec::new();

	let mut Gaps: Vec<crate::Placeholder> = Vec::new();

	for Row in Rows {
		let Absent = matches!(
			Row.Body.State,
			crate::NoticeStatus::Enum::Missing
				| crate::NoticeStatus::Enum::Stub
				| crate::NoticeStatus::Enum::FallbackOnly
				| crate::NoticeStatus::Enum::Disabled
		);

		if Absent {
			let State = match Row.Body.State {
				crate::NoticeStatus::Enum::Stub => {
					crate::PlaceholderState::Enum::Stub
				},

				crate::NoticeStatus::Enum::FallbackOnly => {
					crate::PlaceholderState::Enum::FallbackOnly
				},

				_ => crate::PlaceholderState::Enum::Missing,
			};

			Gaps.push(crate::Placeholder::From_Body(
				format!("Placeholder:Functionality:{}", Row.Body.ID),
				crate::PlaceholderFields::Struct {
					Slot: String::from("Functionality"),
					Expected: Row.Body.Name.clone(),
					ExpectedContainer: String::from("Scope:Land"),
					State,
					Required: false,
					Provenance: String::from(
						"Functionality catalog absence state",
					),
					..crate::PlaceholderFields::Struct::default()
				},
			));
		} else {
			Requirements.push(super::Scope::RequiredContainer::Struct::New(
				&format!("Functionality:{}", Row.Body.ID),
				&Row.Body.Name,
				Row.Body.Family.As_Str(),
				&Row.Body.Owner,
				super::RealizationRow::RealizationPlane::Enum::LandRust
					.As_Str(),
				Row.Body.State,
				true,
			));
		}
	}

	(Requirements, Gaps)
}

/// Extends one self-solution register with extra required Containers and
/// projections and re-verifies it.
pub fn Extend_Register(
	Register: &mut super::Register::SelfSolutionRegister,

	Extra_Requirements: Vec<super::Scope::RequiredContainer::Struct>,

	Extra_Projections: Vec<crate::Projection>,
) -> Result<(), String> {
	Extend_Register_With_Gaps(
		Register,
		Extra_Requirements,
		Extra_Projections,
		Vec::new(),
	)
}

/// Extends one self-solution register with required Containers, projections and
/// explicit residual gap Placeholders.
pub fn Extend_Register_With_Gaps(
	Register: &mut super::Register::SelfSolutionRegister,

	Extra_Requirements: Vec<super::Scope::RequiredContainer::Struct>,

	Extra_Projections: Vec<crate::Projection>,

	Extra_Gaps: Vec<crate::Placeholder>,
) -> Result<(), String> {
	for Gap in Extra_Gaps {
		Register.Register_Residual_Gap(Gap);
	}

	let Scope_ID = Register.Body.ScopeID.clone();

	if let Some(Scope) = Register.Body.Scopes.get_mut(&Scope_ID) {
		for Row in Extra_Requirements {
			if !Scope
				.Body
				.Required
				.iter()
				.any(|Each| Each.ContainerID == Row.ContainerID)
			{
				Scope.Body.Required.push(Row);
			}
		}
	} else {
		return Err(format!(
			"self-solution: scope {Scope_ID} does not resolve"
		));
	}

	for Row in Extra_Projections {
		Register.Register_Projection(Row);
	}

	let Realization_IDs: Vec<String> = Register
		.Body
		.Realizations
		.values()
		.map(|Each| Each.Body.RealizationID.clone())
		.collect();

	for Realization_ID in &Realization_IDs {
		let Projection_IDs: Vec<String> = Register
			.Body
			.Projections
			.values()
			.filter(|Each| Each.Body.Realization == *Realization_ID)
			.map(|Each| Each.Id().to_string())
			.collect();

		if let Some(Row) = Register.Body.Realizations.get_mut(Realization_ID) {
			for ID in Projection_IDs {
				if !Row.Body.ProjectionIDs.contains(&ID) {
					Row.Body.ProjectionIDs.push(ID);
				}
			}

			Row.Refresh_Digest();
		}
	}

	let Descriptor_ID = Register.Body.DescriptorID.clone();

	let mut Descriptor = match Register.Body.Descriptors.get(&Descriptor_ID) {
		Some(Row) => Row.clone(),

		None => {
			return Err(format!(
				"self-solution: descriptor {Descriptor_ID} does not resolve"
			));
		},
	};

	let mut Projection_IDs: Vec<String> = Register
		.Body
		.Projections
		.values()
		.map(|Each| Each.Id().to_string())
		.collect();

	Projection_IDs.sort();

	Descriptor.Body.ProjectionIDs = Projection_IDs.clone();

	Descriptor.Refresh_Digest();

	Register.Register_Descriptor(Descriptor.clone());

	Register.Register_Solve(super::Operation::Solve::New(&Descriptor));

	let Realizations: Vec<super::RealizationRow::Realization> =
		Register.Body.Realizations.values().cloned().collect();

	let Projections: Vec<crate::Projection> =
		Register.Body.Projections.values().cloned().collect();

	for Row in &Projections {
		Register.Register_Realize(super::Operation::Realize::From_Projection(
			Row,
			&Row.Body.Realization,
		));
	}

	let Scope = match Register.Body.Scopes.get(&Scope_ID) {
		Some(Row) => Row.clone(),

		None => {
			return Err(format!(
				"self-solution: scope {Scope_ID} does not resolve"
			));
		},
	};

	for Row in &Realizations {
		let mut Conformance_Row = super::ConformanceRow::Build_Conformance(
			&Descriptor,
			Row,
			&Projections,
			&Scope,
		);

		let Certificate = super::CertificateRow::Certificate::New(
			super::CertificateRow::CertificateFamily::Enum::Conformance,
			&Conformance_Row.Body.ConformanceID,
			&Scope_ID,
			&super::Digest::Digest_Text(&format!(
				"{}|{}|{}",
				Conformance_Row.Body.ConformanceID,
				Conformance_Row.Body.Passed.Value(),
				Conformance_Row.Body.Total.Value()
			)),
			Conformance_Row.Body.Holds,
			"Carrier::Ontology::SelfSolution::Description::Extend_Register",
			vec![super::EvidenceRow::Evidence_ID(
				super::EvidenceRow::EvidenceFamily::Enum::Realization,
				&Row.Body.RealizationID,
			)],
			"conformance checks recomputed after register extension",
		);

		Conformance_Row.Body.CertificateID = Certificate.Id().to_string();

		Register.Register_Certificate(Certificate);

		Register.Register_Evidence(super::EvidenceRow::Evidence::New(
			super::EvidenceRow::EvidenceFamily::Enum::Realization,
			&Row.Body.RealizationID,
			&Row.Body.Root,
			&Row.Body.Digest,
			crate::ContainerWeight::New(1),
			Conformance_Row.Body.Holds,
		));

		Register.Register_Conformance(Conformance_Row);
	}

	let Residual = Register.Unresolved_Residual_Gap_Count();

	let System_ID = Register.Body.SystemID.clone();

	let (Verify, FixedPoint, Certificate) =
		super::Operation::Verify_Fixed_Point(
			&System_ID,
			&Descriptor,
			&Realizations,
			&Projections,
			Residual,
		);

	Register.Register_VerifyFixedPoint(Verify);

	Register.Register_FixedPoint(FixedPoint.clone());

	Register.Register_Certificate(Certificate);

	Register.Register_Evidence(super::EvidenceRow::Evidence::New(
		super::EvidenceRow::EvidenceFamily::Enum::Digest,
		&FixedPoint.Body.FixedPointID,
		"Substrate/Carrier/Source/Ontology/SelfSolution/Description.rs",
		&super::Digest::Digest_Text(&format!(
			"{}|{}",
			FixedPoint.Body.DescriptorDigest, FixedPoint.Body.RealizedDigest
		)),
		crate::ContainerWeight::New(1),
		FixedPoint.Body.Equivalent,
	));

	let Certificate_IDs: Vec<String> = Register
		.Body
		.Certificates
		.values()
		.map(|Each| Each.Id().to_string())
		.collect();

	let Gap_IDs: Vec<String> = Register
		.Body
		.ResidualGaps
		.iter()
		.map(|Each| Each.Id().to_string())
		.collect();

	if let Some(Row) = Register.Body.Systems.get_mut(&System_ID) {
		Row.Body.Projections = Projection_IDs;

		Row.Body.FixedPointID = FixedPoint.Body.FixedPointID.clone();

		Row.Body.CertificateIDs = Certificate_IDs;

		Row.Body.ResidualGaps = Gap_IDs;
	}

	Register.Validate()?;

	Ok(())
}
