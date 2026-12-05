use reqwest::Method;
use serde_json::Value;

use super::commands::ResourceAction;
use super::output::{print_dry_run, print_output};
use super::util::{append_query, load_json, normalize_api_path, request_raw_with_context};
use crate::{ApiClient, OutputConfig};

pub(crate) const DCIM_RESOURCES: &[&str] = netbox::dcim::DcimApi::RESOURCE_PATHS;
pub(crate) const IPAM_RESOURCES: &[&str] = netbox::ipam::IpamApi::RESOURCE_PATHS;
pub(crate) const CIRCUITS_RESOURCES: &[&str] = netbox::circuits::CircuitsApi::RESOURCE_PATHS;
pub(crate) const TENANCY_RESOURCES: &[&str] = netbox::tenancy::TenancyApi::RESOURCE_PATHS;
pub(crate) const EXTRAS_RESOURCES: &[&str] = netbox::extras::ExtrasApi::RESOURCE_PATHS;
pub(crate) const CORE_RESOURCES: &[&str] = netbox::core::CoreApi::RESOURCE_PATHS;
pub(crate) const USERS_RESOURCES: &[&str] = netbox::users::UsersApi::RESOURCE_PATHS;
pub(crate) const VIRTUALIZATION_RESOURCES: &[&str] =
    netbox::virtualization::VirtualizationApi::RESOURCE_PATHS;
pub(crate) const VPN_RESOURCES: &[&str] = netbox::vpn::VpnApi::RESOURCE_PATHS;
pub(crate) const WIRELESS_RESOURCES: &[&str] = netbox::wireless::WirelessApi::RESOURCE_PATHS;
pub(crate) const PLUGINS_RESOURCES: &[&str] = netbox::plugins::PluginsApi::RESOURCE_PATHS;

