use reqwest::Method;
use serde_json::Value;

use super::commands::{
    AvailabilityAction, BranchAction, CircuitsCommand, Commands, CoreCommand, DcimCommand,
    ExtrasCommand, IpamCommand, NamedLookupAction, PluginsCommand, ResourceCommand, TaskAction,
    TenancyCommand, UsersCommand, VirtualizationCommand, VpnCommand, WirelessCommand,
};
use super::handlers::{
    handle_availability_action, handle_branch_action, handle_dashboard_action, handle_get_action,
    handle_named_lookup, handle_sync_action, handle_task_action, handle_trace_action,
};
use super::output::{print_dry_run, print_output};
use super::resources::{
    CIRCUITS_RESOURCES, CORE_RESOURCES, DCIM_RESOURCES, EXTRAS_RESOURCES, IPAM_RESOURCES,
    PLUGINS_RESOURCES, TENANCY_RESOURCES, USERS_RESOURCES, VIRTUALIZATION_RESOURCES, VPN_RESOURCES,
    WIRELESS_RESOURCES, handle_resource_group, print_resources,
};
use super::util::{
    append_query, build_schema_path, load_graphql_query, load_graphql_vars, load_json,
    load_json_optional, normalize_api_path, request_raw_with_context, wrap_request_error,
};
use crate::{ApiClient, OutputConfig};

type DispatchResult = Result<(), Box<dyn std::error::Error>>;

async fn resource(
    client: &impl ApiClient,
    output: &OutputConfig,
    app: &str,
    table: &[&'static str],
    args: &[String],
) -> DispatchResult {
    let ResourceCommand { resource, action } = ResourceCommand::try_parse_for(app, args)?;
    handle_resource_group(client, output, app, table, &resource, action).await
}

/// Runs every command except `config`, which needs no client.
pub(crate) async fn dispatch(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: Commands,
) -> DispatchResult {
    match command {
        Commands::Config { .. } => unreachable!("config commands run before client setup"),
        Commands::Resources { group } => print_resources(group.as_deref()),
        Commands::Dcim(command) => dcim(client, output, command).await?,
        Commands::Ipam(command) => ipam(client, output, command).await?,
        Commands::Circuits(command) => circuits(client, output, command).await?,
        Commands::Extras(command) => extras(client, output, command).await?,
        Commands::Core(command) => core(client, output, command).await?,
        Commands::Users(command) => users(client, output, command).await?,
        Commands::Virtualization(command) => virtualization(client, output, command).await?,
        Commands::Plugins(command) => plugins(client, output, command).await?,
        Commands::Tenancy(TenancyCommand::Resource(args)) => {
            resource(client, output, "tenancy", TENANCY_RESOURCES, &args).await?
        }
        Commands::Vpn(VpnCommand::Resource(args)) => {
            resource(client, output, "vpn", VPN_RESOURCES, &args).await?
        }
        Commands::Wireless(WirelessCommand::Resource(args)) => {
            resource(client, output, "wireless", WIRELESS_RESOURCES, &args).await?
        }
        Commands::Status => {
            let value = client
                .status()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "status/", err))?;
            print_output(&value, output)?;
        }
        Commands::Schema { format, lang } => {
            let schema_path = build_schema_path(format.as_deref(), lang.as_deref())?;
            let value = client
                .schema(format.as_deref(), lang.as_deref())
                .await
                .map_err(|err| wrap_request_error(Method::GET, &schema_path, err))?;
            print_output(&value, output)?;
        }
        Commands::Graphql { input } => {
            let query = load_graphql_query(&input)?;
            let vars = load_graphql_vars(&input)?;
            let response = client
                .graphql(&query, vars.as_ref())
                .await
                .map_err(|err| wrap_request_error(Method::POST, "graphql/", err))?;
            print_output(&response, output)?;
        }
        Commands::Raw {
            method,
            path,
            query,
            headers: _,
            input,
        } => {
            let method = Method::from_bytes(method.as_bytes())?;
            let body: Option<Value> = load_json_optional(&input)?;
            let path = normalize_api_path(&path);
            let full_path = append_query(&path, &query)?;
            if output.dry_run && method != Method::GET {
                print_dry_run(method, &full_path, None, body.as_ref())?;
            } else {
                let response =
                    request_raw_with_context(client, method, &full_path, body.as_ref()).await?;
                print_output(&response, output)?;
            }
        }
    }

    Ok(())
}

