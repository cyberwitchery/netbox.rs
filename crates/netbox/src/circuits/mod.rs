//! circuits endpoints for providers, circuits, terminations, and virtual circuits.
//!
//! includes path queries for circuit and virtual circuit terminations.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let circuits = client.circuits().circuits().list(None).await?;
//! println!("{}", circuits.count);
//! # Ok(())
//! # }
//! ```
//!
//! path queries:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // get paths for a circuit termination
//! let paths = client.circuits().circuit_termination_paths(10).await?;
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::Resource;

#[cfg(test)]
mod tests {
    use crate::test_support::mock_client;
    use httpmock::prelude::*;
    use serde_json::json;

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn path_endpoints_use_expected_paths() {
        let server = MockServer::start();
        let client = mock_client(&server);

        let mock1 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/circuits/circuit-terminations/42/paths/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.circuits().circuit_termination_paths(42).await;
        mock1.assert();

        let mock2 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/circuits/virtual-circuit-terminations/10/paths/");
            then.status(200).json_body(json!({}));
        });
        let _ = client
            .circuits()
            .virtual_circuit_termination_paths(10)
            .await;
        mock2.assert();
    }
}

/// circuit model.
pub type Circuit = crate::models::Circuit;
/// circuit termination model.
pub type CircuitTermination = crate::models::CircuitTermination;
/// circuit type model.
pub type CircuitType = crate::models::CircuitType;
/// circuit group model.
pub type CircuitGroup = crate::models::CircuitGroup;
/// circuit group assignment model.
pub type CircuitGroupAssignment = crate::models::CircuitGroupAssignment;
/// provider model.
pub type Provider = crate::models::Provider;
/// provider network model.
pub type ProviderNetwork = crate::models::ProviderNetwork;
/// provider account model.
pub type ProviderAccount = crate::models::ProviderAccount;
/// virtual circuit model.
pub type VirtualCircuit = crate::models::VirtualCircuit;
/// virtual circuit termination model.
pub type VirtualCircuitTermination = crate::models::VirtualCircuitTermination;
/// virtual circuit type model.
pub type VirtualCircuitType = crate::models::VirtualCircuitType;

/// resource for circuit group assignments.
pub type CircuitGroupAssignmentsApi = Resource<crate::models::CircuitGroupAssignment>;
/// resource for circuit groups.
pub type CircuitGroupsApi = Resource<crate::models::CircuitGroup>;
/// resource for circuit terminations.
pub type CircuitTerminationsApi = Resource<crate::models::CircuitTermination>;
/// resource for circuit types.
pub type CircuitTypesApi = Resource<crate::models::CircuitType>;
/// resource for circuits.
pub type CircuitsResource = Resource<crate::models::Circuit>;
/// resource for provider accounts.
pub type ProviderAccountsApi = Resource<crate::models::ProviderAccount>;
/// resource for provider networks.
pub type ProviderNetworksApi = Resource<crate::models::ProviderNetwork>;
/// resource for providers.
pub type ProvidersApi = Resource<crate::models::Provider>;
/// resource for virtual circuit terminations.
pub type VirtualCircuitTerminationsApi = Resource<crate::models::VirtualCircuitTermination>;
/// resource for virtual circuit types.
pub type VirtualCircuitTypesApi = Resource<crate::models::VirtualCircuitType>;
/// resource for virtual circuits.
pub type VirtualCircuitsApi = Resource<crate::models::VirtualCircuit>;

/// api for circuits endpoints.
#[derive(Clone)]
pub struct CircuitsApi {
    client: Client,
}

impl CircuitsApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the circuit group assignments resource.
    pub fn circuit_group_assignments(&self) -> CircuitGroupAssignmentsApi {
        Resource::new(self.client.clone(), "circuits/circuit-group-assignments/")
    }

    /// returns the circuit groups resource.
    pub fn circuit_groups(&self) -> CircuitGroupsApi {
        Resource::new(self.client.clone(), "circuits/circuit-groups/")
    }

    /// returns the circuit terminations resource.
    pub fn circuit_terminations(&self) -> CircuitTerminationsApi {
        Resource::new(self.client.clone(), "circuits/circuit-terminations/")
    }

    /// returns the circuit types resource.
    pub fn circuit_types(&self) -> CircuitTypesApi {
        Resource::new(self.client.clone(), "circuits/circuit-types/")
    }

    /// returns the circuits resource.
    pub fn circuits(&self) -> CircuitsResource {
        Resource::new(self.client.clone(), "circuits/circuits/")
    }

    /// returns the provider accounts resource.
    pub fn provider_accounts(&self) -> ProviderAccountsApi {
        Resource::new(self.client.clone(), "circuits/provider-accounts/")
    }

    /// returns the provider networks resource.
    pub fn provider_networks(&self) -> ProviderNetworksApi {
        Resource::new(self.client.clone(), "circuits/provider-networks/")
    }

    /// returns the providers resource.
    pub fn providers(&self) -> ProvidersApi {
        Resource::new(self.client.clone(), "circuits/providers/")
    }

    /// returns the virtual circuit terminations resource.
    pub fn virtual_circuit_terminations(&self) -> VirtualCircuitTerminationsApi {
        Resource::new(
            self.client.clone(),
            "circuits/virtual-circuit-terminations/",
        )
    }

    /// returns the virtual circuit types resource.
    pub fn virtual_circuit_types(&self) -> VirtualCircuitTypesApi {
        Resource::new(self.client.clone(), "circuits/virtual-circuit-types/")
    }

    /// returns the virtual circuits resource.
    pub fn virtual_circuits(&self) -> VirtualCircuitsApi {
        Resource::new(self.client.clone(), "circuits/virtual-circuits/")
    }

    /// get paths for a circuit termination.
    pub async fn circuit_termination_paths(&self, id: i64) -> Result<CircuitTermination> {
        self.client
            .get(&format!("circuits/circuit-terminations/{}/paths/", id))
            .await
    }

    /// get paths for a virtual circuit termination.
    pub async fn virtual_circuit_termination_paths(
        &self,
        id: i64,
    ) -> Result<VirtualCircuitTermination> {
        self.client
            .get(&format!(
                "circuits/virtual-circuit-terminations/{}/paths/",
                id
            ))
            .await
    }
}
