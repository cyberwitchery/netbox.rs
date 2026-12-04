use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

use crate::{OutputFormat, RequestHeader};

const RESOURCE_HELP: &str = "every resource of this app also takes `<RESOURCE> <ACTION>` \
(list, get, create, update, patch, delete); `netbox-cli resources` lists them";

#[derive(Parser)]
#[command(name = "netbox-cli")]
#[command(about = "CLI tool for testing NetBox API client", long_about = None)]
pub(crate) struct Cli {
    /// NetBox instance URL (overrides config file)
    #[arg(short, long, env = "NETBOX_URL")]
    pub(crate) url: Option<String>,

    /// API token (overrides config file)
    #[arg(short, long, env = "NETBOX_TOKEN")]
    pub(crate) token: Option<String>,

    /// config profile to use (default: "default")
    #[arg(short, long, default_value = "default")]
    pub(crate) profile: String,

    /// output format (json, yaml, table)
    #[arg(long, value_enum)]
    pub(crate) output: Option<OutputFormat>,

    /// select a field from the response (dot path)
    #[arg(long)]
    pub(crate) select: Option<String>,

    /// columns to show in table output (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub(crate) columns: Option<Vec<String>>,

    /// maximum columns in table output (default: 6)
    #[arg(long, default_value = "6")]
    pub(crate) max_columns: usize,

    /// print the request and skip write operations
    #[arg(long)]
    pub(crate) dry_run: bool,

    #[command(subcommand)]
    pub(crate) command: Commands,
}

/// Parses the arguments, including the `<RESOURCE> <ACTION>` of a generic resource command.
pub(crate) fn parse_cli<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = Cli::try_parse_from(args)?;
    if let Some((app, args)) = cli.command.resource_args() {
        ResourceCommand::try_parse_for(app, args)?;
    }
    Ok(cli)
}

#[derive(Subcommand)]
pub(crate) enum ConfigAction {
    /// show the resolved configuration for a profile
    Show,
    /// list all available profiles
    List,
    /// validate a profile configuration
    Validate,
    /// show the config file path
    Path,
}

fn id_parser() -> clap::builder::RangedI64ValueParser<i64> {
    clap::value_parser!(i64).range(0..)
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    /// manage configuration profiles
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// list resources by group (or all resources)
    Resources {
        /// resource group name (dcim, ipam, circuits, tenancy, extras, core, users, virtualization, vpn, wireless, plugins)
        group: Option<String>,
    },
    /// DCIM resources (devices, racks, interfaces, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Dcim(DcimCommand),
    /// IPAM resources (prefixes, addresses, vlans, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Ipam(IpamCommand),
    /// circuits resources (providers, circuits, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Circuits(CircuitsCommand),
    /// tenancy resources (tenants, contacts, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Tenancy(TenancyCommand),
    /// extras resources (tags, scripts, custom fields, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Extras(ExtrasCommand),
    /// core resources (jobs, object changes, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Core(CoreCommand),
    /// users resources (users, groups, tokens, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Users(UsersCommand),
    /// virtualization resources (clusters, vms, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Virtualization(VirtualizationCommand),
    /// VPN resources (tunnels, ike, ipsec, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Vpn(VpnCommand),
    /// wireless resources (lans, links, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Wireless(WirelessCommand),
    /// plugin resources (branching data)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Plugins(PluginsCommand),
    /// fetch NetBox status
    Status,
    /// fetch OpenAPI schema
    Schema {
        /// schema format (json, yaml)
        #[arg(long)]
        format: Option<String>,
        /// schema language
        #[arg(long)]
        lang: Option<String>,
    },
    /// run a read-only graphql query
    Graphql {
        #[command(flatten)]
        input: GraphqlInput,
    },
    /// make a raw API request (covers all endpoints)
    Raw {
        /// HTTP method (GET, POST, PATCH, PUT, DELETE)
        #[arg(long)]
        method: String,
        /// API path, e.g. "dcim/devices/"
        #[arg(long)]
        path: String,
        /// query string parameters (repeatable key=value)
        #[arg(long = "query")]
        query: Vec<String>,
        /// request header (repeatable NAME: VALUE)
        #[arg(short = 'H', long = "header", value_name = "NAME: VALUE")]
        headers: Vec<RequestHeader>,
        #[command(flatten)]
        input: JsonInputOptional,
    },
}