async fn dcim(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: DcimCommand,
) -> DispatchResult {
    match command {
        DcimCommand::GetConnectedDevice {
            peer_device,
            peer_interface,
        } => {
            let path = append_query(
                "dcim/connected-device/",
                &[
                    format!("peer_device={}", peer_device),
                    format!("peer_interface={}", peer_interface),
                ],
            )?;
            let response = request_raw_with_context(client, Method::GET, &path, None).await?;
            print_output(&response, output)
        }
        DcimCommand::Trace(resource) => handle_trace_action(client, output, resource).await,
        DcimCommand::Resource(args) => {
            resource(client, output, "dcim", DCIM_RESOURCES, &args).await
        }
    }
}

async fn ipam(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: IpamCommand,
) -> DispatchResult {
    let (path, action) = match command {
        IpamCommand::ListAvailableIpsInPrefix { id } => (
            format!("ipam/prefixes/{}/available-ips/", id),
            AvailabilityAction::List,
        ),
        IpamCommand::AllocateIpsInPrefix { id, input } => (
            format!("ipam/prefixes/{}/available-ips/", id),
            AvailabilityAction::Create { input },
        ),
        IpamCommand::ListAvailablePrefixesInPrefix { id } => (
            format!("ipam/prefixes/{}/available-prefixes/", id),
            AvailabilityAction::List,
        ),
        IpamCommand::AllocatePrefixesInPrefix { id, input } => (
            format!("ipam/prefixes/{}/available-prefixes/", id),
            AvailabilityAction::Create { input },
        ),
        IpamCommand::ListAvailableIpsInRange { id } => (
            format!("ipam/ip-ranges/{}/available-ips/", id),
            AvailabilityAction::List,
        ),
        IpamCommand::AllocateIpsInRange { id, input } => (
            format!("ipam/ip-ranges/{}/available-ips/", id),
            AvailabilityAction::Create { input },
        ),
        IpamCommand::ListAvailableVlansInGroup { id } => (
            format!("ipam/vlan-groups/{}/available-vlans/", id),
            AvailabilityAction::List,
        ),
        IpamCommand::AllocateVlansInGroup { id, input } => (
            format!("ipam/vlan-groups/{}/available-vlans/", id),
            AvailabilityAction::Create { input },
        ),
        IpamCommand::ListAvailableAsnsInRange { id } => (
            format!("ipam/asn-ranges/{}/available-asns/", id),
            AvailabilityAction::List,
        ),
        IpamCommand::AllocateAsnsInRange { id, input } => (
            format!("ipam/asn-ranges/{}/available-asns/", id),
            AvailabilityAction::Create { input },
        ),
        IpamCommand::Resource(args) => {
            return resource(client, output, "ipam", IPAM_RESOURCES, &args).await;
        }
    };
    handle_availability_action(client, output, &path, action).await
}

async fn circuits(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: CircuitsCommand,
) -> DispatchResult {
    let path = match command {
        CircuitsCommand::ListCircuitTerminationPaths { id } => {
            format!("circuits/circuit-terminations/{}/paths/", id)
        }
        CircuitsCommand::ListVirtualCircuitTerminationPaths { id } => {
            format!("circuits/virtual-circuit-terminations/{}/paths/", id)
        }
        CircuitsCommand::Resource(args) => {
            return resource(client, output, "circuits", CIRCUITS_RESOURCES, &args).await;
        }
    };
    handle_get_action(client, output, &path).await
}

async fn extras(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: ExtrasCommand,
) -> DispatchResult {
    let path = match command {
        ExtrasCommand::Dashboard(action) => {
            return handle_dashboard_action(client, output, action).await;
        }
        ExtrasCommand::ListCustomFieldChoices { id } => {
            let path = format!("extras/custom-field-choice-sets/{}/choices/", id);
            return handle_get_action(client, output, &path).await;
        }
        ExtrasCommand::SyncConfigContext { id } => format!("extras/config-contexts/{}/sync/", id),
        ExtrasCommand::SyncConfigContextProfile { id } => {
            format!("extras/config-context-profiles/{}/sync/", id)
        }
        ExtrasCommand::SyncConfigTemplate { id } => format!("extras/config-templates/{}/sync/", id),
        ExtrasCommand::RenderConfigTemplate { id } => {
            format!("extras/config-templates/{}/render/", id)
        }
        ExtrasCommand::SyncExportTemplate { id } => format!("extras/export-templates/{}/sync/", id),
        ExtrasCommand::Resource(args) => {
            return resource(client, output, "extras", EXTRAS_RESOURCES, &args).await;
        }
    };
    handle_sync_action(client, output, &path).await
}

