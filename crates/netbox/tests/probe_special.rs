//! measurement only: calls every hand-written method against a live NetBox and keeps the raw answers.
use netbox::{Client, ClientConfig};
use reqwest::Method;
use serde_json::{Value, json};

fn short(text: String) -> String {
    text.replace('\n', " ").chars().take(260).collect()
}

macro_rules! call {
    ($name:expr, $call:expr) => {
        match $call.await {
            Ok(value) => println!("CALL {} ok {}", $name, short(format!("{value:?}"))),
            Err(err) => println!("CALL {} ERR {}", $name, short(err.to_string())),
        }
    };
}

async fn raw(client: &Client, name: &str, method: Method, path: &str, body: Value) -> Value {
    let body = (method != Method::GET).then_some(&body);
    match client.request_raw(method, path, body).await {
        Ok(answer) => {
            println!("RAW {name} {path} {}", short(answer.to_string()));
            let dir = std::env::var("DEMO_OUT").unwrap_or("/tmp/demo-read".into());
            std::fs::create_dir_all(&dir).unwrap();
            let text = serde_json::to_string_pretty(&answer).unwrap();
            std::fs::write(format!("{dir}/special_{name}.json"), text).unwrap();
            answer
        }
        Err(err) => {
            println!("RAW {name} {path} ERR {}", short(err.to_string()));
            Value::Null
        }
    }
}

/// the state of a background task.
async fn state(client: &Client, id: &str) -> String {
    match client
        .request_raw(Method::GET, &format!("core/background-tasks/{id}/"), None)
        .await
    {
        Ok(task) => format!("{} worker {}", task["status"], task["worker_name"]),
        Err(err) => short(err.to_string()),
    }
}

/// the id of the first record of a list.
async fn first(client: &Client, path: &str) -> i64 {
    let page = client.request_raw(Method::GET, path, None).await;
    let id = page
        .as_ref()
        .ok()
        .and_then(|page| page["results"][0]["id"].as_i64());
    println!("FIRST {path} {id:?}");
    id.unwrap_or(1)
}

async fn create(client: &Client, name: &str, path: &str, body: Value) -> i64 {
    raw(client, name, Method::POST, path, body).await["id"]
        .as_i64()
        .unwrap_or(1)
}

