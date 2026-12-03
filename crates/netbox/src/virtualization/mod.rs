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
    async fn render_vm_config_uses_expected_path() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/virtualization/virtual-machines/42/render-config/");
            then.status(200).json_body(json!("hostname vm-01"));
        });

        let client = mock_client(&server);
        let result = client.virtualization().render_vm_config(42).await;
        assert_eq!(result.unwrap(), "hostname vm-01");
        mock.assert();
    }
}

/// cluster group model.
pub type ClusterGroup = crate::models::ClusterGroup;
/// cluster type model.
pub type ClusterType = crate::models::ClusterType;
/// cluster model.
pub type Cluster = crate::models::Cluster;
/// VM interface model.
pub type VmInterface = crate::models::VmInterface;
/// virtual disk model.
pub type VirtualDisk = crate::models::VirtualDisk;
/// virtual machine model with config context.
pub type VirtualMachine = crate::models::VirtualMachine;
/// virtual machine type model.
pub type VirtualMachineType = crate::models::VirtualMachineType;

/// resource for cluster groups.
pub type ClusterGroupsApi = Resource<crate::models::ClusterGroup>;
/// resource for cluster types.
pub type ClusterTypesApi = Resource<crate::models::ClusterType>;
/// resource for clusters.
pub type ClustersApi = Resource<crate::models::Cluster>;
/// resource for VM interfaces.
pub type VmInterfacesApi = Resource<crate::models::VmInterface>;
/// resource for virtual disks.
pub type VirtualDisksApi = Resource<crate::models::VirtualDisk>;
/// resource for virtual machine types.
pub type VirtualMachineTypesApi = Resource<crate::models::VirtualMachineType>;
/// resource for virtual machines.
pub type VirtualMachinesApi = Resource<crate::models::VirtualMachine>;

/// api for virtualization endpoints.
#[derive(Clone)]
pub struct VirtualizationApi {
    client: Client,
}

impl VirtualizationApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the cluster groups resource.
    pub fn cluster_groups(&self) -> ClusterGroupsApi {
        Resource::new(self.client.clone(), "virtualization/cluster-groups/")
    }

    /// returns the cluster types resource.
    pub fn cluster_types(&self) -> ClusterTypesApi {
        Resource::new(self.client.clone(), "virtualization/cluster-types/")
    }

    /// returns the clusters resource.
    pub fn clusters(&self) -> ClustersApi {
        Resource::new(self.client.clone(), "virtualization/clusters/")
    }

    /// returns the VM interfaces resource.
    pub fn interfaces(&self) -> VmInterfacesApi {
        Resource::new(self.client.clone(), "virtualization/interfaces/")
    }

    /// returns the virtual disks resource.
    pub fn virtual_disks(&self) -> VirtualDisksApi {
        Resource::new(self.client.clone(), "virtualization/virtual-disks/")
    }

    /// returns the virtual machine types resource.
    pub fn virtual_machine_types(&self) -> VirtualMachineTypesApi {
        Resource::new(self.client.clone(), "virtualization/virtual-machine-types/")
    }

    /// returns the virtual machines resource.
    pub fn virtual_machines(&self) -> VirtualMachinesApi {
        Resource::new(self.client.clone(), "virtualization/virtual-machines/")
    }

    /// render a virtual machine's configuration.
    pub async fn render_vm_config(&self, id: i64) -> Result<String> {
        self.client
            .post(
                &format!("virtualization/virtual-machines/{}/render-config/", id),
                &(),
            )
            .await
    }
}
