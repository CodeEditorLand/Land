//! # LibraryStore::Foundation::Family::Txn: run `Work` inside one write transaction: every `Write_Rows` and hook dispatch joins it; `Ok` commits and `Err` drops it so the whole unit is atomic

/// Run `Work` inside one write transaction: every `Write_Rows` and hook
/// dispatch inside joins the same transaction; `Ok` commits, `Err` drops the
/// transaction (redb aborts it) so the whole unit is atomic. A nested call
/// joins the active transaction instead of opening a second one.
pub fn Fn<T>(
	Store: &Path,

	Work: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Work();
	}

	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let mut Write = S!(Try(Inner.begin_write()))?;

	if Non_Durable::Fn() {
		// redb 5.0.1 refuses `Durability::None` in `SingleWriter` because
		// readers in other processes share the file and cannot see a commit
		// held only in this process's memory. Surface the refusal rather than
		// silently committing durably under an explicit opt-in.
		S!(Try(Write.set_durability(redb::Durability::None)))?;
	}

	Active.with(|Cell| *Cell.borrow_mut() = Some(Write));

	match Work() {
		Ok(Value) => {
			if let Some(Write) = Active.with(|Cell| Cell.borrow_mut().take()) {
				Record_Commitlog::Fn(&Write)?;

				Clear_Events::Fn(&Write)?;

				S!(Try(Write.commit()))?;
			}

			drop(Inner);

			Ok(Value)
		},

		Err(Why) => {
			Active.with(|Cell| *Cell.borrow_mut() = None);

			Pending_Events.with(|Cell| Cell.borrow_mut().clear());

			Pending_Writes.with(|Cell| Cell.borrow_mut().clear());

			drop(Inner);

			Err(Why)
		},
	}
}

use super::*;
