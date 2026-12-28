//! users, groups, tokens, and permissions.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let users = client.users().users().list(None).await?;
//! println!("{}", users.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;
use serde_json::Value;
use std::collections::HashMap;

/// user config model.
pub type UserConfig = HashMap<String, Value>;
/// token provision model.
pub type TokenProvision = crate::models::TokenProvision;
/// token provision request model.
pub type TokenProvisionRequest = crate::models::TokenProvisionRequest;

resources! {
    UsersApi(models) {
        groups: GroupsApi = "users/groups/", "groups", Group "group";
        owner_groups: OwnerGroupsApi = "users/owner-groups/", "owner groups", OwnerGroup "owner group";
        owners: OwnersApi = "users/owners/", "owners", Owner "owner";
        permissions: PermissionsApi = "users/permissions/", "permissions", ObjectPermission "object permission";
        tokens: TokensApi = "users/tokens/", "tokens", Token "token";
        users: UsersResource = "users/users/", "users", User "user";
    }
}

/// api for user endpoints.
#[derive(Clone)]
pub struct UsersApi {
    client: Client,
}

impl UsersApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// fetch the current user's config.
    pub async fn get_config(&self) -> Result<UserConfig> {
        self.client.get("users/config/").await
    }

    /// provision a token using username/password credentials.
    pub async fn provision_token(&self, body: &TokenProvisionRequest) -> Result<TokenProvision> {
        self.client.post("users/tokens/provision/", body).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientConfig;
    use crate::test_support::{assert_path, test_client};
    use httpmock::{Method::POST, MockServer};
    use serde_json::json;

    #[test]
    fn users_accessors_return_expected_paths() {
        let api = UsersApi::new(test_client());

        assert_path(api.groups(), "users/groups/");
        assert_path(api.owner_groups(), "users/owner-groups/");
        assert_path(api.owners(), "users/owners/");
        assert_path(api.permissions(), "users/permissions/");
        assert_path(api.tokens(), "users/tokens/");
        assert_path(api.users(), "users/users/");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn provision_token_uses_expected_path() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = UsersApi::new(client);

        let response = json!({
            "id": 1,
            "url": "http://example.com/api/users/tokens/1/",
            "display_url": "http://example.com/users/tokens/1/",
            "display": "token",
            "user": {
                "id": 1,
                "url": "http://example.com/api/users/users/1/",
                "display": "admin",
                "username": "admin"
            },
            "created": "2024-01-01T00:00:00Z",
            "expires": null,
            "last_used": "2024-01-01T00:00:00Z",
            "key": "token",
            "write_enabled": true,
            "description": "provisioned"
        });

        server.mock(|when, then| {
            when.method(POST).path("/api/users/tokens/provision/");
            then.status(201).json_body(response);
        });

        let request = TokenProvisionRequest {
            write_enabled: Some(true),
            description: Some("provisioned".to_string()),
            username: "admin".to_string(),
            password: "secret".to_string(),
            ..Default::default()
        };

        let token = api.provision_token(&request).await.unwrap();
        assert_eq!(token.key.as_deref(), Some("token"));
    }
}
