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
use crate::resource::Resource;
use serde_json::Value;
use std::collections::HashMap;

/// user config model.
pub type UserConfig = HashMap<String, Value>;
/// group model.
pub type Group = crate::models::Group;
/// object permission model.
pub type ObjectPermission = crate::models::ObjectPermission;
/// token model.
pub type Token = crate::models::Token;
/// token provision model.
pub type TokenProvision = crate::models::TokenProvision;
/// token provision request model.
pub type TokenProvisionRequest = crate::models::TokenProvisionRequest;
/// user model.
pub type User = crate::models::User;

/// resource for groups.
pub type GroupsApi = Resource<crate::models::Group>;
/// resource for permissions.
pub type PermissionsApi = Resource<crate::models::ObjectPermission>;
/// resource for tokens.
pub type TokensApi = Resource<crate::models::Token>;
/// resource for users.
pub type UsersResource = Resource<crate::models::User>;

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
    pub async fn config(&self) -> Result<UserConfig> {
        self.client.get("users/config/").await
    }

    /// returns the groups resource.
    pub fn groups(&self) -> GroupsApi {
        Resource::new(self.client.clone(), "users/groups/")
    }

    /// returns the permissions resource.
    pub fn permissions(&self) -> PermissionsApi {
        Resource::new(self.client.clone(), "users/permissions/")
    }

    /// returns the tokens resource.
    pub fn tokens(&self) -> TokensApi {
        Resource::new(self.client.clone(), "users/tokens/")
    }

    /// provision a token using username/password credentials.
    pub async fn provision_token(&self, body: &TokenProvisionRequest) -> Result<TokenProvision> {
        self.client.post("users/tokens/provision/", body).await
    }

    /// returns the users resource.
    pub fn users(&self) -> UsersResource {
        Resource::new(self.client.clone(), "users/users/")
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
