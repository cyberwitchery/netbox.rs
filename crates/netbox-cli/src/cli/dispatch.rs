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
