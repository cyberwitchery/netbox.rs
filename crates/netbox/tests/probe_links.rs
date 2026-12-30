//! measurement only: traces over a wireless link and to an open end.
use netbox::{Client, ClientConfig};
use reqwest::Method;
use serde_json::{Value, json};

async fn create(client: &Client, path: &str, body: Value) -> i64 {
    match client.request_raw(Method::POST, path, Some(&body)).await {
        Ok(answer) => answer["id"].as_i64().unwrap(),
        Err(err) => panic!("LINK {path}: {err}"),
    }
}

async fn show(client: &Client, name: &str, id: i64) {
    let raw = client
        .request_raw(Method::GET, &format!("dcim/interfaces/{id}/trace/"), None)
        .await
        .unwrap();
    let trace = client.dcim().trace_interface(id).await.unwrap();
    println!(
        "LINK {name}: {} segments, same json {}",
        trace.len(),
        serde_json::to_value(&trace).unwrap() == raw
    );
    for segment in &trace {
        let names = |ends: &[Value]| {
            ends.iter()
                .map(|end| end["display"].clone())
                .collect::<Vec<_>>()
        };
        println!(
            "LINK {name}: {:?} | {} | {:?}",
            names(&segment.near_ends),
            json!(segment.cable),
            names(&segment.far_ends)
        );
    }
}

#[tokio::test]
#[ignore]
async fn links() {
    let config = ClientConfig::new(
        std::env::var("NETBOX_URL").unwrap(),
        std::env::var("NETBOX_TOKEN").unwrap(),
    )
    .with_max_retries(0);
    let c = &Client::new(config).unwrap();
    let devices = c
        .request_raw(Method::GET, "dcim/devices/?limit=1", None)
        .await
        .unwrap();
    let device = devices["results"][0]["id"].clone();
    let port = |name: &str, kind: &str| json!({"device": device, "name": name, "type": kind});

    let a = create(c, "dcim/interfaces/", port("wlan-a", "ieee802.11ac")).await;
    let b = create(c, "dcim/interfaces/", port("wlan-b", "ieee802.11ac")).await;
    create(
        c,
        "wireless/wireless-links/",
        json!({"interface_a": a, "interface_b": b, "ssid": "probe", "status": "connected"}),
    )
    .await;
    show(c, "wireless", a).await;

    let rear = create(
        c,
        "dcim/rear-ports/",
        json!({"device": device, "name": "probe-rear", "type": "8p8c", "positions": 1}),
    )
    .await;
    let front = create(
        c,
        "dcim/front-ports/",
        json!({"device": device, "name": "probe-front", "type": "8p8c", "positions": 1,
        "rear_ports": [{"position": 1, "rear_port": rear, "rear_port_position": 1}]}),
    )
    .await;
    let interface = create(c, "dcim/interfaces/", port("probe-open", "1000base-t")).await;
    create(
        c,
        "dcim/cables/",
        json!({
            "a_terminations": [{"object_type": "dcim.interface", "object_id": interface}],
            "b_terminations": [{"object_type": "dcim.frontport", "object_id": front}],
        }),
    )
    .await;
    show(c, "open end", interface).await;
}
