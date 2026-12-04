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
use crate::resource::resources;

resources! {
    WirelessApi(models) {
        wireless_lan_groups: WirelessLanGroupsApi = "wireless/wireless-lan-groups/", "wireless LAN groups", WirelessLanGroup "wireless LAN group";
        wireless_lans: WirelessLansApi = "wireless/wireless-lans/", "wireless LANs", WirelessLan "wireless LAN";
        wireless_links: WirelessLinksApi = "wireless/wireless-links/", "wireless links", WirelessLink "wireless link";
    }
}

/// api for wireless endpoints.
#[derive(Clone)]
pub struct WirelessApi {
    client: Client,
}

impl WirelessApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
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
