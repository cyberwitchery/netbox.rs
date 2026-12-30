//! dcim endpoints for devices, racks, sites, interfaces, and inventory.
//!
//! includes cable path tracing for interfaces, console ports, and power connections.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let devices = client.dcim().devices().list(None).await?;
//! println!("{}", devices.count);
//! # Ok(())
//! # }
//! ```
//!
//! cable tracing:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // trace an interface's cable path
//! for segment in client.dcim().trace_interface(99).await? {
//!     println!("{} -> {}", segment.near_ends[0]["display"], segment.far_ends.len());
//! }
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};

/// device model with config context.
pub type Device = crate::models::Device;
/// connected device model.
pub type ConnectedDevice = crate::models::Device;

/// one segment of a cable trace, on the wire a list of its three parts.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TraceSegment {
    /// the objects the segment starts at, all of one kind.
    pub near_ends: Vec<Value>,
    /// the cable or wireless link, if there is one.
    #[serde(deserialize_with = "none_if_empty")]
    pub cable: Option<Value>,
    /// the objects the segment ends at, all of one kind; empty at an open end.
    pub far_ends: Vec<Value>,
}

fn none_if_empty<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Value>, D::Error> {
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.filter(|value| *value != json!([])))
}

impl Serialize for TraceSegment {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let none = json!([]);
        let cable = self.cable.as_ref().unwrap_or(&none);
        (&self.near_ends, cable, &self.far_ends).serialize(serializer)
    }
}

/// a cable path through a port or circuit termination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CablePath {
    /// id of the path.
    pub id: i64,
    /// the objects along the path, each step a list of objects of one kind.
    pub path: Vec<Vec<Value>>,
    /// whether every link on the path is connected.
    pub is_active: bool,
    /// whether the path reaches an endpoint.
    pub is_complete: bool,
    /// whether the path diverges across several links.
    pub is_split: bool,
}

