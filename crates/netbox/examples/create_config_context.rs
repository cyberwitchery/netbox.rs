use netbox::models::ConfigContextRequest;
use netbox::{Client, ClientConfig, Result};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

fn client_from_env() -> Result<Client> {
    let token = std::env::var("NETBOX_TOKEN").map_err(|_| {
        netbox::Error::Config("NETBOX_TOKEN is required to run this example".to_string())
    })?;
    let url = std::env::var("NETBOX_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());
    let mut config = ClientConfig::new(url, token).with_max_retries(0);
    if std::env::var("NETBOX_INSECURE").as_deref() == Ok("1") {
        config = config.with_ssl_verification(false);
    }
    Client::new(config)
}

fn unique_suffix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[tokio::main]
async fn main() -> Result<()> {
    let client = client_from_env()?;
    let suffix = unique_suffix();
    let name = format!("codex-context-{}", suffix);

    let context = client
        .extras()
        .config_contexts()
        .create(&ConfigContextRequest {
            is_active: Some(true),
            ..ConfigContextRequest::new(name.clone(), Some(json!({"example": true})))
        })
        .await?;

    let context_id = context.id.expect("config context id missing from response");
    println!(
        "Created config context {} with id {}",
        context.name, context_id
    );

    client.extras().config_contexts().delete(context_id).await?;
    println!("Deleted config context {}", context.name);

    Ok(())
}