impl Commands {
    /// The app and the unparsed `<RESOURCE> <ACTION>` arguments of a generic resource command.
    pub(crate) fn resource_args(&self) -> Option<(&'static str, &[String])> {
        match self {
            Commands::Dcim(DcimCommand::Resource(args)) => Some(("dcim", args)),
            Commands::Ipam(IpamCommand::Resource(args)) => Some(("ipam", args)),
            Commands::Circuits(CircuitsCommand::Resource(args)) => Some(("circuits", args)),
            Commands::Tenancy(TenancyCommand::Resource(args)) => Some(("tenancy", args)),
            Commands::Extras(ExtrasCommand::Resource(args)) => Some(("extras", args)),
            Commands::Core(CoreCommand::Resource(args)) => Some(("core", args)),
            Commands::Users(UsersCommand::Resource(args)) => Some(("users", args)),
            Commands::Virtualization(VirtualizationCommand::Resource(args)) => {
                Some(("virtualization", args))
            }
            Commands::Vpn(VpnCommand::Resource(args)) => Some(("vpn", args)),
            Commands::Wireless(WirelessCommand::Resource(args)) => Some(("wireless", args)),
            Commands::Plugins(PluginsCommand::Resource(args)) => Some(("plugins", args)),
            _ => None,
        }
    }
}

/// `<RESOURCE> <ACTION>` on any resource of an app
#[derive(Parser, Debug)]
#[command(no_binary_name = true)]
pub(crate) struct ResourceCommand {
    /// resource name (`netbox-cli resources <APP>` lists them)
    pub(crate) resource: String,
    #[command(subcommand)]
    pub(crate) action: ResourceAction,
}

impl ResourceCommand {
    pub(crate) fn try_parse_for(app: &str, args: &[String]) -> Result<Self, clap::Error> {
        let mut command = Self::command().bin_name(format!("netbox-cli {app}"));
        let matches = command.try_get_matches_from_mut(args)?;
        Self::from_arg_matches(&matches).map_err(|err| err.format(&mut command))
    }
}