#[tokio::test]
#[ignore]
async fn tasks_call_every_special_method() {
    let config = ClientConfig::new(
        std::env::var("NETBOX_URL").unwrap(),
        std::env::var("NETBOX_TOKEN").unwrap(),
    )
    .with_max_retries(0)
    .with_timeout(std::time::Duration::from_secs(60));
    let client = Client::new(config).unwrap();
    let c = &client;
    let get = || Method::GET;
    let (dcim, ipam, extras) = (c.dcim(), c.ipam(), c.extras());

    let device = first(c, "dcim/devices/?limit=1").await;
    let id = first(c, "dcim/interfaces/?limit=1&cabled=true").await;
    raw(
        c,
        "trace_interface",
        get(),
        &format!("dcim/interfaces/{id}/trace/"),
        json!(null),
    )
    .await;
    call!("trace_interface", dcim.trace_interface(id));
    let id = create(
        c,
        "new_console_port",
        "dcim/console-ports/",
        json!({"device": device, "name": "probe"}),
    )
    .await;
    let server_port = create(
        c,
        "new_console_server_port",
        "dcim/console-server-ports/",
        json!({"device": device, "name": "probe"}),
    )
    .await;
    create(
        c,
        "new_console_cable",
        "dcim/cables/",
        json!({
            "a_terminations": [{"object_type": "dcim.consoleport", "object_id": id}],
            "b_terminations": [{"object_type": "dcim.consoleserverport", "object_id": server_port}],
        }),
    )
    .await;
    raw(
        c,
        "trace_console_port",
        get(),
        &format!("dcim/console-ports/{id}/trace/"),
        json!(null),
    )
    .await;
    call!("trace_console_port", dcim.trace_console_port(id));
    let id = server_port;
    raw(
        c,
        "trace_console_server_port",
        get(),
        &format!("dcim/console-server-ports/{id}/trace/"),
        json!(null),
    )
    .await;
    call!(
        "trace_console_server_port",
        dcim.trace_console_server_port(id)
    );
    let id = first(c, "dcim/power-ports/?limit=1&cabled=true").await;
    raw(
        c,
        "trace_power_port",
        get(),
        &format!("dcim/power-ports/{id}/trace/"),
        json!(null),
    )
    .await;
    call!("trace_power_port", dcim.trace_power_port(id));
    let id = first(c, "dcim/power-outlets/?limit=1&cabled=true").await;
    raw(
        c,
        "trace_power_outlet",
        get(),
        &format!("dcim/power-outlets/{id}/trace/"),
        json!(null),
    )
    .await;
    call!("trace_power_outlet", dcim.trace_power_outlet(id));
    let site = first(c, "dcim/sites/?limit=1").await;
    let panel = create(
        c,
        "new_power_panel",
        "dcim/power-panels/",
        json!({"site": site, "name": "probe"}),
    )
    .await;
    let id = create(
        c,
        "new_power_feed",
        "dcim/power-feeds/",
        json!({"power_panel": panel, "name": "probe"}),
    )
    .await;
    let port = create(
        c,
        "new_power_port",
        "dcim/power-ports/",
        json!({"device": device, "name": "probe-feed"}),
    )
    .await;
    create(
        c,
        "new_power_cable",
        "dcim/cables/",
        json!({
            "a_terminations": [{"object_type": "dcim.powerport", "object_id": port}],
            "b_terminations": [{"object_type": "dcim.powerfeed", "object_id": id}],
        }),
    )
    .await;
    raw(
        c,
        "trace_power_feed",
        get(),
        &format!("dcim/power-feeds/{id}/trace/"),
        json!(null),
    )
    .await;
    call!("trace_power_feed", dcim.trace_power_feed(id));

    let id = first(c, "circuits/circuit-terminations/?limit=1&cabled=true").await;
    raw(
        c,
        "circuit_termination_paths",
        get(),
        &format!("circuits/circuit-terminations/{id}/paths/"),
        json!(null),
    )
    .await;
    call!(
        "list_circuit_termination_paths",
        c.circuits().list_circuit_termination_paths(id)
    );
    let kind = create(
        c,
        "new_virtual_circuit_type",
        "circuits/virtual-circuit-types/",
        json!({"name": "probe", "slug": "probe"}),
    )
    .await;
    let provider = first(c, "circuits/providers/?limit=1").await;
    let network = create(
        c,
        "new_provider_network",
        "circuits/provider-networks/",
        json!({"name": "probe", "provider": provider}),
    )
    .await;
    let circuit = create(
        c,
        "new_virtual_circuit",
        "circuits/virtual-circuits/",
        json!({"cid": "probe", "provider_network": network, "type": kind}),
    )
    .await;
    let interface = create(
        c,
        "new_virtual_interface",
        "dcim/interfaces/",
        json!({"device": device, "name": "probe", "type": "virtual"}),
    )
    .await;
    let id = create(
        c,
        "new_virtual_circuit_termination",
        "circuits/virtual-circuit-terminations/",
        json!({"virtual_circuit": circuit, "role": "peer", "interface": interface}),
    )
    .await;
    raw(
        c,
        "virtual_circuit_termination_paths",
        get(),
        &format!("circuits/virtual-circuit-terminations/{id}/paths/"),
        json!(null),
    )
    .await;
    call!(
        "list_virtual_circuit_termination_paths",
        c.circuits().list_virtual_circuit_termination_paths(id)
    );

    let template = create(
        c,
        "new_config_template",
        "extras/config-templates/",
        json!({"name": "probe", "template_code": "hostname probe"}),
    )
    .await;
    raw(
        c,
        "render_config_template",
        Method::POST,
        &format!("extras/config-templates/{template}/render/"),
        json!({}),
    )
    .await;
    call!(
        "render_config_template",
        extras.render_config_template(template)
    );
    let vm = first(c, "virtualization/virtual-machines/?limit=1").await;
    raw(
        c,
        "set_vm_template",
        Method::PATCH,
        &format!("virtualization/virtual-machines/{vm}/"),
        json!({"config_template": template}),
    )
    .await;
    raw(
        c,
        "render_vm_config",
        Method::POST,
        &format!("virtualization/virtual-machines/{vm}/render-config/"),
        json!({}),
    )
    .await;
    call!("render_vm_config", c.virtualization().render_vm_config(vm));
    raw(
        c,
        "set_device_template",
        Method::PATCH,
        &format!("dcim/devices/{device}/"),
        json!({"config_template": template}),
    )
    .await;
    raw(
        c,
        "missing_render_device_config",
        Method::POST,
        &format!("dcim/devices/{device}/render-config/"),
        json!({}),
    )
    .await;

    let set = create(
        c,
        "new_choice_set",
        "extras/custom-field-choice-sets/",
        json!({"name": "probe", "extra_choices": [["a", "A"], ["b", "B"]]}),
    )
    .await;
    raw(
        c,
        "custom_field_choices",
        get(),
        &format!("extras/custom-field-choice-sets/{set}/choices/"),
        json!(null),
    )
    .await;
    call!(
        "list_custom_field_choices",
        extras.list_custom_field_choices(set, None)
    );
    call!(
        "list_custom_field_choices q=b",
        extras.list_custom_field_choices(set, Some(netbox::QueryBuilder::new().search("b")))
    );
    let locodes = create(
        c,
        "new_locode_set",
        "extras/custom-field-choice-sets/",
        json!({"name": "locode", "base_choices": "UN_LOCODE", "extra_choices": [["x", "X"]]}),
    )
    .await;
    let page = extras
        .list_custom_field_choices(
            locodes,
            Some(netbox::QueryBuilder::new().limit(2).offset(50)),
        )
        .await;
    println!(
        "CALL list_custom_field_choices un/locode limit=2 offset=50 {}",
        short(format!("{page:?}"))
    );
    call!(
        "sync_config_template",
        extras.sync_config_template(template)
    );
    let id = create(
        c,
        "new_context",
        "extras/config-contexts/",
        json!({"name": "probe", "data": {"a": 1}}),
    )
    .await;
    call!("sync_config_context", extras.sync_config_context(id));
    let id = create(
        c,
        "new_profile",
        "extras/config-context-profiles/",
        json!({"name": "probe"}),
    )
    .await;
    call!(
        "sync_config_context_profile",
        extras.sync_config_context_profile(id)
    );
    let id = create(
        c,
        "new_export",
        "extras/export-templates/",
        json!({"name": "probe", "object_types": ["dcim.site"], "template_code": "x"}),
    )
    .await;
    call!("sync_export_template", extras.sync_export_template(id));
    let id = create(
        c,
        "new_source",
        "core/data-sources/",
        json!({"name": "probe", "type": "local", "source_url": "file:///tmp"}),
    )
    .await;
    call!("sync_data_source", c.core().sync_data_source(id));
    raw(c, "dashboard", get(), "extras/dashboard/", json!(null)).await;
    call!("get_dashboard", extras.get_dashboard());

    let rack = first(c, "dcim/racks/?limit=1").await;
    raw(
        c,
        "missing_rack_elevation",
        get(),
        &format!("dcim/racks/{rack}/elevation/?limit=3"),
        json!(null),
    )
    .await;
    let id = first(c, "dcim/front-ports/?limit=1&cabled=true").await;
    raw(
        c,
        "missing_front_port_paths",
        get(),
        &format!("dcim/front-ports/{id}/paths/"),
        json!(null),
    )
    .await;
    let id = first(c, "dcim/rear-ports/?limit=1&cabled=true").await;
    raw(
        c,
        "missing_rear_port_paths",
        get(),
        &format!("dcim/rear-ports/{id}/paths/"),
        json!(null),
    )
    .await;

    let prefix = first(c, "ipam/prefixes/?limit=1&mask_length=24").await;
    call!(
        "list_available_ips_in_prefix",
        ipam.list_available_ips_in_prefix(prefix)
    );
    call!(
        "allocate_ips_in_prefix",
        ipam.allocate_ips_in_prefix(prefix, &[json!({})])
    );
    call!(
        "list_available_prefixes_in_prefix",
        ipam.list_available_prefixes_in_prefix(prefix)
    );
    call!(
        "allocate_prefixes_in_prefix",
        ipam.allocate_prefixes_in_prefix(prefix, &[json!({"prefix_length": 30})])
    );
    let range = create(
        c,
        "new_ip_range",
        "ipam/ip-ranges/",
        json!({"start_address": "198.51.100.1/24", "end_address": "198.51.100.20/24"}),
    )
    .await;
    call!(
        "list_available_ips_in_range",
        ipam.list_available_ips_in_range(range)
    );
    call!(
        "allocate_ips_in_range",
        ipam.allocate_ips_in_range(range, &[json!({})])
    );
    let group = first(c, "ipam/vlan-groups/?limit=1").await;
    call!(
        "list_available_vlans_in_group",
        ipam.list_available_vlans_in_group(group)
    );
    call!(
        "allocate_vlans_in_group",
        ipam.allocate_vlans_in_group(group, &[json!({"name": "probe"})])
    );
    let rir = first(c, "ipam/rirs/?limit=1").await;
    let asns = create(
        c,
        "new_asn_range",
        "ipam/asn-ranges/",
        json!({"name": "probe", "slug": "probe", "rir": rir, "start": 65100, "end": 65110}),
    )
    .await;
    call!(
        "list_available_asns_in_range",
        ipam.list_available_asns_in_range(asns)
    );
    call!(
        "allocate_asns_in_range",
        ipam.allocate_asns_in_range(asns, &[json!({})])
    );

    raw(c, "users_config", get(), "users/config/", json!(null)).await;
    call!("users.get_config", c.users().get_config());
    let request = netbox::models::TokenProvisionRequest {
        username: "admin".into(),
        password: "admin".into(),
        ..Default::default()
    };
    call!("provision_token", c.users().provision_token(&request));
    call!("status", c.status().status());
    let schema = c.schema().schema(None, None).await;
    println!(
        "CALL schema(None, None) {:?}",
        schema
            .map(|s| (s["openapi"].clone(), s.len()))
            .map_err(|e| e.to_string())
    );
    let schema = c.schema().schema(Some("yaml"), None).await;
    println!(
        "CALL schema(yaml) {:?}",
        schema.map(|s| s.len()).map_err(|e| e.to_string())
    );
    call!(
        "graphql.query",
        c.graphql().query("{ site_list { id } }", None)
    );

    let core = c.core();
    raw(
        c,
        "background_queues",
        get(),
        "core/background-queues/",
        json!(null),
    )
    .await;
    call!("list_background_queues", core.list_background_queues());
    raw(
        c,
        "background_queue",
        get(),
        "core/background-queues/default/",
        json!(null),
    )
    .await;
    call!("get_background_queue", core.get_background_queue("default"));
    raw(
        c,
        "background_workers",
        get(),
        "core/background-workers/",
        json!(null),
    )
    .await;
    call!("list_background_workers", core.list_background_workers());
    let tasks = raw(
        c,
        "background_tasks",
        get(),
        "core/background-tasks/?limit=100",
        json!(null),
    )
    .await;
    println!("TASKS {}", tasks["results"].as_array().map_or(0, Vec::len));
    let task = |kind: &str| std::env::var(format!("TASK_{kind}")).unwrap_or("none".into());
    macro_rules! act {
        ($name:expr, $id:expr, $call:expr) => {
            println!("STATE {} before: {}", $name, state(c, &$id).await);
            call!($name, $call);
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            println!("STATE {} after: {}", $name, state(c, &$id).await);
        };
    }
    let (queued, scheduled) = (task("queued"), task("scheduled"));
    let (failed, running) = (task("failed"), task("running"));
    act!("stop_task (queued)", queued, core.stop_task(&queued));
    act!("delete_task (queued)", queued, core.delete_task(&queued));
    act!("delete_task (deleted)", queued, core.delete_task(&queued));
    act!(
        "enqueue_task (scheduled)",
        scheduled,
        core.enqueue_task(&scheduled)
    );
    act!(
        "requeue_task (scheduled, now queued)",
        scheduled,
        core.requeue_task(&scheduled)
    );
    act!("requeue_task (failed)", failed, core.requeue_task(&failed));
    act!("stop_task (running)", running, core.stop_task(&running));
    let finished = task("finished");
    act!("stop_task (finished)", finished, core.stop_task(&finished));
    raw(
        c,
        "background_tasks_after",
        get(),
        "core/background-tasks/?limit=100",
        json!(null),
    )
    .await;
    call!("delete_dashboard", extras.delete_dashboard());
}