async fn core(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: CoreCommand,
) -> DispatchResult {
    match command {
        CoreCommand::ListBackgroundQueues => {
            handle_named_lookup(
                client,
                output,
                "core/background-queues/",
                NamedLookupAction::List,
            )
            .await
        }
        CoreCommand::GetBackgroundQueue { name } => {
            let action = NamedLookupAction::Get { name };
            handle_named_lookup(client, output, "core/background-queues/", action).await
        }
        CoreCommand::ListBackgroundWorkers => {
            handle_named_lookup(
                client,
                output,
                "core/background-workers/",
                NamedLookupAction::List,
            )
            .await
        }
        CoreCommand::GetBackgroundWorker { name } => {
            let action = NamedLookupAction::Get { name };
            handle_named_lookup(client, output, "core/background-workers/", action).await
        }
        CoreCommand::EnqueueTask { id } => {
            handle_task_action(client, output, &id, TaskAction::Enqueue).await
        }
        CoreCommand::StopTask { id } => {
            handle_task_action(client, output, &id, TaskAction::Stop).await
        }
        CoreCommand::RequeueTask { id } => {
            handle_task_action(client, output, &id, TaskAction::Requeue).await
        }
        CoreCommand::DeleteTask { id } => {
            handle_task_action(client, output, &id, TaskAction::Delete).await
        }
        CoreCommand::SyncDataSource { id } => {
            let path = format!("core/data-sources/{}/sync/", id);
            handle_sync_action(client, output, &path).await
        }
        CoreCommand::Resource(args) => {
            resource(client, output, "core", CORE_RESOURCES, &args).await
        }
    }
}

async fn users(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: UsersCommand,
) -> DispatchResult {
    match command {
        UsersCommand::GetConfig => {
            let response =
                request_raw_with_context(client, Method::GET, "users/config/", None).await?;
            print_output(&response, output)
        }
        UsersCommand::ProvisionToken { input } => {
            let request: Value = load_json(&input)?;
            if output.dry_run {
                print_dry_run(
                    Method::POST,
                    "users/tokens/provision/",
                    None,
                    Some(&request),
                )
            } else {
                let response = request_raw_with_context(
                    client,
                    Method::POST,
                    "users/tokens/provision/",
                    Some(&request),
                )
                .await?;
                print_output(&response, output)
            }
        }
        UsersCommand::Resource(args) => {
            resource(client, output, "users", USERS_RESOURCES, &args).await
        }
    }
}

async fn virtualization(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: VirtualizationCommand,
) -> DispatchResult {
    match command {
        VirtualizationCommand::RenderVmConfig { id } => {
            let path = format!("virtualization/virtual-machines/{}/render-config/", id);
            handle_sync_action(client, output, &path).await
        }
        VirtualizationCommand::Resource(args) => {
            resource(
                client,
                output,
                "virtualization",
                VIRTUALIZATION_RESOURCES,
                &args,
            )
            .await
        }
    }
}

