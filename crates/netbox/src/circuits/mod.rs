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
//! for path in client.circuits().list_circuit_termination_paths(10).await? {
//!     println!("{}: complete {}", path.id, path.is_complete);
//! }
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::dcim::CablePath;
use crate::error::Result;
use crate::resource::resources;

#[cfg(test)]
mod tests {
    use crate::test_support::mock_client;
    use httpmock::prelude::*;
    use serde_json::json;

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn path_endpoints_return_cable_paths() {
        let body = json!([{
            "id": 2,
            "path": [
                [{"id": 2, "display": "GigabitEthernet0/0/1"}],
                [{"id": 21, "display": "#21"}],
                [{"id": 23, "display": "1002840283: Termination Z"}],
            ],
            "is_active": true,
            "is_complete": false,
            "is_split": false,
        }]);
        let server = MockServer::start();
        for termination in ["circuit-terminations/42", "virtual-circuit-terminations/10"] {
            server.mock(|when, then| {
                when.method(GET)
                    .path(format!("/api/circuits/{termination}/paths/"));
                then.status(200).json_body(body.clone());
            });
        }

        let circuits = mock_client(&server).circuits();
        for paths in [
            circuits.list_circuit_termination_paths(42).await.unwrap(),
            circuits
                .list_virtual_circuit_termination_paths(10)
                .await
                .unwrap(),
        ] {
            assert_eq!(paths[0].path[1][0]["display"], "#21");
            assert!(paths[0].is_active);
            assert!(!paths[0].is_complete);
            assert_eq!(serde_json::to_value(&paths).unwrap(), body);
        }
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
    pub async fn list_circuit_termination_paths(&self, id: i64) -> Result<Vec<CablePath>> {
        self.client
            .get(&format!("circuits/circuit-terminations/{}/paths/", id))
            .await
    }

    /// get paths for a virtual circuit termination.
    pub async fn list_virtual_circuit_termination_paths(&self, id: i64) -> Result<Vec<CablePath>> {
        self.client
            .get(&format!(
                "circuits/virtual-circuit-terminations/{}/paths/",
                id
            ))
            .await
    }
}
