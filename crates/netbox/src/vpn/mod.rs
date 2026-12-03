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
use crate::resource::Resource;

/// IKE policy model.
pub type IkePolicy = crate::models::IkePolicy;
/// IKE proposal model.
pub type IkeProposal = crate::models::IkeProposal;
/// IPsec policy model.
pub type IpSecPolicy = crate::models::IpSecPolicy;
/// IPsec profile model.
pub type IpSecProfile = crate::models::IpSecProfile;
/// IPsec proposal model.
pub type IpSecProposal = crate::models::IpSecProposal;
/// l2vpn model.
pub type L2Vpn = crate::models::L2Vpn;
/// l2vpn termination model.
pub type L2VpnTermination = crate::models::L2VpnTermination;
/// tunnel group model.
pub type TunnelGroup = crate::models::TunnelGroup;
/// tunnel termination model.
pub type TunnelTermination = crate::models::TunnelTermination;
/// tunnel model.
pub type Tunnel = crate::models::Tunnel;

/// resource for IKE policies.
pub type IkePoliciesApi = Resource<crate::models::IkePolicy>;
/// resource for IKE proposals.
pub type IkeProposalsApi = Resource<crate::models::IkeProposal>;
/// resource for IPsec policies.
pub type IpSecPoliciesApi = Resource<crate::models::IpSecPolicy>;
/// resource for IPsec profiles.
pub type IpSecProfilesApi = Resource<crate::models::IpSecProfile>;
/// resource for IPsec proposals.
pub type IpSecProposalsApi = Resource<crate::models::IpSecProposal>;
/// resource for l2vpn terminations.
pub type L2VpnTerminationsApi = Resource<crate::models::L2VpnTermination>;
/// resource for l2vpns.
pub type L2VpnsApi = Resource<crate::models::L2Vpn>;
/// resource for tunnel groups.
pub type TunnelGroupsApi = Resource<crate::models::TunnelGroup>;
/// resource for tunnel terminations.
pub type TunnelTerminationsApi = Resource<crate::models::TunnelTermination>;
/// resource for tunnels.
pub type TunnelsApi = Resource<crate::models::Tunnel>;

/// api for vpn endpoints.
#[derive(Clone)]
pub struct VpnApi {
    client: Client,
}

impl VpnApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the IKE policies resource.
    pub fn ike_policies(&self) -> IkePoliciesApi {
        Resource::new(self.client.clone(), "vpn/ike-policies/")
    }

    /// returns the IKE proposals resource.
    pub fn ike_proposals(&self) -> IkeProposalsApi {
        Resource::new(self.client.clone(), "vpn/ike-proposals/")
    }

    /// returns the IPsec policies resource.
    pub fn ipsec_policies(&self) -> IpSecPoliciesApi {
        Resource::new(self.client.clone(), "vpn/ipsec-policies/")
    }

    /// returns the IPsec profiles resource.
    pub fn ipsec_profiles(&self) -> IpSecProfilesApi {
        Resource::new(self.client.clone(), "vpn/ipsec-profiles/")
    }

    /// returns the IPsec proposals resource.
    pub fn ipsec_proposals(&self) -> IpSecProposalsApi {
        Resource::new(self.client.clone(), "vpn/ipsec-proposals/")
    }

    /// returns the l2vpn terminations resource.
    pub fn l2vpn_terminations(&self) -> L2VpnTerminationsApi {
        Resource::new(self.client.clone(), "vpn/l2vpn-terminations/")
    }

    /// returns the l2vpns resource.
    pub fn l2vpns(&self) -> L2VpnsApi {
        Resource::new(self.client.clone(), "vpn/l2vpns/")
    }

    /// returns the tunnel groups resource.
    pub fn tunnel_groups(&self) -> TunnelGroupsApi {
        Resource::new(self.client.clone(), "vpn/tunnel-groups/")
    }

    /// returns the tunnel terminations resource.
    pub fn tunnel_terminations(&self) -> TunnelTerminationsApi {
        Resource::new(self.client.clone(), "vpn/tunnel-terminations/")
    }

    /// returns the tunnels resource.
    pub fn tunnels(&self) -> TunnelsApi {
        Resource::new(self.client.clone(), "vpn/tunnels/")
    }
}
