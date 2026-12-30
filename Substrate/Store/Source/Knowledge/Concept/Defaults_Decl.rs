//! # LibraryStore::Knowledge::Concept::Defaults_Decl

pub(super) fn Fn() -> Vec<Type> {

	let Row = |ID:&str,

	           Title:&str,

	           Family:&str,

	           Source:&str,

	           Definition:&str,

	           Status:&str| {
		let mut Each = Type {
			Definition:Definition.to_string(),

			Digest:String::new(),

			Family:Family.to_string(),

			ID:ID.to_string(),

			Source:Source.to_string(),

			Status:Status.to_string(),

			Title:Title.to_string(),
		};

		Each.Digest = Digest_For::Fn(&Each);

		Each
	};

	vec![
		Row(
			"Reducer",

			"Reducer",

			"Reducer",

			"spacetime",

			"the only way to mutate tables; one transaction per invocation",

			"Adopted",
		),

		Row(
			"Transaction",

			"Transaction",

			"Family",

			"spacetime",

			"a reducer and its hooks commit or roll back as one unit",

			"Adopted",
		),

		Row(
			"Context",

			"Invocation context",

			"Context",

			"spacetime",

			"sender, timestamp, connection and auth of the invocation",

			"Adopted",
		),

		Row(
			"Lifecycle",

			"Lifecycle",

			"Reducer",

			"spacetime",

			"Init, Connected, Disconnected and Upgrade reducers dispatched by \
			 lifecycle",
			"Adopted",
		),

		Row(
			"Schedule",

			"Schedule",

			"Schedule",

			"spacetime",

			"a row with a time triggers a reducer or procedure",

			"Adopted",
		),

		Row(
			"EventTable",

			"Event table",

			"Family",

			"spacetime",

			"rows visible inside the transaction and cleared at commit",

			"Adopted",
		),

		Row(
			"Hook",

			"Hook",

			"Hook",

			"land",

			"a reducer attached to a table write, inside the same transaction",

			"Adopted",
		),

		Row(
			"Connection",

			"Connection",

			"Connection",

			"land",

			"a declared edge between two reducers (Compose, After, Before)",

			"Adopted",
		),

		Row(
			"Commitlog",

			"Commitlog",

			"Commitlog",

			"spacetime",

			"append-only record of committed transactions (sequence, digest, \
			 write set)",
			"Partial",
		),

		Row(
			"Migration",

			"Migration",

			"Migration",

			"spacetime",

			"safe-change allow-list and schema-drift gate",

			"Partial",
		),

		Row(
			"Visibility",

			"Visibility",

			"Family",

			"spacetime",

			"Public or Internal visibility per family",

			"Adopted",
		),

		Row(
			"Freeze",

			"Freeze",

			"Freeze",

			"land",

			"a constant frozen for a build variant, self-sealing",

			"Adopted",
		),

		Row(
			"Lock",

			"Lock",

			"Lock",

			"land",

			"the sealed freeze set of one variant (count and set digest)",

			"Adopted",
		),

		Row(
			"View",

			"View",

			"View",

			"spacetime",

			"read-only derived declaration; refresh by Reading(table)",

			"Partial",
		),

		Row(
			"ProducedBy",

			"Producer edge",

			"Produced_By",

			"land",

			"which tool produced an artefact, at which profile, under which \
			 lock",
			"Adopted",
		),

		Row(
			"Subscription",

			"Subscription",

			"Subscription",

			"spacetime",

			"client query snapshot and deltas per transaction",

			"Planned",
		),

		Row(
			"Module",

			"Module",

			"Extension",

			"spacetime",

			"mountable namespaced module composition",

			"Partial",
		),
	]
}

use super::*;