#[derive(Subcommand)]
pub(crate) enum DcimCommand {
    /// find a device connected to a peer device/interface
    GetConnectedDevice {
        /// peer device name
        #[arg(long)]
        peer_device: String,
        /// peer interface name
        #[arg(long)]
        peer_interface: String,
    },
    #[command(flatten)]
    Trace(TraceableResource),
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum IpamCommand {
    /// list available IPs in a prefix
    ListAvailableIpsInPrefix {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create IPs from the available IPs in a prefix
    AllocateIpsInPrefix {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available prefixes in a prefix
    ListAvailablePrefixesInPrefix {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create prefixes from the available prefixes in a prefix
    AllocatePrefixesInPrefix {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available IPs in an IP range
    ListAvailableIpsInRange {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create IPs from the available IPs in an IP range
    AllocateIpsInRange {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available VLANs in a VLAN group
    ListAvailableVlansInGroup {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create VLANs from the available VLANs in a VLAN group
    AllocateVlansInGroup {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available ASNs in an ASN range
    ListAvailableAsnsInRange {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create ASNs from the available ASNs in an ASN range
    AllocateAsnsInRange {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum CircuitsCommand {
    /// get circuit termination paths
    ListCircuitTerminationPaths {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// get virtual circuit termination paths
    ListVirtualCircuitTerminationPaths {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum TenancyCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum ExtrasCommand {
    #[command(flatten)]
    Dashboard(DashboardAction),
    /// sync a config context
    SyncConfigContext {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// sync a config context profile
    SyncConfigContextProfile {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// sync a config template
    SyncConfigTemplate {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// render a config template
    RenderConfigTemplate {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// sync an export template
    SyncExportTemplate {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// get custom field choices
    ListCustomFieldChoices {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum CoreCommand {
    /// list background queue summaries
    ListBackgroundQueues,
    /// get a background queue summary by name
    GetBackgroundQueue { name: String },
    /// list background worker summaries
    ListBackgroundWorkers,
    /// get a background worker summary by name
    GetBackgroundWorker { name: String },
    /// enqueue a background task
    EnqueueTask { id: String },
    /// stop a background task
    StopTask { id: String },
    /// requeue a background task
    RequeueTask { id: String },
    /// delete a background task
    DeleteTask { id: String },
    /// sync a data source
    SyncDataSource {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum UsersCommand {
    /// fetch current user config
    GetConfig,
    /// provision a token with username/password
    ProvisionToken {
        #[command(flatten)]
        input: JsonInput,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum VirtualizationCommand {
    /// render VM config
    RenderVmConfig {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum VpnCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum WirelessCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum PluginsCommand {
    /// merge a branch (branching plugin)
    MergeBranch {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// revert a branch (branching plugin)
    RevertBranch {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// sync a branch (branching plugin)
    SyncBranch {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand, Debug)]
pub(crate) enum ResourceAction {
    /// list resources
    List {
        /// query string parameters (repeatable key=value)
        #[arg(long = "query")]
        query: Vec<String>,
    },
    /// get a resource by id
    Get {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// create a resource
    Create {
        #[command(flatten)]
        input: JsonInput,
    },
    /// update a resource (PUT)
    Update {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// patch a resource
    Patch {
        #[arg(value_parser = id_parser())]
        id: i64,
        #[command(flatten)]
        input: JsonInput,
    },
    /// delete a resource
    Delete {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
}

#[derive(Subcommand)]
pub(crate) enum DashboardAction {
    /// fetch the dashboard config
    #[command(name = "get-dashboard")]
    Get,
    /// update the dashboard config (PUT)
    #[command(name = "update-dashboard")]
    Update {
        #[command(flatten)]
        input: JsonInput,
    },
    /// patch the dashboard config
    #[command(name = "patch-dashboard")]
    Patch {
        #[command(flatten)]
        input: JsonInput,
    },
    /// delete the dashboard config
    #[command(name = "delete-dashboard")]
    Delete,
}

pub(crate) enum NamedLookupAction {
    List,
    Get { name: String },
}

pub(crate) enum BranchAction {
    Merge { input: JsonInput },
    Revert { input: JsonInput },
    Sync { input: JsonInput },
}

pub(crate) enum AvailabilityAction {
    List,
    Create { input: JsonInput },
}

pub(crate) enum TaskAction {
    Enqueue,
    Stop,
    Requeue,
    Delete,
}

#[derive(Subcommand)]
pub(crate) enum TraceableResource {
    /// trace an interface
    #[command(name = "trace-interface")]
    Interface {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// trace a console port
    #[command(name = "trace-console-port")]
    ConsolePort {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// trace a console server port
    #[command(name = "trace-console-server-port")]
    ConsoleServerPort {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// trace a power port
    #[command(name = "trace-power-port")]
    PowerPort {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// trace a power outlet
    #[command(name = "trace-power-outlet")]
    PowerOutlet {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
    /// trace a power feed
    #[command(name = "trace-power-feed")]
    PowerFeed {
        #[arg(value_parser = id_parser())]
        id: i64,
    },
}

#[derive(Args, Debug)]
pub(crate) struct JsonInput {
    /// JSON payload string
    #[arg(long, required_unless_present = "file")]
    pub(crate) json: Option<String>,
    /// JSON payload file path
    #[arg(long, required_unless_present = "json")]
    pub(crate) file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub(crate) struct JsonInputOptional {
    /// JSON payload string
    #[arg(long)]
    pub(crate) json: Option<String>,
    /// JSON payload file path
    #[arg(long)]
    pub(crate) file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub(crate) struct GraphqlInput {
    /// GraphQL query string
    #[arg(long, required_unless_present = "query_file")]
    pub(crate) query: Option<String>,
    /// GraphQL query file path
    #[arg(long, required_unless_present = "query")]
    pub(crate) query_file: Option<PathBuf>,
    /// JSON variables payload
    #[arg(long)]
    pub(crate) vars: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::resources::{
        CIRCUITS_RESOURCES, CORE_RESOURCES, DCIM_RESOURCES, EXTRAS_RESOURCES, IPAM_RESOURCES,
        PLUGINS_RESOURCES, TENANCY_RESOURCES, USERS_RESOURCES, VIRTUALIZATION_RESOURCES,
        VPN_RESOURCES, WIRELESS_RESOURCES, find_resource_path,
    };
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        parse_cli(["netbox-cli"].iter().chain(args))
    }

    fn resource(args: &[&str]) -> (&'static str, ResourceCommand) {
        let cli = parse(args).unwrap();
        let (app, args) = cli.command.resource_args().expect("a resource command");
        (app, ResourceCommand::try_parse_for(app, args).unwrap())
    }

    #[test]
    fn command_tree_passes_clap_debug_asserts() {
        Cli::command().debug_assert();
    }

    #[test]
    fn every_table_resource_parses_as_a_resource_command() {
        let apps: [(&str, &[&'static str]); 11] = [
            ("dcim", DCIM_RESOURCES),
            ("ipam", IPAM_RESOURCES),
            ("circuits", CIRCUITS_RESOURCES),
            ("tenancy", TENANCY_RESOURCES),
            ("extras", EXTRAS_RESOURCES),
            ("core", CORE_RESOURCES),
            ("users", USERS_RESOURCES),
            ("virtualization", VIRTUALIZATION_RESOURCES),
            ("vpn", VPN_RESOURCES),
            ("wireless", WIRELESS_RESOURCES),
            ("plugins", PLUGINS_RESOURCES),
        ];
        for (app, table) in apps {
            for path in table {
                let name = path.trim_end_matches('/').rsplit('/').next().unwrap();
                let (parsed_app, list) = resource(&[app, name, "list"]);
                assert_eq!(parsed_app, app, "{app} {name}");
                assert_eq!(find_resource_path(table, &list.resource), Some(*path));
                assert!(
                    matches!(&list.action, ResourceAction::List { query } if query.is_empty()),
                    "{app} {name} list"
                );
                let (_, get) = resource(&[app, name, "get", "1"]);
                assert_eq!(get.resource, name);
                assert!(
                    matches!(get.action, ResourceAction::Get { id: 1 }),
                    "{app} {name} get 1"
                );
            }
        }
    }

    #[test]
    fn resource_actions_keep_their_arguments() {
        let (_, list) = resource(&[
            "dcim",
            "devices",
            "list",
            "--query",
            "name=leaf-1",
            "--query",
            "limit=5",
        ]);
        assert!(matches!(
            list.action,
            ResourceAction::List { query } if query == ["name=leaf-1", "limit=5"]
        ));
        let (_, create) = resource(&["ipam", "prefixes", "create", "--file", "prefix.json"]);
        assert!(matches!(
            create.action,
            ResourceAction::Create { input } if input.file.is_some() && input.json.is_none()
        ));
    }

    #[test]
    fn resource_command_errors_are_parse_errors() {
        for (args, kind) in [
            (
                &["dcim", "devices", "get", "--", "-1"][..],
                ErrorKind::ValueValidation,
            ),
            (
                &["dcim", "devices", "get"],
                ErrorKind::MissingRequiredArgument,
            ),
            (&["ipam", "prefixes"], ErrorKind::MissingSubcommand),
            (&["ipam", "prefixes", "fetch"], ErrorKind::InvalidSubcommand),
            (&["ipam", "prefixes", "--help"], ErrorKind::DisplayHelp),
            (
                &["extras", "update-dashboard"],
                ErrorKind::MissingRequiredArgument,
            ),
            (
                &["ipam-prefix-available-ips", "42", "list"],
                ErrorKind::InvalidSubcommand,
            ),
        ] {
            let err = parse(args)
                .err()
                .unwrap_or_else(|| panic!("{args:?} parsed"));
            assert_eq!(err.kind(), kind, "{args:?}");
        }
    }
}
