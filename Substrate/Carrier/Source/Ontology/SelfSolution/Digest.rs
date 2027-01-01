//! # Carrier::Ontology::SelfSolution::Digest: deterministic content digests for self-solution rows
//!
//! ## Contract
//!
//! - Digest_Text is the canonical structural content digest (FNV-1a 64-bit, 16
//!   lowercase hex digits) over the canonical text encoding of one row;
//!   Digest_Part folds one labelled part.
//! - Digest_Descriptor, Digest_Realization, Digest_Projection, Digest_Solve,
//!   Digest_System and Digest_Register fold every canonical field in stable
//!   sorted order (ordered map order for maps, sorted ids for sets), so equal
//!   semantic rows produce equal digests and any changed realization,
//!   projection digest, required row or certificate changes the digest.
//! - The digest is a pure semantic identity over Carrier rows; persistence and
//!   stage caches use Hosted::Digest, and this function is the domain-neutral
//!   projection both sides agree on.
//!
//! ## Limits
//!
//! - Pure digest algebra only; no I/O, no clock, no persistence.

/// FNV-1a 64-bit canonical content digest rendered as 16 lowercase hex digits.
pub fn Digest_Text(Text: &str) -> String {
	let mut Hash: u64 = 0xCBF29CE484222325;

	for Byte in Text.as_bytes() {
		Hash ^= *Byte as u64;

		Hash = Hash.wrapping_mul(0x100000001B3);
	}

	format!("{Hash:016x}")
}

/// Folds one labelled part into a running digest text.
pub fn Digest_Part(Accumulator: &mut String, Label: &str, Value: &str) {
	Accumulator.push_str(Label);

	Accumulator.push('=');

	Accumulator.push_str(Value);

	Accumulator.push('\n');
}

/// Folds a sorted copy of one id list.
pub fn Digest_Sorted(Accumulator: &mut String, Label: &str, Values: &[String]) {
	let mut Sorted: Vec<String> = Values.to_vec();

	Sorted.sort();

	for Value in &Sorted {
		Digest_Part(Accumulator, Label, Value);
	}
}

/// Canonical digest of one projection descriptor.
pub fn Digest_Projection(Projection: &crate::Projection) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "Kind", Projection.Body.Kind.As_Str());

	Digest_Part(&mut Text, "Source", &Projection.Body.Source);

	Digest_Part(&mut Text, "Target", &Projection.Body.Target);

	Digest_Part(&mut Text, "Generator", &Projection.Body.Generator);

	Digest_Part(&mut Text, "Realization", &Projection.Body.Realization);

	Digest_Part(
		&mut Text,
		"Idempotent",
		if Projection.Body.Idempotent { "true" } else { "false" },
	);

	Digest_Part(&mut Text, "Digest", &Projection.Body.Digest);

	Digest_Text(&Text)
}

/// Canonical digest of one realization row.
pub fn Digest_Realization(
	Realization: &super::RealizationRow::Realization,
) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "RealizationID", &Realization.Body.RealizationID);

	Digest_Part(&mut Text, "Name", &Realization.Body.Name);

	Digest_Part(&mut Text, "Plane", Realization.Body.Plane.As_Str());

	Digest_Part(&mut Text, "Language", Realization.Body.Language.As_Str());

	Digest_Part(&mut Text, "Owner", &Realization.Body.Owner);

	Digest_Part(&mut Text, "Root", &Realization.Body.Root);

	Digest_Part(&mut Text, "DescriptorID", &Realization.Body.DescriptorID);

	Digest_Part(&mut Text, "Status", Realization.Body.Status.As_Str());

	Digest_Sorted(&mut Text, "Canonical", &Realization.Body.Canonical);

	Digest_Sorted(&mut Text, "ProjectionID", &Realization.Body.ProjectionIDs);

	Digest_Text(&Text)
}

/// Canonical digest of one system descriptor row (its own Digest field is
/// excluded).
pub fn Digest_Descriptor(
	Descriptor: &super::Descriptor::SystemDescriptor,
) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "DescriptorID", &Descriptor.Body.DescriptorID);

	Digest_Part(&mut Text, "Name", &Descriptor.Body.Name);

	Digest_Part(&mut Text, "MetaLevel", &Descriptor.Body.MetaLevel.to_string());

	Digest_Part(
		&mut Text,
		"ObjectLevel",
		&Descriptor.Body.ObjectLevel.to_string(),
	);

	Digest_Part(&mut Text, "ScopeID", &Descriptor.Body.ScopeID);

	let mut TypeIDs: Vec<String> = Descriptor
		.Body
		.Registry
		.Body
		.Descriptors
		.values()
		.map(|Each| Each.Body.TypeID.clone())
		.collect();

	TypeIDs.sort();

	for TypeID in &TypeIDs {
		Digest_Part(&mut Text, "TypeID", TypeID);

		if let Some(Row) = Descriptor.Body.Registry.Get(TypeID) {
			for Relation in &Row.Body.Relations {
				Digest_Part(
					&mut Text,
					"Relation",
					&format!(
						"{}|{}|{}|{}",
						Relation.Source,
						Relation.Relation.As_Str(),
						Relation.Target,
						Relation.Label
					),
				);
			}
		}
	}

	Digest_Sorted(&mut Text, "RealizationID", &Descriptor.Body.RealizationIDs);

	Digest_Sorted(&mut Text, "ProjectionID", &Descriptor.Body.ProjectionIDs);

	Digest_Text(&Text)
}

