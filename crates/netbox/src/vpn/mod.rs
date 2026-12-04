//! vpn endpoints for tunnels, l2vpns, and ipsec resources.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let tunnels = client.vpn().tunnels().list(None).await?;
//! println!("{}", tunnels.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    VpnApi(models) {
        ike_policies: IkePoliciesApi = "vpn/ike-policies/", "IKE policies", IkePolicy "IKE policy";
        ike_proposals: IkeProposalsApi = "vpn/ike-proposals/", "IKE proposals", IkeProposal "IKE proposal";
        ipsec_policies: IpSecPoliciesApi = "vpn/ipsec-policies/", "IPsec policies", IpSecPolicy "IPsec policy";
        ipsec_profiles: IpSecProfilesApi = "vpn/ipsec-profiles/", "IPsec profiles", IpSecProfile "IPsec profile";
        ipsec_proposals: IpSecProposalsApi = "vpn/ipsec-proposals/", "IPsec proposals", IpSecProposal "IPsec proposal";
        l2vpn_terminations: L2VpnTerminationsApi = "vpn/l2vpn-terminations/", "l2vpn terminations", L2VpnTermination "l2vpn termination";
        l2vpns: L2VpnsApi = "vpn/l2vpns/", "l2vpns", L2Vpn "l2vpn";
        tunnel_groups: TunnelGroupsApi = "vpn/tunnel-groups/", "tunnel groups", TunnelGroup "tunnel group";
        tunnel_terminations: TunnelTerminationsApi = "vpn/tunnel-terminations/", "tunnel terminations", TunnelTermination "tunnel termination";
        tunnels: TunnelsApi = "vpn/tunnels/", "tunnels", Tunnel "tunnel";
    }
}

/// api for vpn endpoints.
#[derive(Clone)]
pub struct VpnApi {
    client: Client,
}

impl VpnApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}