pub(crate) async fn handle_resource_group(
    client: &impl ApiClient,
    output: &OutputConfig,
    group: &str,
    resources: &[&'static str],
    resource: &str,
    action: ResourceAction,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = find_resource_path(resources, resource).ok_or_else(|| {
        format!(
            "unknown {} resource '{}'. use `netbox-cli resources {}` to list options.",
            group, resource, group
        )
    })?;
    handle_resource_action(client, output, path, action).await
}

pub(crate) async fn handle_resource_action(
    client: &impl ApiClient,
    output: &OutputConfig,
    path: &str,
    action: ResourceAction,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = normalize_api_path(path);
    match action {
        ResourceAction::List { query } => {
            let full_path = append_query(&path, &query)?;
            let response = request_raw_with_context(client, Method::GET, &full_path, None).await?;
            print_output(&response, output)?;
        }
        ResourceAction::Get { id } => {
            let full_path = resource_path_with_id(&path, id);
            let response = request_raw_with_context(client, Method::GET, &full_path, None).await?;
            print_output(&response, output)?;
        }
        ResourceAction::Create { input } => {
            let body: Value = load_json(&input)?;
            if output.dry_run {
                print_dry_run(Method::POST, &path, None, Some(&body))?;
            } else {
                let response =
                    request_raw_with_context(client, Method::POST, &path, Some(&body)).await?;
                print_output(&response, output)?;
            }
        }
        ResourceAction::Update { id, input } => {
            let body: Value = load_json(&input)?;
            let full_path = resource_path_with_id(&path, id);
            if output.dry_run {
                print_dry_run(Method::PUT, &full_path, None, Some(&body))?;
            } else {
                let response =
                    request_raw_with_context(client, Method::PUT, &full_path, Some(&body)).await?;
                print_output(&response, output)?;
            }
        }
        ResourceAction::Patch { id, input } => {
            let body: Value = load_json(&input)?;
            let full_path = resource_path_with_id(&path, id);
            if output.dry_run {
                print_dry_run(Method::PATCH, &full_path, None, Some(&body))?;
            } else {
                let response =
                    request_raw_with_context(client, Method::PATCH, &full_path, Some(&body))
                        .await?;
                print_output(&response, output)?;
            }
        }
        ResourceAction::Delete { id } => {
            let full_path = resource_path_with_id(&path, id);
            if output.dry_run {
                print_dry_run(Method::DELETE, &full_path, None, None)?;
            } else {
                let response =
                    request_raw_with_context(client, Method::DELETE, &full_path, None).await?;
                if response == Value::Null {
                    println!("deleted {}", id);
                } else {
                    print_output(&response, output)?;
                }
            }
        }
    }

    Ok(())
}

pub(crate) fn print_resources(group: Option<&str>) {
    match group {
        None => {
            println!("dcim");
            list_resource_group(DCIM_RESOURCES);
            println!("ipam");
            list_resource_group(IPAM_RESOURCES);
            println!("circuits");
            list_resource_group(CIRCUITS_RESOURCES);
            println!("tenancy");
            list_resource_group(TENANCY_RESOURCES);
            println!("extras");
            list_resource_group(EXTRAS_RESOURCES);
            println!("core");
            list_resource_group(CORE_RESOURCES);
            println!("users");
            list_resource_group(USERS_RESOURCES);
            println!("virtualization");
            list_resource_group(VIRTUALIZATION_RESOURCES);
            println!("vpn");
            list_resource_group(VPN_RESOURCES);
            println!("wireless");
            list_resource_group(WIRELESS_RESOURCES);
            println!("plugins");
            list_resource_group(PLUGINS_RESOURCES);
        }
        Some("dcim") => list_resource_group(DCIM_RESOURCES),
        Some("ipam") => list_resource_group(IPAM_RESOURCES),
        Some("circuits") => list_resource_group(CIRCUITS_RESOURCES),
        Some("tenancy") => list_resource_group(TENANCY_RESOURCES),
        Some("extras") => list_resource_group(EXTRAS_RESOURCES),
        Some("core") => list_resource_group(CORE_RESOURCES),
        Some("users") => list_resource_group(USERS_RESOURCES),
        Some("virtualization") => list_resource_group(VIRTUALIZATION_RESOURCES),
        Some("vpn") => list_resource_group(VPN_RESOURCES),
        Some("wireless") => list_resource_group(WIRELESS_RESOURCES),
        Some("plugins") => list_resource_group(PLUGINS_RESOURCES),
        Some(other) => {
            println!("unknown group '{}'", other);
        }
    }
}

fn list_resource_group(resources: &[&str]) {
    for path in resources {
        println!("  {}", resource_name(path));
    }
}

fn resource_name(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

pub(crate) fn find_resource_path(resources: &[&'static str], name: &str) -> Option<&'static str> {
    resources
        .iter()
        .copied()
        .find(|path| resource_name(path) == name)
}

pub(crate) fn resource_path_with_id(path: &str, id: i64) -> String {
    format!("{}/{}/", path.trim_end_matches('/'), id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::commands::JsonInput;
    use crate::cli::test_util::*;
    use serde_json::{Value, json};

    #[test]
    fn find_resource_path_matches_known_resource() {
        let path = find_resource_path(DCIM_RESOURCES, "devices");
        assert_eq!(path, Some("dcim/devices/"));
        let missing = find_resource_path(DCIM_RESOURCES, "not-a-device");
        assert!(missing.is_none());
        let nested = find_resource_path(PLUGINS_RESOURCES, "branch-events");
        assert_eq!(nested, Some("plugins/branching/branch-events/"));
    }

    #[test]
    fn resource_path_with_id_appends_trailing_slash() {
        let path = resource_path_with_id("dcim/devices/", 42);
        assert_eq!(path, "dcim/devices/42/");
    }

    #[tokio::test]
    async fn handle_resource_action_calls_expected_endpoint() {
        let input = || JsonInput {
            json: Some(r#"{"name":"leaf-1"}"#.to_string()),
            file: None,
        };
        let body = Some(json!({"name": "leaf-1"}));
        // (action, response, method, path, body)
        let cases = vec![
            (
                ResourceAction::List {
                    query: vec!["name=leaf-1".to_string()],
                },
                json!({"ok": true}),
                Method::GET,
                "dcim/devices/?name=leaf-1",
                None,
            ),
            (
                ResourceAction::Get { id: 42 },
                json!({"ok": true}),
                Method::GET,
                "dcim/devices/42/",
                None,
            ),
            (
                ResourceAction::Create { input: input() },
                json!({"ok": true}),
                Method::POST,
                "dcim/devices/",
                body.clone(),
            ),
            (
                ResourceAction::Update {
                    id: 7,
                    input: input(),
                },
                json!({"ok": true}),
                Method::PUT,
                "dcim/devices/7/",
                body.clone(),
            ),
            (
                ResourceAction::Patch {
                    id: 7,
                    input: input(),
                },
                json!({"ok": true}),
                Method::PATCH,
                "dcim/devices/7/",
                body.clone(),
            ),
            (
                ResourceAction::Delete { id: 7 },
                Value::Null,
                Method::DELETE,
                "dcim/devices/7/",
                None,
            ),
        ];
        for (action, response, method, path, body) in cases {
            let client = FakeApiClient::new(response);
            handle_resource_action(&client, &output_config(), "dcim/devices/", action)
                .await
                .unwrap();
            let calls = client.calls();
            assert_eq!(calls.len(), 1, "{method} {path}");
            assert_eq!(calls[0].method, method);
            assert_eq!(calls[0].path, path);
            assert_eq!(calls[0].body, body, "{method} {path}");
        }
    }

    #[tokio::test]
    async fn handle_resource_group_unknown_resource_errors() {
        let client = FakeApiClient::new(json!({"ok": true}));
        let result = handle_resource_group(
            &client,
            &output_config(),
            "dcim",
            DCIM_RESOURCES,
            "not-a-device",
            ResourceAction::List { query: vec![] },
        )
        .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn handle_resource_action_bubbles_api_error() {
        let client = ErrorApiClient;
        let action = ResourceAction::List { query: vec![] };
        let result =
            handle_resource_action(&client, &output_config(), "dcim/devices/", action).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn handle_resource_action_create_dry_run_skips_api() {
        let client = ErrorApiClient;
        let mut output = output_config();
        output.dry_run = true;
        let input = JsonInput {
            json: Some(r#"{"name":"leaf-1"}"#.to_string()),
            file: None,
        };
        let action = ResourceAction::Create { input };
        handle_resource_action(&client, &output, "dcim/devices/", action)
            .await
            .unwrap();
    }
}