resources! {
    DcimApi(models) {
        cable_bundles: CableBundlesApi = "dcim/cable-bundles/", "cable bundles", CableBundle;
        cable_terminations: CableTerminationsApi = "dcim/cable-terminations/", "cable terminations", CableTermination;
        cables: CablesApi = "dcim/cables/", "cables", Cable;
        console_port_templates: ConsolePortTemplatesApi = "dcim/console-port-templates/", "console port templates", ConsolePortTemplate;
        console_ports: ConsolePortsApi = "dcim/console-ports/", "console ports", ConsolePort "console port";
        console_server_port_templates: ConsoleServerPortTemplatesApi = "dcim/console-server-port-templates/", "console server port templates", ConsoleServerPortTemplate;
        console_server_ports: ConsoleServerPortsApi = "dcim/console-server-ports/", "console server ports", ConsoleServerPort "console server port";
        cooling_feeds: CoolingFeedsApi = "dcim/cooling-feeds/", "cooling feeds", CoolingFeed;
        cooling_intake_templates: CoolingIntakeTemplatesApi = "dcim/cooling-intake-templates/", "cooling intake templates", CoolingIntakeTemplate;
        cooling_intakes: CoolingIntakesApi = "dcim/cooling-intakes/", "cooling intakes", CoolingIntake;
        cooling_outflow_templates: CoolingOutflowTemplatesApi = "dcim/cooling-outflow-templates/", "cooling outflow templates", CoolingOutflowTemplate;
        cooling_outflows: CoolingOutflowsApi = "dcim/cooling-outflows/", "cooling outflows", CoolingOutflow;
        cooling_sources: CoolingSourcesApi = "dcim/cooling-sources/", "cooling sources", CoolingSource;
        device_bay_templates: DeviceBayTemplatesApi = "dcim/device-bay-templates/", "device bay templates", DeviceBayTemplate;
        device_bays: DeviceBaysApi = "dcim/device-bays/", "device bays", DeviceBay;
        device_roles: DeviceRolesApi = "dcim/device-roles/", "device roles", DeviceRole;
        device_types: DeviceTypesApi = "dcim/device-types/", "device types", DeviceType;
        devices: DevicesApi = "dcim/devices/", "devices", Device;
        front_port_templates: FrontPortTemplatesApi = "dcim/front-port-templates/", "front port templates", FrontPortTemplate;
        front_ports: FrontPortsApi = "dcim/front-ports/", "front ports", FrontPort;
        interface_templates: InterfaceTemplatesApi = "dcim/interface-templates/", "interface templates", InterfaceTemplate;
        interfaces: InterfacesApi = "dcim/interfaces/", "interfaces", Interface "interface";
        inventory_item_roles: InventoryItemRolesApi = "dcim/inventory-item-roles/", "inventory item roles", InventoryItemRole;
        inventory_item_templates: InventoryItemTemplatesApi = "dcim/inventory-item-templates/", "inventory item templates", InventoryItemTemplate;
        inventory_items: InventoryItemsApi = "dcim/inventory-items/", "inventory items", InventoryItem;
        locations: LocationsApi = "dcim/locations/", "locations", Location;
        mac_addresses: MacAddressesApi = "dcim/mac-addresses/", "MAC addresses", MacAddress;
        manufacturers: ManufacturersApi = "dcim/manufacturers/", "manufacturers", Manufacturer;
        module_bay_templates: ModuleBayTemplatesApi = "dcim/module-bay-templates/", "module bay templates", ModuleBayTemplate;
        module_bay_types: ModuleBayTypesApi = "dcim/module-bay-types/", "module bay types", ModuleBayType;
        module_bays: ModuleBaysApi = "dcim/module-bays/", "module bays", ModuleBay;
        module_type_profiles: ModuleTypeProfilesApi = "dcim/module-type-profiles/", "module type profiles", ModuleTypeProfile;
        module_types: ModuleTypesApi = "dcim/module-types/", "module types", ModuleType;
        modules: ModulesApi = "dcim/modules/", "modules", Module;
        platforms: PlatformsApi = "dcim/platforms/", "platforms", Platform;
        power_feeds: PowerFeedsApi = "dcim/power-feeds/", "power feeds", PowerFeed "power feed";
        power_outlet_templates: PowerOutletTemplatesApi = "dcim/power-outlet-templates/", "power outlet templates", PowerOutletTemplate;
        power_outlets: PowerOutletsApi = "dcim/power-outlets/", "power outlets", PowerOutlet "power outlet";
        power_panels: PowerPanelsApi = "dcim/power-panels/", "power panels", PowerPanel;
        power_port_templates: PowerPortTemplatesApi = "dcim/power-port-templates/", "power port templates", PowerPortTemplate;
        power_ports: PowerPortsApi = "dcim/power-ports/", "power ports", PowerPort "power port";
        rack_groups: RackGroupsApi = "dcim/rack-groups/", "rack groups", RackGroup;
        rack_reservations: RackReservationsApi = "dcim/rack-reservations/", "rack reservations", RackReservation;
        rack_roles: RackRolesApi = "dcim/rack-roles/", "rack roles", RackRole;
        rack_types: RackTypesApi = "dcim/rack-types/", "rack types", RackType;
        racks: RacksApi = "dcim/racks/", "racks", Rack;
        rear_port_templates: RearPortTemplatesApi = "dcim/rear-port-templates/", "rear port templates", RearPortTemplate;
        rear_ports: RearPortsApi = "dcim/rear-ports/", "rear ports", RearPort;
        regions: RegionsApi = "dcim/regions/", "regions", Region;
        site_groups: SiteGroupsApi = "dcim/site-groups/", "site groups", SiteGroup;
        sites: SitesApi = "dcim/sites/", "sites", Site;
        virtual_chassis: VirtualChassisApi = "dcim/virtual-chassis/", "virtual chassis", VirtualChassis;
        virtual_device_contexts: VirtualDeviceContextsApi = "dcim/virtual-device-contexts/", "virtual device contexts", VirtualDeviceContext;
    }
}

/// api for dcim endpoints
#[derive(Clone)]
pub struct DcimApi {
    client: Client,
}

