//! ipam endpoints for prefixes, addresses, vrfs, vlans, and asns.
//!
//! includes availability queries for allocating IPs, prefixes, VLANs, and ASNs
//! from their respective pools.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let prefixes = client.ipam().prefixes().list(None).await?;
//! println!("{}", prefixes.count);
//! # Ok(())
//! # }
//! ```
//!
//! availability queries:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // list available IPs in a prefix
//! let available = client.ipam().list_available_ips_in_prefix(42).await?;
//!
//! // allocate from available pool
//! let created = client.ipam().allocate_ips_in_prefix(42, &[
//!     serde_json::json!({"description": "allocated via api"})
//! ]).await?;
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;
use serde::Serialize;

/// available IP model.
pub type AvailableIp = crate::models::AvailableIp;
/// available prefix model.
pub type AvailablePrefix = crate::models::AvailablePrefix;
/// available ASN model.
pub type AvailableAsn = crate::models::AvailableAsn;
/// available VLAN model.
pub type AvailableVlan = crate::models::AvailableVlan;

resources! {
    IpamApi(models) {
        aggregates: AggregatesApi = "ipam/aggregates/", "aggregates", Aggregate;
        asn_ranges: AsnRangesApi = "ipam/asn-ranges/", "ASN ranges", AsnRange;
        asns: AsnsApi = "ipam/asns/", "ASNs", Asn "ASN";
        fhrp_group_assignments: FhrpGroupAssignmentsApi = "ipam/fhrp-group-assignments/", "FHRP group assignments", FhrpGroupAssignment;
        fhrp_groups: FhrpGroupsApi = "ipam/fhrp-groups/", "FHRP groups", FhrpGroup;
        ip_addresses: IpAddressesApi = "ipam/ip-addresses/", "IP addresses", IpAddress "IP address";
        ip_ranges: IpRangesApi = "ipam/ip-ranges/", "IP ranges", IpRange;
        prefixes: PrefixesApi = "ipam/prefixes/", "prefixes", Prefix "prefix";
        rirs: RirsApi = "ipam/rirs/", "RIRs", Rir;
        roles: RolesApi = "ipam/roles/", "roles", Role;
        route_targets: RouteTargetsApi = "ipam/route-targets/", "route targets", RouteTarget;
        service_templates: ServiceTemplatesApi = "ipam/service-templates/", "service templates", ServiceTemplate;
        services: ServicesApi = "ipam/services/", "services", Service;
        vlan_groups: VlanGroupsApi = "ipam/vlan-groups/", "VLAN groups", VlanGroup;
        vlan_translation_policies: VlanTranslationPoliciesApi = "ipam/vlan-translation-policies/", "VLAN translation policies", VlanTranslationPolicy;
        vlan_translation_rules: VlanTranslationRulesApi = "ipam/vlan-translation-rules/", "VLAN translation rules", VlanTranslationRule;
        vlans: VlansApi = "ipam/vlans/", "VLANs", Vlan "VLAN";
        vrfs: VrfsApi = "ipam/vrfs/", "VRFs", Vrf;
    }
}

/// api for ipam endpoints
#[derive(Clone)]
pub struct IpamApi {
    client: Client,
}

