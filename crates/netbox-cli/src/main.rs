#![doc = include_str!("../docs/cli.md")]

mod cli;
mod config;

use clap::ValueEnum;
use cli::{Commands, dispatch, handle_config_command, parse_cli};
use config::{ConfigError, Profile, load_config};
use netbox::{Client, ClientConfig};
use reqwest::{
    Method,
    header::{HeaderMap, HeaderName, HeaderValue},
};
use serde_json::Value;
use std::str::FromStr;
use std::time::Duration;

#[async_trait::async_trait]
pub(crate) trait ApiClient {
    async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
    async fn graphql(
        &self,
        query: &str,
        variables: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
    async fn status(&self) -> Result<Value, Box<dyn std::error::Error>>;
    async fn schema(
        &self,
        format: Option<&str>,
        lang: Option<&str>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
}

struct NetboxApiClient {
    inner: Client,
}

#[async_trait::async_trait]
impl ApiClient for NetboxApiClient {
    async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(self.inner.request_raw(method, path, body).await?)
    }

    async fn graphql(
        &self,
        query: &str,
        variables: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let data = self
            .inner
            .graphql()
            .query(query, variables.cloned())
            .await?;
        Ok(data)
    }

    async fn status(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let status = self.inner.status().status().await?;
        Ok(serde_json::to_value(status)?)
    }

    async fn schema(
        &self,
        format: Option<&str>,
        lang: Option<&str>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let schema = self.inner.schema().schema(format, lang).await?;
        Ok(serde_json::to_value(schema)?)
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(crate) enum OutputFormat {
    Json,
    Yaml,
    Table,
}

#[derive(Clone, Debug)]
pub(crate) struct OutputConfig {
    pub(crate) format: OutputFormat,
    pub(crate) select: Option<String>,
    pub(crate) columns: Option<Vec<String>>,
    pub(crate) max_columns: usize,
    pub(crate) dry_run: bool,
}

#[derive(Clone, Debug)]
struct RequestHeader {
    name: HeaderName,
    value: HeaderValue,
}

impl FromStr for RequestHeader {
    type Err = String;

    fn from_str(header: &str) -> Result<Self, Self::Err> {
        let (name, value) = header
            .split_once(':')
            .ok_or_else(|| "header must use NAME: VALUE syntax".to_string())?;
        let name = HeaderName::from_str(name.trim())
            .map_err(|err| format!("invalid header name: {err}"))?;
        let value = HeaderValue::from_str(value.trim())
            .map_err(|err| format!("invalid value for header '{name}': {err}"))?;
        Ok(Self { name, value })
    }
}

fn resolve_token(
    cli_token: Option<String>,
    profile: &Profile,
) -> Result<Option<String>, ConfigError> {
    match cli_token.filter(|t| !t.is_empty()) {
        Some(token) => Ok(Some(token)),
        None => profile.resolve_token(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = parse_cli(std::env::args_os()).unwrap_or_else(|err| err.exit());

    let config_file = load_config().ok().flatten();

    // handle config commands first (no API access needed)
    if let Commands::Config { action } = &cli.command {
        return handle_config_command(action, &cli.profile, config_file.as_ref());
    }

    let mut profile = Profile::default();
    if let Some(ref cf) = config_file {
        if let Some(p) = cf.get_profile(&cli.profile) {
            profile = p.clone();
        } else if cli.profile != "default" {
            return Err(format!("profile '{}' not found in config file", cli.profile).into());
        }
    }

    // CLI args override config
    if cli.url.is_some() {
        profile.url = cli.url.clone();
    }
    if cli.output.is_some() {
        profile.output = cli.output.map(|o| format!("{:?}", o).to_lowercase());
    }

    let url = profile
        .url
        .clone()
        .ok_or("url not specified (use --url, NETBOX_URL, or config file)")?;
    let token = resolve_token(cli.token.clone(), &profile)?.ok_or(
        "token not specified (use --token, NETBOX_TOKEN, token_env, or token_command in config)",
    )?;

    let mut client_config = ClientConfig::new(&url, &token);
    if let Some(timeout) = profile.timeout {
        client_config = client_config.with_timeout(Duration::from_secs(timeout));
    }
    if let Some(retries) = profile.retries {
        client_config = client_config.with_max_retries(retries);
    }
    if let Some(ssl_verify) = profile.ssl_verify {
        client_config = client_config.with_ssl_verification(ssl_verify);
    }
    if let Commands::Raw { headers, .. } = &cli.command {
        let mut header_map = HeaderMap::new();
        for header in headers {
            header_map.append(header.name.clone(), header.value.clone());
        }
        client_config = client_config.with_headers(header_map);
    }

    let client = Client::new(client_config)?;
    let api = NetboxApiClient { inner: client };

    let output_format = cli.output.unwrap_or_else(|| {
        profile
            .output
            .as_deref()
            .and_then(|s| match s {
                "json" => Some(OutputFormat::Json),
                "yaml" => Some(OutputFormat::Yaml),
                "table" => Some(OutputFormat::Table),
                _ => None,
            })
            .unwrap_or(OutputFormat::Json)
    });

    let output = OutputConfig {
        format: output_format,
        select: cli.select.clone(),
        columns: cli.columns.clone(),
        max_columns: cli.max_columns,
        dry_run: cli.dry_run,
    };

    dispatch(&api, &output, cli.command).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use cli::commands::{Cli, ConfigAction, JsonInput, ResourceAction};
    use cli::test_util::*;
    use serde_json::json;
    use std::error::Error;

    fn parse_args(args: &[&str]) -> Cli {
        parse_cli(args).unwrap()
    }

    fn base_args() -> Vec<&'static str> {
        vec![
            "netbox-cli",
            "--url",
            "http://localhost:8000",
            "--token",
            "token",
        ]
    }

    fn env_api_client() -> Result<Option<NetboxApiClient>, Box<dyn Error>> {
        let token = match std::env::var("NETBOX_TOKEN") {
            Ok(token) => token,
            Err(_) => return Ok(None),
        };
        let url =
            std::env::var("NETBOX_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());
        let mut config = ClientConfig::new(url, token).with_max_retries(0);
        if std::env::var("NETBOX_INSECURE").as_deref() == Ok("1") {
            config = config.with_ssl_verification(false);
        }
        let client = Client::new(config)?;
        Ok(Some(NetboxApiClient { inner: client }))
    }

    #[test]
    fn parse_columns_flag() {
        let mut args = base_args();
        args.extend(["--columns", "id,name,status", "status"]);
        let cli = parse_args(&args);
        assert_eq!(
            cli.columns,
            Some(vec![
                "id".to_string(),
                "name".to_string(),
                "status".to_string()
            ])
        );
    }

    #[test]
    fn parse_max_columns_flag() {
        let mut args = base_args();
        args.extend(["--max-columns", "10", "status"]);
        let cli = parse_args(&args);
        assert_eq!(cli.max_columns, 10);
    }

    #[test]
    fn non_empty_cli_token_beats_profile_token_command_and_token_env() {
        let ran =
            std::env::temp_dir().join(format!("netbox-cli-token-command-{}", std::process::id()));
        let command = Profile {
            token_command: Some(format!("touch '{}'", ran.display())),
            ..Default::default()
        };
        let env = Profile {
            token_env: Some("PATH".to_string()),
            ..Default::default()
        };
        let flag = parse_args(&["netbox-cli", "--token", "flag-token", "status"]).token;
        let netbox_token = Some("env-token".to_string());
        for profile in [&command, &env] {
            for cli_token in [&flag, &netbox_token] {
                assert_eq!(
                    resolve_token(cli_token.clone(), profile).unwrap(),
                    *cli_token
                );
            }
        }
        assert!(!ran.exists());
        let echo = Profile {
            token_command: Some("echo command-token".to_string()),
            ..Default::default()
        };
        let empty_flag = parse_args(&["netbox-cli", "--token", "", "status"]).token;
        for cli_token in [None, empty_flag, Some(String::new())] {
            assert_eq!(
                resolve_token(cli_token.clone(), &echo).unwrap().as_deref(),
                Some("command-token")
            );
            assert_eq!(
                resolve_token(cli_token, &env).unwrap(),
                std::env::var("PATH").ok()
            );
        }
    }

    #[test]
    fn parse_resources_command_with_group() {
        let mut args = base_args();
        args.extend(["resources", "dcim"]);
        let cli = parse_args(&args);
        match cli.command {
            Commands::Resources { group } => {
                assert_eq!(group.as_deref(), Some("dcim"));
            }
            _ => panic!("expected resources command"),
        }
    }

    #[test]
    fn parse_raw_command_with_json() {
        let mut args = base_args();
        args.extend([
            "raw",
            "--method",
            "POST",
            "--path",
            "api/dcim/sites/",
            "--query",
            "name=dc1",
            "--json",
            r#"{"name":"dc1"}"#,
        ]);
        let cli = parse_args(&args);
        match cli.command {
            Commands::Raw {
                method,
                path,
                query,
                headers,
                input,
            } => {
                assert_eq!(method, "POST");
                assert_eq!(path, "api/dcim/sites/");
                assert_eq!(query, vec!["name=dc1"]);
                assert!(headers.is_empty());
                assert!(input.json.is_some());
                assert!(input.file.is_none());
            }
            _ => panic!("expected raw command"),
        }
    }

    #[test]
    fn parse_raw_command_with_headers() {
        let mut args = base_args();
        args.extend([
            "raw",
            "--method",
            "GET",
            "--path",
            "plugins/secrets/secrets/1/",
            "-H",
            "X-Session-Key: session-key",
            "--header",
            "X-Trace-Id: trace-id",
        ]);

        let cli = parse_args(&args);
        match cli.command {
            Commands::Raw { headers, .. } => {
                assert_eq!(headers.len(), 2);
                assert_eq!(headers[0].name.as_str(), "x-session-key");
                assert_eq!(headers[0].value, "session-key");
                assert_eq!(headers[1].name.as_str(), "x-trace-id");
                assert_eq!(headers[1].value, "trace-id");
            }
            _ => panic!("expected raw command"),
        }
    }

    #[test]
    fn parse_raw_header_preserves_colons_in_value() {
        let header = RequestHeader::from_str("X-Callback: https://example.com:8443/path").unwrap();

        assert_eq!(header.name.as_str(), "x-callback");
        assert_eq!(header.value, "https://example.com:8443/path");
    }

    #[test]
    fn parse_raw_header_rejects_invalid_syntax() {
        assert!(RequestHeader::from_str("X-Session-Key").is_err());
        assert!(RequestHeader::from_str("invalid name: value").is_err());
        assert!(RequestHeader::from_str("X-Session-Key: value\nother").is_err());
    }

    #[test]
    fn parse_config_commands() {
        for (word, expected) in [
            ("list", ConfigAction::List),
            ("show", ConfigAction::Show),
            ("validate", ConfigAction::Validate),
        ] {
            let cli = parse_args(&["netbox-cli", "config", word]);
            match cli.command {
                Commands::Config { action } => assert_eq!(
                    std::mem::discriminant(&action),
                    std::mem::discriminant(&expected),
                    "config {word}"
                ),
                _ => panic!("expected config command for {word}"),
            }
        }
    }

    #[test]
    fn parse_profile_flag() {
        for (args, expected) in [
            (
                vec!["netbox-cli", "--profile", "prod", "config", "show"],
                "prod",
            ),
            (vec!["netbox-cli", "config", "list"], "default"),
        ] {
            let cli = parse_args(&args);
            assert_eq!(cli.profile, expected, "{args:?}");
        }
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_status() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_status");
            return Ok(());
        };
        let _ = api.status().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_list_devices() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_list_devices");
            return Ok(());
        };
        cli::handle_resource_action(
            &api,
            &output_config(),
            "dcim/devices/",
            ResourceAction::List {
                query: vec!["limit=1".to_string()],
            },
        )
        .await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_output_formats() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_output_formats");
            return Ok(());
        };
        let status = api.status().await?;
        for format in [OutputFormat::Json, OutputFormat::Yaml, OutputFormat::Table] {
            let output = OutputConfig {
                format,
                select: None,
                columns: None,
                max_columns: 6,
                dry_run: false,
            };
            let rendered = cli::format_output(&status, &output)?;
            assert!(
                !rendered.trim().is_empty(),
                "expected output for {format:?}"
            );
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_select_output() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_select_output");
            return Ok(());
        };
        let status = api.status().await?;
        let output = OutputConfig {
            format: OutputFormat::Json,
            select: Some("netbox-version".to_string()),
            columns: None,
            max_columns: 6,
            dry_run: false,
        };
        let rendered = cli::format_output(&status, &output)?;
        assert!(!rendered.trim().is_empty());
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_users_config() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_users_config");
            return Ok(());
        };
        let _ = api.request_raw(Method::GET, "users/config/", None).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_raw_tag_roundtrip() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_raw_tag_roundtrip");
            return Ok(());
        };

        let name = format!(
            "cli-raw-tag-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        );
        let body = json!({
            "name": name,
            "slug": name,
            "color": "9e9e9e",
        });
        let created = api
            .request_raw(Method::POST, "extras/tags/", Some(&body))
            .await?;
        let tag_id = created
            .get("id")
            .and_then(|value| value.as_i64())
            .ok_or("missing tag id")?;
        let path = format!("extras/tags/{}/", tag_id);
        let _ = api.request_raw(Method::DELETE, &path, None).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_resource_crud_tag() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NETBOX_TOKEN not set; skipping smoke_resource_crud_tag");
            return Ok(());
        };

        let name = format!(
            "cli-resource-tag-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        );
        let create = JsonInput {
            json: Some(format!(
                r#"{{"name":"{0}","slug":"{0}","color":"9e9e9e"}}"#,
                name
            )),
            file: None,
        };
        cli::handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Create { input: create },
        )
        .await?;

        let list_path = format!("extras/tags/?name={}", name);
        let list = api.request_raw(Method::GET, &list_path, None).await?;
        let tag_id = list
            .get("results")
            .and_then(|value| value.as_array())
            .and_then(|results| results.first())
            .and_then(|value| value.get("id"))
            .and_then(|value| value.as_i64())
            .ok_or("missing tag id")?;

        let update = JsonInput {
            json: Some(format!(
                r#"{{"name":"{0}-updated","slug":"{0}-updated","color":"2196f3"}}"#,
                name
            )),
            file: None,
        };
        cli::handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Update {
                id: tag_id,
                input: update,
            },
        )
        .await?;

        let patch = JsonInput {
            json: Some(r#"{"description":"cli smoke test"}"#.to_string()),
            file: None,
        };
        cli::handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Patch {
                id: tag_id,
                input: patch,
            },
        )
        .await?;

        cli::handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Delete { id: tag_id },
        )
        .await?;
        Ok(())
    }
}