/// Canonical digest of one solve row (its own Digest field is excluded).
pub fn Digest_Solve(Solve: &super::Operation::Solve) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "SolveID", &Solve.Body.SolveID);

	Digest_Part(&mut Text, "DescriptorID", &Solve.Body.DescriptorID);

	Digest_Part(&mut Text, "ScopeID", &Solve.Body.ScopeID);

	Digest_Part(
		&mut Text,
		"Required",
		&Solve.Body.Required.Value().to_string(),
	);

	Digest_Sorted(&mut Text, "ProjectionID", &Solve.Body.ProjectionIDs);

	Digest_Part(&mut Text, "Status", Solve.Body.Status.As_Str());

	Digest_Text(&Text)
}

/// Canonical digest of one system root row.
pub fn Digest_System(System: &super::Root::System) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "SystemID", &System.Body.SystemID);

	Digest_Part(&mut Text, "Name", &System.Body.Name);

	Digest_Part(&mut Text, "MetaLevel", &System.Body.MetaLevel.to_string());

	Digest_Part(&mut Text, "ObjectLevel", &System.Body.ObjectLevel.to_string());

	Digest_Part(&mut Text, "DescriptorID", &System.Body.DescriptorID);

	Digest_Part(&mut Text, "ScopeID", &System.Body.ScopeID);

	Digest_Sorted(&mut Text, "RealizationID", &System.Body.Realizations);

	Digest_Sorted(&mut Text, "ProjectionID", &System.Body.Projections);

	Digest_Part(&mut Text, "FixedPointID", &System.Body.FixedPointID);

	Digest_Sorted(&mut Text, "CertificateID", &System.Body.CertificateIDs);

	Digest_Sorted(&mut Text, "ResidualGap", &System.Body.ResidualGaps);

	Digest_Text(&Text)
}

/// Canonical digest of the full self-solution register (folded row digests in
/// map order).
pub fn Digest_Register(
	Register: &super::Register::SelfSolutionRegister,
) -> String {
	let mut Text = String::new();

	Digest_Part(&mut Text, "RegisterID", &Register.Body.RegisterID);

	Digest_Part(&mut Text, "SystemID", &Register.Body.SystemID);

	Digest_Part(&mut Text, "DescriptorID", &Register.Body.DescriptorID);

	Digest_Part(&mut Text, "ScopeID", &Register.Body.ScopeID);

	for Row in Register.Body.Systems.values() {
		Digest_Part(&mut Text, "System", &Digest_System(Row));
	}

	for Row in Register.Body.Descriptors.values() {
		Digest_Part(&mut Text, "Descriptor", &Row.Body.Digest);
	}

	for Row in Register.Body.Realizations.values() {
		Digest_Part(&mut Text, "Realization", &Row.Body.Digest);
	}

	for Row in Register.Body.Projections.values() {
		Digest_Part(&mut Text, "Projection", &Digest_Projection(Row));
	}

	for Row in Register.Body.Solves.values() {
		Digest_Part(&mut Text, "Solve", &Row.Body.Digest);
	}

	for Row in Register.Body.Realizes.values() {
		Digest_Part(&mut Text, "Realize", &Row.Body.Digest);
	}

	for Row in Register.Body.FixedPoints.values() {
		Digest_Part(&mut Text, "FixedPoint", Row.Id());

		Digest_Part(
			&mut Text,
			"FixedPointDescriptor",
			&Row.Body.DescriptorDigest,
		);

		Digest_Part(&mut Text, "FixedPointRealized", &Row.Body.RealizedDigest);
	}

	for Row in Register.Body.VerifyFixedPoints.values() {
		Digest_Part(&mut Text, "VerifyFixedPoint", &Row.Body.DescriptorDigest);

		Digest_Part(
			&mut Text,
			"VerifyFixedPointRealized",
			&Row.Body.RealizedDigest,
		);
	}

	for Row in Register.Body.Equivalences.values() {
		Digest_Part(&mut Text, "Equivalence", Row.Id());
	}

	for Row in Register.Body.Parities.values() {
		Digest_Part(
			&mut Text,
			"Parity",
			&format!(
				"{}|{}|{}",
				Row.Id(),
				Row.Body.Passed.Value(),
				Row.Body.Total.Value()
			),
		);
	}

	for Row in Register.Body.Conformances.values() {
		Digest_Part(
			&mut Text,
			"Conformance",
			&format!(
				"{}|{}|{}",
				Row.Id(),
				Row.Body.Passed.Value(),
				Row.Body.Total.Value()
			),
		);
	}

	for Row in Register.Body.Certificates.values() {
		Digest_Part(
			&mut Text,
			"Certificate",
			&format!("{}|{}|{}", Row.Id(), Row.Body.Holds, Row.Body.Digest),
		);
	}

	for Row in Register.Body.Evidences.values() {
		Digest_Part(
			&mut Text,
			"Evidence",
			&format!("{}|{}|{}", Row.Id(), Row.Body.Valid, Row.Body.Digest),
		);
	}

	for Row in Register.Body.Scopes.values() {
		Digest_Part(
			&mut Text,
			"Scope",
			&format!("{}|{}", Row.Id(), Row.Body.Required.len()),
		);
	}

	for Row in &Register.Body.ResidualGaps {
		Digest_Part(
			&mut Text,
			"ResidualGap",
			&format!("{}|{}", Row.Id(), Row.Body.State.As_Str()),
		);
	}

	Digest_Text(&Text)
}