impl IpamApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// list available IPs within a prefix.
    pub async fn list_available_ips_in_prefix(&self, id: i64) -> Result<Vec<AvailableIp>> {
        self.client
            .get(&format!("ipam/prefixes/{}/available-ips/", id))
            .await
    }

    /// create IP addresses from the available IPs within a prefix.
    pub async fn allocate_ips_in_prefix<B: Serialize>(
        &self,
        id: i64,
        body: &[B],
    ) -> Result<Vec<IpAddress>> {
        self.client
            .post(&format!("ipam/prefixes/{}/available-ips/", id), body)
            .await
    }

    /// list available child prefixes within a prefix.
    pub async fn list_available_prefixes_in_prefix(&self, id: i64) -> Result<Vec<AvailablePrefix>> {
        self.client
            .get(&format!("ipam/prefixes/{}/available-prefixes/", id))
            .await
    }

    /// create prefixes from the available child prefixes within a prefix.
    pub async fn allocate_prefixes_in_prefix<B: Serialize>(
        &self,
        id: i64,
        body: &[B],
    ) -> Result<Vec<Prefix>> {
        self.client
            .post(&format!("ipam/prefixes/{}/available-prefixes/", id), body)
            .await
    }

    /// list available IPs within an IP range.
    pub async fn list_available_ips_in_range(&self, id: i64) -> Result<Vec<AvailableIp>> {
        self.client
            .get(&format!("ipam/ip-ranges/{}/available-ips/", id))
            .await
    }

    /// create IP addresses from the available IPs within an IP range.
    pub async fn allocate_ips_in_range<B: Serialize>(
        &self,
        id: i64,
        body: &[B],
    ) -> Result<Vec<IpAddress>> {
        self.client
            .post(&format!("ipam/ip-ranges/{}/available-ips/", id), body)
            .await
    }

    /// list available VLANs within a VLAN group.
    pub async fn list_available_vlans_in_group(&self, id: i64) -> Result<Vec<AvailableVlan>> {
        self.client
            .get(&format!("ipam/vlan-groups/{}/available-vlans/", id))
            .await
    }

    /// create VLANs from the available VLANs within a VLAN group.
    pub async fn allocate_vlans_in_group<B: Serialize>(
        &self,
        id: i64,
        body: &[B],
    ) -> Result<Vec<Vlan>> {
        self.client
            .post(&format!("ipam/vlan-groups/{}/available-vlans/", id), body)
            .await
    }

    /// list available ASNs within an ASN range.
    pub async fn list_available_asns_in_range(&self, id: i64) -> Result<Vec<AvailableAsn>> {
        self.client
            .get(&format!("ipam/asn-ranges/{}/available-asns/", id))
            .await
    }

    /// create ASNs from the available ASNs within an ASN range.
    pub async fn allocate_asns_in_range<B: Serialize>(
        &self,
        id: i64,
        body: &[B],
    ) -> Result<Vec<Asn>> {
        self.client
            .post(&format!("ipam/asn-ranges/{}/available-asns/", id), body)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_path, mock_client, test_client};
    use httpmock::prelude::*;
    use serde_json::json;

    #[test]
    fn ipam_accessors_return_expected_paths() {
        let api = IpamApi::new(test_client());

        assert_path(api.aggregates(), "ipam/aggregates/");
        assert_path(api.asn_ranges(), "ipam/asn-ranges/");
        assert_path(api.asns(), "ipam/asns/");
        assert_path(api.fhrp_group_assignments(), "ipam/fhrp-group-assignments/");
        assert_path(api.fhrp_groups(), "ipam/fhrp-groups/");
        assert_path(api.ip_addresses(), "ipam/ip-addresses/");
        assert_path(api.ip_ranges(), "ipam/ip-ranges/");
        assert_path(api.prefixes(), "ipam/prefixes/");
        assert_path(api.rirs(), "ipam/rirs/");
        assert_path(api.roles(), "ipam/roles/");
        assert_path(api.route_targets(), "ipam/route-targets/");
        assert_path(api.service_templates(), "ipam/service-templates/");
        assert_path(api.services(), "ipam/services/");
        assert_path(api.vlan_groups(), "ipam/vlan-groups/");
        assert_path(
            api.vlan_translation_policies(),
            "ipam/vlan-translation-policies/",
        );
        assert_path(api.vlan_translation_rules(), "ipam/vlan-translation-rules/");
        assert_path(api.vlans(), "ipam/vlans/");
        assert_path(api.vrfs(), "ipam/vrfs/");
    }

    #[test]
    fn ip_address_dns_name_round_trips() {
        for dns_name in ["", "host.example.com"] {
            let body = json!({"id": 1, "address": "10.0.0.1/24", "dns_name": dns_name});
            let ip: IpAddress = serde_json::from_value(body.clone())
                .unwrap_or_else(|err| panic!("dns_name {dns_name:?}: {err}"));
            assert_eq!(serde_json::to_value(&ip).unwrap()["dns_name"], dns_name);
        }
    }

    #[test]
    fn asn_request_foreign_keys_serialize() {
        let asn = crate::models::AsnRequest {
            rir: Some(Some(1)),
            tenant: Some(None),
            ..crate::models::AsnRequest::new(65000)
        };
        assert_eq!(
            serde_json::to_value(&asn).unwrap(),
            json!({"asn": 65000, "rir": 1, "tenant": null})
        );
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn availability_endpoints_use_expected_paths() {
        let server = MockServer::start();
        let client = mock_client(&server);

        let mock1 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/prefixes/42/available-ips/");
            then.status(200).json_body(json!([]));
        });
        client
            .ipam()
            .list_available_ips_in_prefix(42)
            .await
            .unwrap();
        mock1.assert();

        let mock2 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/prefixes/42/available-ips/");
            then.status(201).json_body(json!([]));
        });
        let body = vec![json!({"description": "test"})];
        client
            .ipam()
            .allocate_ips_in_prefix(42, &body)
            .await
            .unwrap();
        mock2.assert();

        let mock3 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/prefixes/42/available-prefixes/");
            then.status(200).json_body(json!([]));
        });
        client
            .ipam()
            .list_available_prefixes_in_prefix(42)
            .await
            .unwrap();
        mock3.assert();

        let mock4 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/prefixes/42/available-prefixes/");
            then.status(201).json_body(json!([]));
        });
        let body = vec![json!({"prefix_length": 26})];
        client
            .ipam()
            .allocate_prefixes_in_prefix(42, &body)
            .await
            .unwrap();
        mock4.assert();

        let mock5 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/ip-ranges/10/available-ips/");
            then.status(200).json_body(json!([]));
        });
        client.ipam().list_available_ips_in_range(10).await.unwrap();
        mock5.assert();

        let mock6 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/ip-ranges/10/available-ips/");
            then.status(201).json_body(json!([]));
        });
        let body = vec![json!({})];
        client
            .ipam()
            .allocate_ips_in_range(10, &body)
            .await
            .unwrap();
        mock6.assert();

        let mock7 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/vlan-groups/5/available-vlans/");
            then.status(200).json_body(json!([]));
        });
        client
            .ipam()
            .list_available_vlans_in_group(5)
            .await
            .unwrap();
        mock7.assert();

        let mock8 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/vlan-groups/5/available-vlans/");
            then.status(201).json_body(json!([]));
        });
        let body = vec![json!({"name": "test-vlan"})];
        client
            .ipam()
            .allocate_vlans_in_group(5, &body)
            .await
            .unwrap();
        mock8.assert();

        let mock9 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/asn-ranges/3/available-asns/");
            then.status(200).json_body(json!([]));
        });
        client.ipam().list_available_asns_in_range(3).await.unwrap();
        mock9.assert();

        let mock10 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/asn-ranges/3/available-asns/");
            then.status(201).json_body(json!([]));
        });
        let body = vec![json!({})];
        client
            .ipam()
            .allocate_asns_in_range(3, &body)
            .await
            .unwrap();
        mock10.assert();
    }
}