impl DcimApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// fetch the device connected to a given peer device/interface.
    pub async fn get_connected_device(
        &self,
        peer_device: &str,
        peer_interface: &str,
    ) -> crate::error::Result<Vec<ConnectedDevice>> {
        #[derive(Serialize)]
        struct ConnectedDeviceQuery<'a> {
            peer_device: &'a str,
            peer_interface: &'a str,
        }

        let query = ConnectedDeviceQuery {
            peer_device,
            peer_interface,
        };

        self.client
            .get_with_params("dcim/connected-device/", &query)
            .await
    }

    /// trace an interface's cable path.
    pub async fn trace_interface(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/interfaces/{}/trace/", id))
            .await
    }

    /// trace a console port's cable path.
    pub async fn trace_console_port(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/console-ports/{}/trace/", id))
            .await
    }

    /// trace a console server port's cable path.
    pub async fn trace_console_server_port(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/console-server-ports/{}/trace/", id))
            .await
    }

    /// trace a power port's cable path.
    pub async fn trace_power_port(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/power-ports/{}/trace/", id))
            .await
    }

    /// trace a power outlet's cable path.
    pub async fn trace_power_outlet(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/power-outlets/{}/trace/", id))
            .await
    }

    /// trace a power feed's cable path.
    pub async fn trace_power_feed(&self, id: i64) -> Result<Vec<TraceSegment>> {
        self.client
            .get(&format!("dcim/power-feeds/{}/trace/", id))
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
    fn dcim_accessors_return_expected_paths() {
        let api = DcimApi::new(test_client());

        assert_path(api.cable_bundles(), "dcim/cable-bundles/");
        assert_path(api.cable_terminations(), "dcim/cable-terminations/");
        assert_path(api.cables(), "dcim/cables/");
        assert_path(api.console_port_templates(), "dcim/console-port-templates/");
        assert_path(api.console_ports(), "dcim/console-ports/");
        assert_path(
            api.console_server_port_templates(),
            "dcim/console-server-port-templates/",
        );
        assert_path(api.console_server_ports(), "dcim/console-server-ports/");
        assert_path(api.cooling_feeds(), "dcim/cooling-feeds/");
        assert_path(
            api.cooling_intake_templates(),
            "dcim/cooling-intake-templates/",
        );
        assert_path(api.cooling_intakes(), "dcim/cooling-intakes/");
        assert_path(
            api.cooling_outflow_templates(),
            "dcim/cooling-outflow-templates/",
        );
        assert_path(api.cooling_outflows(), "dcim/cooling-outflows/");
        assert_path(api.cooling_sources(), "dcim/cooling-sources/");
        assert_path(api.device_bay_templates(), "dcim/device-bay-templates/");
        assert_path(api.device_bays(), "dcim/device-bays/");
        assert_path(api.device_roles(), "dcim/device-roles/");
        assert_path(api.device_types(), "dcim/device-types/");
        assert_path(api.devices(), "dcim/devices/");
        assert_path(api.front_port_templates(), "dcim/front-port-templates/");
        assert_path(api.front_ports(), "dcim/front-ports/");
        assert_path(api.interface_templates(), "dcim/interface-templates/");
        assert_path(api.interfaces(), "dcim/interfaces/");
        assert_path(api.inventory_item_roles(), "dcim/inventory-item-roles/");
        assert_path(
            api.inventory_item_templates(),
            "dcim/inventory-item-templates/",
        );
        assert_path(api.inventory_items(), "dcim/inventory-items/");
        assert_path(api.locations(), "dcim/locations/");
        assert_path(api.mac_addresses(), "dcim/mac-addresses/");
        assert_path(api.manufacturers(), "dcim/manufacturers/");
        assert_path(api.module_bay_templates(), "dcim/module-bay-templates/");
        assert_path(api.module_bay_types(), "dcim/module-bay-types/");
        assert_path(api.module_bays(), "dcim/module-bays/");
        assert_path(api.module_type_profiles(), "dcim/module-type-profiles/");
        assert_path(api.module_types(), "dcim/module-types/");
        assert_path(api.modules(), "dcim/modules/");
        assert_path(api.platforms(), "dcim/platforms/");
        assert_path(api.power_feeds(), "dcim/power-feeds/");
        assert_path(api.power_outlet_templates(), "dcim/power-outlet-templates/");
        assert_path(api.power_outlets(), "dcim/power-outlets/");
        assert_path(api.power_panels(), "dcim/power-panels/");
        assert_path(api.power_port_templates(), "dcim/power-port-templates/");
        assert_path(api.power_ports(), "dcim/power-ports/");
        assert_path(api.rack_groups(), "dcim/rack-groups/");
        assert_path(api.rack_reservations(), "dcim/rack-reservations/");
        assert_path(api.rack_roles(), "dcim/rack-roles/");
        assert_path(api.rack_types(), "dcim/rack-types/");
        assert_path(api.racks(), "dcim/racks/");
        assert_path(api.rear_port_templates(), "dcim/rear-port-templates/");
        assert_path(api.rear_ports(), "dcim/rear-ports/");
        assert_path(api.regions(), "dcim/regions/");
        assert_path(api.site_groups(), "dcim/site-groups/");
        assert_path(api.sites(), "dcim/sites/");
        assert_path(api.virtual_chassis(), "dcim/virtual-chassis/");
        assert_path(
            api.virtual_device_contexts(),
            "dcim/virtual-device-contexts/",
        );
    }

    #[test]
    fn site_status_round_trips() {
        for status in [
            json!({"value": "active", "label": "Active"}),
            json!({"value": "maintenance", "label": "Maintenance"}),
            json!({"value": "active", "label": "Aktiv"}),
            json!({"value": "maintenance", "label": ""}),
        ] {
            let body = json!({"name": "site1", "slug": "site1", "status": status});
            let site: crate::models::Site = serde_json::from_value(body.clone())
                .unwrap_or_else(|err| panic!("status {status}: {err}"));
            assert_eq!(serde_json::to_value(&site).unwrap(), body);
        }
    }

    #[test]
    fn console_port_speed_round_trips() {
        let body = json!({"value": 9600, "label": "9600 bps"});
        let speed: crate::models::ConsolePortSpeed =
            serde_json::from_value(body.clone()).unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(serde_json::to_value(&speed).unwrap(), body);
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn module_bays_with_modules_round_trip() {
        let device = json!({
            "id": 1,
            "url": "http://localhost:8000/api/dcim/devices/1/",
            "display": "probe",
            "name": "probe",
            "description": "",
        });
        let bays = json!([
            {"id": 1, "device": device, "module": null, "name": "empty", "installed_module": null},
            {
                "id": 3,
                "device": device,
                "module": null,
                "name": "occupied",
                "installed_module": {
                    "id": 1,
                    "url": "http://localhost:8000/api/dcim/modules/1/",
                    "display": "occupied: probe (1)",
                    "serial": "",
                    "description": "",
                },
            },
            {
                "id": 4,
                "device": device,
                "module": {
                    "id": 1,
                    "url": "http://localhost:8000/api/dcim/modules/1/",
                    "display": "occupied: probe (1)",
                },
                "name": "inner",
                "installed_module": null,
            },
        ]);
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/module-bays/");
            then.status(200)
                .json_body(json!({"count": 3, "next": null, "previous": null, "results": bays}));
        });

        let page = mock_client(&server)
            .dcim()
            .module_bays()
            .list(None)
            .await
            .unwrap();
        let installed = page.results[1].installed_module.clone().flatten().unwrap();
        assert_eq!(installed.serial.as_deref(), Some(""));
        let module = page.results[2].module.clone().flatten().unwrap();
        assert_eq!(module.id, installed.id);
        assert_eq!(serde_json::to_value(&page.results).unwrap(), bays);
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn trace_endpoints_return_segments() {
        let body = json!([
            [
                [{"id": 1, "display": "GigabitEthernet0/0/0"}],
                {"id": 7, "url": "http://localhost:8000/api/dcim/cables/7/", "status": "connected"},
                [{"id": 1, "display": "KKDG4923: Termination Z"}],
            ],
            [
                [{"id": 48, "display": "KKDG4923: Termination A"}],
                [],
                [{"id": 1, "display": "Level3 MPLS"}],
            ],
        ]);
        let server = MockServer::start();
        for port in [
            "interfaces/1",
            "console-ports/2",
            "console-server-ports/3",
            "power-ports/4",
            "power-outlets/5",
            "power-feeds/6",
        ] {
            server.mock(|when, then| {
                when.method(GET).path(format!("/api/dcim/{port}/trace/"));
                then.status(200).json_body(body.clone());
            });
        }

        let dcim = mock_client(&server).dcim();
        for trace in [
            dcim.trace_interface(1).await.unwrap(),
            dcim.trace_console_port(2).await.unwrap(),
            dcim.trace_console_server_port(3).await.unwrap(),
            dcim.trace_power_port(4).await.unwrap(),
            dcim.trace_power_outlet(5).await.unwrap(),
            dcim.trace_power_feed(6).await.unwrap(),
        ] {
            assert_eq!(trace[0].near_ends[0]["display"], "GigabitEthernet0/0/0");
            assert_eq!(trace[0].cable.as_ref().unwrap()["id"], 7);
            assert_eq!(trace[1].cable, None);
            assert_eq!(trace[1].far_ends[0]["display"], "Level3 MPLS");
            assert_eq!(serde_json::to_value(&trace).unwrap(), body);
        }
    }

    #[test]
    fn trace_segment_without_a_cable() {
        for cable in [json!([]), Value::Null] {
            let segment: TraceSegment =
                serde_json::from_value(json!([[{"id": 1}], cable, []])).unwrap();
            assert_eq!(segment.cable, None);
            assert_eq!(
                serde_json::to_value(&segment).unwrap(),
                json!([[{"id": 1}], [], []])
            );
        }
    }
}
