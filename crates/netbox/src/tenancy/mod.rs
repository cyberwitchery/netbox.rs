//! tenancy endpoints for tenants, groups, and contacts.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let tenants = client.tenancy().tenants().list(None).await?;
//! println!("{}", tenants.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::Resource;

/// tenant model.
pub type Tenant = crate::models::Tenant;
/// tenant group model.
pub type TenantGroup = crate::models::TenantGroup;
/// contact model.
pub type Contact = crate::models::Contact;
/// contact group model.
pub type ContactGroup = crate::models::ContactGroup;
/// contact role model.
pub type ContactRole = crate::models::ContactRole;
/// contact assignment model.
pub type ContactAssignment = crate::models::ContactAssignment;

/// resource for contact assignments.
pub type ContactAssignmentsApi = Resource<crate::models::ContactAssignment>;
/// resource for contact groups.
pub type ContactGroupsApi = Resource<crate::models::ContactGroup>;
/// resource for contact roles.
pub type ContactRolesApi = Resource<crate::models::ContactRole>;
/// resource for contacts.
pub type ContactsApi = Resource<crate::models::Contact>;
/// resource for tenant groups.
pub type TenantGroupsApi = Resource<crate::models::TenantGroup>;
/// resource for tenants.
pub type TenantsApi = Resource<crate::models::Tenant>;

/// api for tenancy endpoints.
#[derive(Clone)]
pub struct TenancyApi {
    client: Client,
}

impl TenancyApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the contact assignments resource.
    pub fn contact_assignments(&self) -> ContactAssignmentsApi {
        Resource::new(self.client.clone(), "tenancy/contact-assignments/")
    }

    /// returns the contact groups resource.
    pub fn contact_groups(&self) -> ContactGroupsApi {
        Resource::new(self.client.clone(), "tenancy/contact-groups/")
    }

    /// returns the contact roles resource.
    pub fn contact_roles(&self) -> ContactRolesApi {
        Resource::new(self.client.clone(), "tenancy/contact-roles/")
    }

    /// returns the contacts resource.
    pub fn contacts(&self) -> ContactsApi {
        Resource::new(self.client.clone(), "tenancy/contacts/")
    }

    /// returns the tenant groups resource.
    pub fn tenant_groups(&self) -> TenantGroupsApi {
        Resource::new(self.client.clone(), "tenancy/tenant-groups/")
    }

    /// returns the tenants resource.
    pub fn tenants(&self) -> TenantsApi {
        Resource::new(self.client.clone(), "tenancy/tenants/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_path, test_client};

    #[test]
    fn tenancy_accessors_return_expected_paths() {
        let api = TenancyApi::new(test_client());

        assert_path(api.contact_assignments(), "tenancy/contact-assignments/");
        assert_path(api.contact_groups(), "tenancy/contact-groups/");
        assert_path(api.contact_roles(), "tenancy/contact-roles/");
        assert_path(api.contacts(), "tenancy/contacts/");
        assert_path(api.tenant_groups(), "tenancy/tenant-groups/");
        assert_path(api.tenants(), "tenancy/tenants/");
    }
}
