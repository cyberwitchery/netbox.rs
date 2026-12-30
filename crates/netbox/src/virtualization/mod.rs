//! virtualization endpoints for clusters, vms, and interfaces.
//!
//! includes configuration rendering for virtual machines.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let vms = client.virtualization().virtual_machines().list(None).await?;
//! println!("{}", vms.count);
//! # Ok(())
//! # }
//! ```
//!
//! config rendering:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // render a VM's configuration
//! let config = client.virtualization().render_vm_config(42).await?;
//! println!("{config}");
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
    async fn render_vm_config_uses_expected_path() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/virtualization/virtual-machines/42/render-config/")
                .json_body(json!({}));
            then.status(200).json_body(json!({
                "configtemplate": {"id": 1, "name": "linux"},
                "content": "hostname vm-01",
            }));
        });

        let client = mock_client(&server);
        let result = client.virtualization().render_vm_config(42).await;
        assert_eq!(result.unwrap(), "hostname vm-01");
        mock.assert();
    }
}

/// virtual machine model with config context.
pub type VirtualMachine = crate::models::VirtualMachine;

resources! {
    VirtualizationApi(models) {
        cluster_groups: ClusterGroupsApi = "virtualization/cluster-groups/", "cluster groups", ClusterGroup "cluster group";
        cluster_types: ClusterTypesApi = "virtualization/cluster-types/", "cluster types", ClusterType "cluster type";
        clusters: ClustersApi = "virtualization/clusters/", "clusters", Cluster "cluster";
        interfaces: VmInterfacesApi = "virtualization/interfaces/", "VM interfaces", VmInterface "VM interface";
        virtual_disks: VirtualDisksApi = "virtualization/virtual-disks/", "virtual disks", VirtualDisk "virtual disk";
        virtual_machine_types: VirtualMachineTypesApi = "virtualization/virtual-machine-types/", "virtual machine types", VirtualMachineType "virtual machine type";
        virtual_machines: VirtualMachinesApi = "virtualization/virtual-machines/", "virtual machines", VirtualMachine;
    }
}

/// api for virtualization endpoints.
#[derive(Clone)]
pub struct VirtualizationApi {
    client: Client,
}

impl VirtualizationApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// render a virtual machine's configuration.
    pub async fn render_vm_config(&self, id: i64) -> Result<String> {
        crate::extras::render(
            &self.client,
            &format!("virtualization/virtual-machines/{}/render-config/", id),
        )
        .await
    }
}