async fn plugins(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: PluginsCommand,
) -> DispatchResult {
    let (id, action) = match command {
        PluginsCommand::MergeBranch { id, input } => (id, BranchAction::Merge { input }),
        PluginsCommand::RevertBranch { id, input } => (id, BranchAction::Revert { input }),
        PluginsCommand::SyncBranch { id, input } => (id, BranchAction::Sync { input }),
        PluginsCommand::Resource(args) => {
            return resource(client, output, "plugins", PLUGINS_RESOURCES, &args).await;
        }
    };
    handle_branch_action(client, output, id, action).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::commands::parse_cli;
    use crate::cli::test_util::*;
    use serde_json::json;

    async fn run(
        args: &str,
        dry_run: bool,
    ) -> Result<Vec<RecordedCall>, Box<dyn std::error::Error>> {
        let cli = parse_cli(std::iter::once("netbox-cli").chain(args.split_whitespace()))?;
        let client = FakeApiClient::new(json!({"ok": true}));
        let mut output = output_config();
        output.dry_run = dry_run;
        dispatch(&client, &output, cli.command).await?;
        Ok(client.calls())
    }

    #[tokio::test]
    async fn commands_send_their_requests_and_writes_honour_dry_run() {
        let body = Some(json!({"name": "x"}));
        let empty = Some(json!({}));
        let null = Some(Value::Null);
        let cases = vec![
            (
                "extras get-dashboard",
                Method::GET,
                "extras/dashboard/",
                None,
            ),
            (
                r#"extras update-dashboard --json {"name":"x"}"#,
                Method::PUT,
                "extras/dashboard/",
                body.clone(),
            ),
            (
                r#"extras patch-dashboard --json {"name":"x"}"#,
                Method::PATCH,
                "extras/dashboard/",
                body.clone(),
            ),
            (
                "extras delete-dashboard",
                Method::DELETE,
                "extras/dashboard/",
                None,
            ),
            (
                "core list-background-queues",
                Method::GET,
                "core/background-queues/",
                None,
            ),
            (
                "core get-background-queue default",
                Method::GET,
                "core/background-queues/default/",
                None,
            ),
            (
                "core list-background-workers",
                Method::GET,
                "core/background-workers/",
                None,
            ),
            (
                "core get-background-worker w1",
                Method::GET,
                "core/background-workers/w1/",
                None,
            ),
            ("users get-config", Method::GET, "users/config/", None),
            (
                "dcim get-connected-device --peer-device sw1 --peer-interface eth0",
                Method::GET,
                "dcim/connected-device/?peer_device=sw1&peer_interface=eth0",
                None,
            ),
            (
                r#"users provision-token --json {"name":"x"}"#,
                Method::POST,
                "users/tokens/provision/",
                body.clone(),
            ),
            (
                r#"plugins merge-branch 12 --json {"name":"x"}"#,
                Method::POST,
                "plugins/branching/branches/12/merge/",
                body.clone(),
            ),
            (
                r#"plugins revert-branch 12 --json {"name":"x"}"#,
                Method::POST,
                "plugins/branching/branches/12/revert/",
                body.clone(),
            ),
            (
                r#"plugins sync-branch 12 --json {"name":"x"}"#,
                Method::POST,
                "plugins/branching/branches/12/sync/",
                body.clone(),
            ),
            (
                "ipam list-available-ips-in-prefix 42",
                Method::GET,
                "ipam/prefixes/42/available-ips/",
                None,
            ),
            (
                r#"ipam allocate-ips-in-prefix 42 --json {"name":"x"}"#,
                Method::POST,
                "ipam/prefixes/42/available-ips/",
                body.clone(),
            ),
            (
                "ipam list-available-prefixes-in-prefix 42",
                Method::GET,
                "ipam/prefixes/42/available-prefixes/",
                None,
            ),
            (
                r#"ipam allocate-prefixes-in-prefix 42 --json {"name":"x"}"#,
                Method::POST,
                "ipam/prefixes/42/available-prefixes/",
                body.clone(),
            ),
            (
                "ipam list-available-ips-in-range 7",
                Method::GET,
                "ipam/ip-ranges/7/available-ips/",
                None,
            ),
            (
                r#"ipam allocate-ips-in-range 7 --json {"name":"x"}"#,
                Method::POST,
                "ipam/ip-ranges/7/available-ips/",
                body.clone(),
            ),
            (
                "ipam list-available-vlans-in-group 3",
                Method::GET,
                "ipam/vlan-groups/3/available-vlans/",
                None,
            ),
            (
                r#"ipam allocate-vlans-in-group 3 --json {"name":"x"}"#,
                Method::POST,
                "ipam/vlan-groups/3/available-vlans/",
                body.clone(),
            ),
            (
                "ipam list-available-asns-in-range 2",
                Method::GET,
                "ipam/asn-ranges/2/available-asns/",
                None,
            ),
            (
                r#"ipam allocate-asns-in-range 2 --json {"name":"x"}"#,
                Method::POST,
                "ipam/asn-ranges/2/available-asns/",
                body.clone(),
            ),
            (
                "core enqueue-task abc",
                Method::POST,
                "core/background-tasks/abc/enqueue/",
                null.clone(),
            ),
            (
                "core stop-task abc",
                Method::POST,
                "core/background-tasks/abc/stop/",
                null.clone(),
            ),
            (
                "core requeue-task abc",
                Method::POST,
                "core/background-tasks/abc/requeue/",
                null.clone(),
            ),
            (
                "core delete-task abc",
                Method::POST,
                "core/background-tasks/abc/delete/",
                null.clone(),
            ),
            (
                "core sync-data-source 3",
                Method::POST,
                "core/data-sources/3/sync/",
                empty.clone(),
            ),
            (
                "extras sync-config-context 5",
                Method::POST,
                "extras/config-contexts/5/sync/",
                empty.clone(),
            ),
            (
                "extras sync-config-context-profile 6",
                Method::POST,
                "extras/config-context-profiles/6/sync/",
                empty.clone(),
            ),
            (
                "extras sync-config-template 2",
                Method::POST,
                "extras/config-templates/2/sync/",
                empty.clone(),
            ),
            (
                "extras render-config-template 2",
                Method::POST,
                "extras/config-templates/2/render/",
                empty.clone(),
            ),
            (
                "extras sync-export-template 4",
                Method::POST,
                "extras/export-templates/4/sync/",
                empty.clone(),
            ),
            (
                "extras list-custom-field-choices 1",
                Method::GET,
                "extras/custom-field-choice-sets/1/choices/",
                None,
            ),
            (
                "circuits list-circuit-termination-paths 10",
                Method::GET,
                "circuits/circuit-terminations/10/paths/",
                None,
            ),
            (
                "circuits list-virtual-circuit-termination-paths 11",
                Method::GET,
                "circuits/virtual-circuit-terminations/11/paths/",
                None,
            ),
            (
                "dcim trace-interface 1",
                Method::GET,
                "dcim/interfaces/1/trace/",
                None,
            ),
            (
                "dcim trace-console-port 2",
                Method::GET,
                "dcim/console-ports/2/trace/",
                None,
            ),
            (
                "dcim trace-console-server-port 3",
                Method::GET,
                "dcim/console-server-ports/3/trace/",
                None,
            ),
            (
                "dcim trace-power-port 4",
                Method::GET,
                "dcim/power-ports/4/trace/",
                None,
            ),
            (
                "dcim trace-power-outlet 5",
                Method::GET,
                "dcim/power-outlets/5/trace/",
                None,
            ),
            (
                "dcim trace-power-feed 6",
                Method::GET,
                "dcim/power-feeds/6/trace/",
                None,
            ),
            (
                "virtualization render-vm-config 33",
                Method::POST,
                "virtualization/virtual-machines/33/render-config/",
                empty.clone(),
            ),
            ("dcim devices get 1", Method::GET, "dcim/devices/1/", None),
            (
                "tenancy tenants list --query name=a",
                Method::GET,
                "tenancy/tenants/?name=a",
                None,
            ),
            (
                r#"plugins branches create --json {"name":"x"}"#,
                Method::POST,
                "plugins/branching/branches/",
                body.clone(),
            ),
            (
                "ipam prefixes delete 3",
                Method::DELETE,
                "ipam/prefixes/3/",
                None,
            ),
            (
                r#"raw --method POST --path api/dcim/sites/ --query name=dc1 --json {"name":"x"}"#,
                Method::POST,
                "dcim/sites/?name=dc1",
                body.clone(),
            ),
        ];
        for (args, method, path, body) in cases {
            let expected = RecordedCall {
                method: method.clone(),
                path: path.to_string(),
                body,
            };
            assert_eq!(run(args, false).await.unwrap(), [expected], "{args}");
            if method != Method::GET {
                assert!(
                    run(args, true).await.unwrap().is_empty(),
                    "{args} --dry-run"
                );
            }
        }
    }

    #[tokio::test]
    async fn unknown_resource_errors_before_any_request() {
        let err = run("ipam not-a-resource list", false).await.unwrap_err();
        assert!(
            err.to_string()
                .contains("unknown ipam resource 'not-a-resource'")
        );
    }
}
