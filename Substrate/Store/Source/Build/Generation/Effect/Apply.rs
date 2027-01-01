//! # LibraryStore::Build::Generation::Effect::Apply: execute a generation effect
//!
//! ## Contract
//!
//! - `Stage`: the single write stage the interpreter drives: `Write(<At>,
//!   <Bytes>, <Producer>) -> Result<bool, String>` forms and writes the bytes
//!   and answers whether the file changed; `Changed(<At>, <Bytes>, <Producer>)
//!   -> Result<bool, String>` forms and compares without writing; `Delete(<At>)
//!   -> Result<bool, String>` removes one path and answers whether it existed.
//! - `Outcome`: one applied effect: its canonical name, touched path, changed
//!   answer, receipt identity and producer.
//! - `Fn(<Effect>, <DryRun>, <Store>, <Stage>) ->
//!   Result<Outcome::ApplyOutcomeRow, String>`: validates through
//!   `Effect::GenerationEffect::Validate`, then maps each effect:
//!   - `Write`: a dry run calls `Stage::Changed`; a real run calls
//!     `Stage::Write`; the stage stamps provenance, never this module.
//!   - `Delete`: a dry run checks existence without removing; a real run calls
//!     `Stage::Delete`.
//!   - `Record`: a dry run returns the receipt without writing; a real run
//!     writes one `Receipt` row through `Receipt::Write_With` and refuses a
//!     missing store.
//!   - `Watch`: returns the watched path as an intent and never touches disk.
//! - `MUST` never write, delete or record in a dry run (mechanism: the dry-run
//!   branches).
//!
//! ## Limits
//!
//! - Does not implement a watcher; `Watch` is a recorded intent for the caller.
//! - Does not record a `ProducedBy` edge: the effect carries no profile, binary
//!   digest or lock digest; the producer survives on the receipt row and on the
//!   write provenance.
//! - Does not own the write stage; `Maintain`'s codegen stage forms through
//!   `Eliminate::Stage::Emit::Form::Checked::Fn` (which gates `.ts` through the
//!   shared tsrs gate), validates `.mts`/`.cts`/`.tsx` through
//!   `Codegen::Engine::Table::ValidateAt::Fn`/`TypeCheck::Gate` and writes
//!   through `Hosted::File`.
//!
//! Because: one interpreter maps every generation effect to the same write,
//! delete, receipt and watch behaviour, so a dry run and a real run differ only
//! in the stage calls and receipts stay in the store.

pub mod Stage;

pub mod Outcome;

/// Apply one effect through `Stage`, honoring `DryRun` and recording receipts.
///
/// # Errors
///
/// Returns an invalid-effect refusal, a stage refusal or a receipt-store
/// refusal.
pub fn Fn(
	Effect: &GenerationEffect,

	DryRun: bool,

	Store: Option<&Path>,

	Stage: &dyn Stage::ApplyStageTrait,
) -> Result<Outcome::ApplyOutcomeRow, String> {
	Effect.Validate()?;

	let Name = Effect.Text().to_string();

	match Effect {
		GenerationEffect::Write { Path, Bytes, Producer } => {
			let At = Path::new(Path);

			let Changed = match DryRun {
				true => Stage.Changed(At, Bytes, Producer)?,

				false => Stage.Write(At, Bytes, Producer)?,
			};

			Ok(Outcome::ApplyOutcomeRow {
				Effect: Name,

				Path: Some(Path.clone()),

				Changed,

				Receipt: None,

				Producer: Some(Producer.clone()),
			})
		},

		GenerationEffect::Delete { Path } => {
			let At = Path::new(Path);

			let Existed = match DryRun {
				true => {
					match std::fs::metadata(At) {
						Ok(Meta) => Meta.is_file(),

						Err(Cause)
							if Cause.kind() == std::io::ErrorKind::NotFound =>
						{
							false
						},

						Err(Cause) => {
							return Err(format!("{}: {Cause}", At.display()));
						},
					}
				},

				false => Stage.Delete(At)?,
			};

			Ok(Outcome::ApplyOutcomeRow {
				Effect: Name,

				Path: Some(Path.clone()),

				Changed: Existed,

				Receipt: None,

				Producer: None,
			})
		},

		GenerationEffect::Record { Receipt, Produced_By } => {
			if !DryRun {
				let Store = Store.ok_or_else(|| {
					String::from(
						"a generation record needs a store to record its \
						 receipt",
					)
				})?;

				crate::Workflow::Receipt::Write_With(
					Store,
					&[crate::Workflow::Receipt::Type {
						Element: Produced_By.clone(),

						Gate: String::from("Generation::Effect::Record"),

						ID: Receipt.clone(),

						Output: Projective::File::Digest_Of::Fn(Receipt),

						Revision: String::from("working-tree"),

						Rule: String::from("generation:record"),

						Verdict: String::from("recorded"),
					}],
					"generation:record",
					"receipts",
				)?;
			}

			Ok(Outcome::ApplyOutcomeRow {
				Effect: Name,

				Path: None,

				Changed: false,

				Receipt: Some(Receipt.clone()),

				Producer: Some(Produced_By.clone()),
			})
		},

		GenerationEffect::Watch { Path } => {
			Ok(Outcome::ApplyOutcomeRow {
				Effect: Name,

				Path: Some(Path.clone()),

				Changed: false,

				Receipt: None,

				Producer: None,
			})
		},
	}
}

use std::path::Path;

use Stage::ApplyStageTrait as _;

use super::GenerationEffect;
