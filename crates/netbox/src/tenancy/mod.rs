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
use crate::resource::resources;

resources! {
    TenancyApi(models) {
        contact_assignments: ContactAssignmentsApi = "tenancy/contact-assignments/", "contact assignments", ContactAssignment "contact assignment";
        contact_groups: ContactGroupsApi = "tenancy/contact-groups/", "contact groups", ContactGroup "contact group";
        contact_roles: ContactRolesApi = "tenancy/contact-roles/", "contact roles", ContactRole "contact role";
        contacts: ContactsApi = "tenancy/contacts/", "contacts", Contact "contact";
        tenant_groups: TenantGroupsApi = "tenancy/tenant-groups/", "tenant groups", TenantGroup "tenant group";
        tenants: TenantsApi = "tenancy/tenants/", "tenants", Tenant "tenant";
    }
}

/// api for tenancy endpoints.
#[derive(Clone)]
pub struct TenancyApi {
    client: Client,
}

impl TenancyApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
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
