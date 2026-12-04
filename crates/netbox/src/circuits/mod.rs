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
//! let paths = client.circuits().list_circuit_termination_paths(10).await?;
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;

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
        let _ = client.circuits().list_circuit_termination_paths(42).await;
        mock1.assert();

        let mock2 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/circuits/virtual-circuit-terminations/10/paths/");
            then.status(200).json_body(json!({}));
        });
        let _ = client
            .circuits()
            .list_virtual_circuit_termination_paths(10)
            .await;
        mock2.assert();
    }
}

resources! {
    CircuitsApi(models) {
        circuit_group_assignments: CircuitGroupAssignmentsApi = "circuits/circuit-group-assignments/", "circuit group assignments", CircuitGroupAssignment "circuit group assignment";
        circuit_groups: CircuitGroupsApi = "circuits/circuit-groups/", "circuit groups", CircuitGroup "circuit group";
        circuit_terminations: CircuitTerminationsApi = "circuits/circuit-terminations/", "circuit terminations", CircuitTermination "circuit termination";
        circuit_types: CircuitTypesApi = "circuits/circuit-types/", "circuit types", CircuitType "circuit type";
        circuits: CircuitsResource = "circuits/circuits/", "circuits", Circuit "circuit";
        provider_accounts: ProviderAccountsApi = "circuits/provider-accounts/", "provider accounts", ProviderAccount "provider account";
        provider_networks: ProviderNetworksApi = "circuits/provider-networks/", "provider networks", ProviderNetwork "provider network";
        providers: ProvidersApi = "circuits/providers/", "providers", Provider "provider";
        virtual_circuit_terminations: VirtualCircuitTerminationsApi = "circuits/virtual-circuit-terminations/", "virtual circuit terminations", VirtualCircuitTermination "virtual circuit termination";
        virtual_circuit_types: VirtualCircuitTypesApi = "circuits/virtual-circuit-types/", "virtual circuit types", VirtualCircuitType "virtual circuit type";
        virtual_circuits: VirtualCircuitsApi = "circuits/virtual-circuits/", "virtual circuits", VirtualCircuit "virtual circuit";
    }
}

/// api for circuits endpoints.
#[derive(Clone)]
pub struct CircuitsApi {
    client: Client,
}

impl CircuitsApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// get paths for a circuit termination.
    pub async fn list_circuit_termination_paths(&self, id: i64) -> Result<CircuitTermination> {
        self.client
            .get(&format!("circuits/circuit-terminations/{}/paths/", id))
            .await
    }

    /// get paths for a virtual circuit termination.
    pub async fn list_virtual_circuit_termination_paths(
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
