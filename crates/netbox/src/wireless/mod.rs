//! wireless endpoints for lans, groups, and links.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let lans = client.wireless().wireless_lans().list(None).await?;
//! println!("{}", lans.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::Resource;

/// wireless LAN group model.
pub type WirelessLanGroup = crate::models::WirelessLanGroup;
/// wireless LAN model.
pub type WirelessLan = crate::models::WirelessLan;
/// wireless link model.
pub type WirelessLink = crate::models::WirelessLink;

/// resource for wireless LAN groups.
pub type WirelessLanGroupsApi = Resource<crate::models::WirelessLanGroup>;
/// resource for wireless LANs.
pub type WirelessLansApi = Resource<crate::models::WirelessLan>;
/// resource for wireless links.
pub type WirelessLinksApi = Resource<crate::models::WirelessLink>;

/// api for wireless endpoints.
#[derive(Clone)]
pub struct WirelessApi {
    client: Client,
}

impl WirelessApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the wireless LAN groups resource.
    pub fn wireless_lan_groups(&self) -> WirelessLanGroupsApi {
        Resource::new(self.client.clone(), "wireless/wireless-lan-groups/")
    }

    /// returns the wireless LANs resource.
    pub fn wireless_lans(&self) -> WirelessLansApi {
        Resource::new(self.client.clone(), "wireless/wireless-lans/")
    }

    /// returns the wireless links resource.
    pub fn wireless_links(&self) -> WirelessLinksApi {
        Resource::new(self.client.clone(), "wireless/wireless-links/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_path, test_client};

    #[test]
    fn wireless_accessors_return_expected_paths() {
        let api = WirelessApi::new(test_client());

        assert_path(api.wireless_lan_groups(), "wireless/wireless-lan-groups/");
        assert_path(api.wireless_lans(), "wireless/wireless-lans/");
        assert_path(api.wireless_links(), "wireless/wireless-links/");
    }
}
