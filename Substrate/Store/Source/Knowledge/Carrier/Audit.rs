//! # LibraryStore::Knowledge::Carrier::Audit: read-only law audit over the Carrier knowledge families
//!
//! ## Contract
//! - `Fn(<Store>) -> Result<Vec<String>, String>` MUST read the seven Carrier
//!   knowledge families through their typed readers and report every violation:
//!   family row validation failures, a Container facet naming another subject,
//!   a measurement subject or channel that resolves to no Container/Channel
//!   row, a Channel whose ChannelID differs from its row ID, and a placeholder
//!   whose state violates the placeholder law; a clean store yields an empty
//!   vector.
//! - Unresolved placeholder rows
//!   (Missing/Stub/Unresolved/Deferred/FallbackOnly) are countable through
//!   `ContainerPlaceholder::Unresolved`/`Missing_Or_Stub`, never silently
//!   dropped.
//!
//! ## Limits
//! - Report only; writes nothing and never fixes a row.

/// Every Carrier knowledge law violation found without writing.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<String>, String> {
	let mut Out: Vec<String> = Vec::new();

	let Containers = Container::Read(Store)?;

	let Channels = ContainerChannel::Read(Store)?;

	let Routes = ContainerRoute::Read(Store)?;

	let Deliveries = ContainerDelivery::Read(Store)?;

	let Facets = ContainerFacet::Read(Store)?;

	let Placeholders = ContainerPlaceholder::Read(Store)?;

	let Measurements = ContainerMeasurement::Read(Store)?;

	for Each in &Containers {
		if let Err(Why) = Container::Validate(Store, Each) {
			Out.push(format!("container `{}`: {Why}", Each.ID));
		}
	}

	for Each in &Channels {
		if let Err(Why) = ContainerChannel::Validate(Store, Each) {
			Out.push(format!("container-channel `{}`: {Why}", Each.ID));
		}
	}

	for Each in &Routes {
		if let Err(Why) = ContainerRoute::Validate(Store, Each) {
			Out.push(format!("container-route `{}`: {Why}", Each.ID));
		}
	}

	for Each in &Deliveries {
		if let Err(Why) = ContainerDelivery::Validate(Store, Each) {
			Out.push(format!("container-delivery `{}`: {Why}", Each.ID));
		}
	}

	for Each in &Facets {
		if let Err(Why) = ContainerFacet::Validate(Store, Each) {
			Out.push(format!("container-facet `{}`: {Why}", Each.Facet.ID));
		}

		if !Containers
			.iter()
			.any(|Container| Container.ID == Each.Facet.Subject)
		{
			Out.push(format!(
				"container-facet `{}` subject `{}` resolves to no container",
				Each.Facet.ID, Each.Facet.Subject
			));
		}
	}

	for Each in &Placeholders {
		if let Err(Why) = ContainerPlaceholder::Validate(Store, Each) {
			Out.push(format!("container-placeholder `{}`: {Why}", Each.ID));
		}
	}

	for Each in &Measurements {
		if let Err(Why) = ContainerMeasurement::Validate(Store, Each) {
			Out.push(format!("container-measurement `{}`: {Why}", Each.ID));
		}

		if !Containers.iter().any(|Container| Container.ID == Each.Subject) {
			Out.push(format!(
				"container-measurement `{}` subject `{}` resolves to no container",
				Each.ID, Each.Subject
			));
		}
	}

	for Each in &Containers {
		let Channel_ID = &Each.Channel.ChannelID;

		if !Channel_ID.is_empty()
			&& !Channels.iter().any(|Channel| &Channel.ID == Channel_ID)
		{
			Out.push(format!(
				"container `{}` channel `{}` resolves to no channel row",
				Each.ID, Channel_ID
			));
		}
	}

	Ok(Out)
}

use super::{
	Container,
	ContainerChannel,
	ContainerDelivery,
	ContainerFacet,
	ContainerMeasurement,
	ContainerPlaceholder,
	ContainerRoute,
};
