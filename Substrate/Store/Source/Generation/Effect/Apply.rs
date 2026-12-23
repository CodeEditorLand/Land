//! # LibraryStore::Generation::Effect::Apply: execute a generation effect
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
//! - `Fn(<Effect>, <DryRun>, <Store>, <Stage>) -> Result<Outcome, String>`:
//!   validates through `Effect::Enum::Validate`, then maps each effect:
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
//!   `Eliminate::Emit::Form_Checked` (which gates `.ts` through the shared tsrs
//!   gate), validates `.mts`/`.cts`/`.tsx` through
//!   `Codegen::Table::Validate_At`/`TypeCheck::Gate` and writes through
//!   `Hosted::File`.
//!
//! Because: one interpreter maps every generation effect to the same write,
//! delete, receipt and watch behaviour, so a dry run and a real run differ only
//! in the stage calls and receipts stay in the store.

use std::path::Path;

use super::Enum;

/// The single write stage the interpreter drives.
pub trait Stage {
	/// Form and write `Bytes` at `At` under `Producer`; answer whether the
	/// file changed.
	///
	/// # Errors
	///
	/// Returns the stage's refusal (parse or write).
	fn Write(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String>;

	/// Form `Bytes` at `At` under `Producer` and compare with the file on disk
	/// without writing; answer whether the bytes differ.
	///
	/// # Errors
	///
	/// Returns the stage's refusal (parse or read).
	fn Changed(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String>;

	/// Remove `At`; answer whether it existed.
	///
	/// # Errors
	///
	/// Returns the stage's refusal.
	fn Delete(&self, At:&Path) -> Result<bool, String>;
}

/// What one effect application did, or would do in a dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
	/// The canonical effect name (`Write`, `Delete`, `Record`, `Watch`).
	pub Effect:String,

	/// The path the effect touches, when it touches one.
	pub Path:Option<String>,

	/// Whether the file changed (`Write`) or existed (`Delete`).
	pub Changed:bool,

	/// The receipt identity (`Record`), or `None`.
	pub Receipt:Option<String>,

	/// The producer the effect names, when it names one.
	pub Producer:Option<String>,
}

/// Apply one effect through `Stage`, honoring `DryRun` and recording receipts.
///
/// # Errors
///
/// Returns an invalid-effect refusal, a stage refusal or a receipt-store
/// refusal.
pub fn Fn(
	Effect:&Enum,

	DryRun:bool,

	Store:Option<&Path>,

	Stage:&dyn Stage,
) -> Result<Outcome, String> {
	Effect.Validate()?;

	let Name = Effect.Text().to_string();

	match Effect {
		Enum::Write { Path, Bytes, Producer } => {
			let At = Path::new(Path);

			let Changed = match DryRun {
				true => Stage.Changed(At, Bytes, Producer)?,

				false => Stage.Write(At, Bytes, Producer)?,
			};

			Ok(Outcome {
				Effect:Name,

				Path:Some(Path.clone()),

				Changed,

				Receipt:None,

				Producer:Some(Producer.clone()),
			})
		},

		Enum::Delete { Path } => {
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

			Ok(Outcome {
				Effect:Name,

				Path:Some(Path.clone()),

				Changed:Existed,

				Receipt:None,

				Producer:None,
			})
		},

		Enum::Record { Receipt, Produced_By } => {
			if !DryRun {
				let Store = Store.ok_or_else(|| {
					String::from(
						"a generation record needs a store to record its \
						 receipt",
					)
				})?;

				let Row = crate::Receipt::Type {
					Element:Produced_By.clone(),

					Gate:String::from("Generation::Effect::Record"),

					ID:Receipt.clone(),

					Output:Projective::File::Digest_Of(Receipt),

					Revision:String::from("working-tree"),

					Rule:String::from("generation:record"),

					Verdict:String::from("recorded"),
				};

				crate::Receipt::Write_With(
					Store,
					&[Row],
					"generation:record",
					"receipts",
				)?;
			}

			Ok(Outcome {
				Effect:Name,

				Path:None,

				Changed:false,

				Receipt:Some(Receipt.clone()),

				Producer:Some(Produced_By.clone()),
			})
		},

		Enum::Watch { Path } => {
			Ok(Outcome {
				Effect:Name,

				Path:Some(Path.clone()),

				Changed:false,

				Receipt:None,

				Producer:None,
			})
		},
	}
}
