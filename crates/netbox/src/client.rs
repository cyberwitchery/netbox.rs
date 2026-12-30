//! netbox api client

use crate::circuits::CircuitsApi;
use crate::config::ClientConfig;
use crate::core::CoreApi;
use crate::dcim::DcimApi;
use crate::error::{Error, Result};
use crate::extras::ExtrasApi;
use crate::graphql::GraphqlApi;
use crate::ipam::IpamApi;
use crate::plugins::PluginsApi;
use crate::resource::Resource;
use crate::schema::SchemaApi;
use crate::status::StatusApi;
use crate::tenancy::TenancyApi;
use crate::users::UsersApi;
use crate::virtualization::VirtualizationApi;
use crate::vpn::VpnApi;
use crate::wireless::WirelessApi;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT};
use reqwest::{Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::Duration;
use std::time::Instant;
use tokio::time::sleep;

/// hard ceiling for any single retry delay
const RETRY_MAX_BACKOFF: Duration = Duration::from_secs(30);

/// the main netbox api client
///
/// # Example
///
/// ```no_run
/// use netbox::{Client, ClientConfig};
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let config = ClientConfig::new("https://netbox.example.com", "your-api-token");
/// let client = Client::new(config)?;
///
/// // use the client to access different api modules
/// // let devices = client.dcim().devices().list().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    config: Arc<ClientConfig>,
    http_client: reqwest::Client,
    openapi_config: OnceLock<netbox_openapi::apis::configuration::Configuration>,
}

impl Client {
    /// create a new netbox client
    ///
    /// # Errors
    ///
    /// returns an error if the configuration is invalid or the http client cannot be created.
    pub fn new(config: ClientConfig) -> Result<Self> {
        config.validate()?;

        let http_client = if let Some(http_client) = config.http_client.clone() {
            http_client
        } else {
            let mut headers = HeaderMap::new();
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Token {}", config.token))
                    .map_err(|e| Error::Config(format!("Invalid token format: {}", e)))?,
            );
            headers.insert(
                USER_AGENT,
                HeaderValue::from_str(&config.user_agent)
                    .map_err(|e| Error::Config(format!("Invalid user agent: {}", e)))?,
            );
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            headers.extend(config.extra_headers.clone());

            let builder = reqwest::Client::builder()
                .default_headers(headers)
                .timeout(config.timeout)
                .danger_accept_invalid_certs(!config.verify_ssl);
            let builder = if let Some(customize) = &config.http_client_builder {
                customize(builder)
            } else {
                builder
            };

            builder
                .build()
                .map_err(|e| Error::Config(format!("Failed to create HTTP client: {}", e)))?
        };

        Ok(Self {
            config: Arc::new(config),
            http_client,
            openapi_config: OnceLock::new(),
        })
    }

    fn openapi_config_cached(
        &self,
    ) -> &OnceLock<netbox_openapi::apis::configuration::Configuration> {
        &self.openapi_config
    }

    /// access the underlying http client
    pub fn http_client(&self) -> &reqwest::Client {
        &self.http_client
    }

    /// build a dynamic resource for arbitrary endpoints.
    pub fn resource(&self, path: impl Into<String>) -> Resource<serde_json::Value> {
        Resource::dynamic(self.clone(), path)
    }

    /// access dcim (Data Center Infrastructure Management) api endpoints
    pub fn dcim(&self) -> DcimApi {
        DcimApi::new(self.clone())
    }

    /// access circuits api endpoints
    pub fn circuits(&self) -> CircuitsApi {
        CircuitsApi::new(self.clone())
    }

    /// access core api endpoints
    pub fn core(&self) -> CoreApi {
        CoreApi::new(self.clone())
    }

    /// access extras api endpoints
    pub fn extras(&self) -> ExtrasApi {
        ExtrasApi::new(self.clone())
    }

    /// access graphql query helper
    pub fn graphql(&self) -> GraphqlApi {
        GraphqlApi::new(self.clone())
    }

    /// access ipam (IP Address Management) api endpoints
    pub fn ipam(&self) -> IpamApi {
        IpamApi::new(self.clone())
    }

    /// access plugin api endpoints
    pub fn plugins(&self) -> PluginsApi {
        PluginsApi::new(self.clone())
    }

    /// access the openapi schema endpoint
    pub fn schema(&self) -> SchemaApi {
        SchemaApi::new(self.clone())
    }

    /// access the netbox status endpoint
    pub fn status(&self) -> StatusApi {
        StatusApi::new(self.clone())
    }

    /// access tenancy api endpoints
    pub fn tenancy(&self) -> TenancyApi {
        TenancyApi::new(self.clone())
    }

    /// access users api endpoints
    pub fn users(&self) -> UsersApi {
        UsersApi::new(self.clone())
    }

    /// access virtualization api endpoints
    pub fn virtualization(&self) -> VirtualizationApi {
        VirtualizationApi::new(self.clone())
    }

    /// access vpn api endpoints
    pub fn vpn(&self) -> VpnApi {
        VpnApi::new(self.clone())
    }

    /// access wireless api endpoints
    pub fn wireless(&self) -> WirelessApi {
        WirelessApi::new(self.clone())
    }

    /// get the client configuration
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// build a configuration for the generated openapi client.
    pub fn openapi_config(&self) -> Result<netbox_openapi::apis::configuration::Configuration> {
        if let Some(config) = self.openapi_config_cached().get() {
            return Ok(config.clone());
        }

        let client = if let Some(http_client) = self.config.http_client.clone() {
            http_client
        } else {
            // no Authorization: the generated code sets it per request from `api_key`.
            let mut headers = HeaderMap::new();
            headers.insert(
                USER_AGENT,
                HeaderValue::from_str(&self.config.user_agent)
                    .map_err(|e| Error::Config(format!("Invalid user agent: {}", e)))?,
            );
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            headers.extend(self.config.extra_headers.clone());
            let builder = reqwest::Client::builder()
                .default_headers(headers)
                .timeout(self.config.timeout)
                .danger_accept_invalid_certs(!self.config.verify_ssl);
            let builder = if let Some(customize) = &self.config.http_client_builder {
                customize(builder)
            } else {
                builder
            };
            builder.build().map_err(Error::from)?
        };

        let config = netbox_openapi::apis::configuration::Configuration {
            base_path: self
                .config
                .base_url
                .as_str()
                .trim_end_matches('/')
                .to_string(),
            user_agent: Some(self.config.user_agent.clone()),
            client,
            basic_auth: None,
            oauth_access_token: None,
            bearer_access_token: None,
            api_key: Some(netbox_openapi::apis::configuration::ApiKey {
                prefix: Some("Token".to_string()),
                key: self.config.token.clone(),
            }),
        };

        let _ = self.openapi_config_cached().set(config.clone());
        Ok(config)
    }

    /// make a get request to the api
    pub(crate) async fn get<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.request_with_retries(Method::GET, path, None::<&()>)
            .await
    }

    /// make a get request with query parameters
    pub(crate) async fn get_with_params<T, Q>(&self, path: &str, query: &Q) -> Result<T>
    where
        T: DeserializeOwned,
        Q: Serialize,
    {
        self.retry_loop(Method::GET, path, false, |attempt| async move {
            #[cfg(not(feature = "tracing"))]
            let _ = attempt;
            let mut url = self.build_api_url(path)?;
            let query_string = serde_urlencoded::to_string(query)?;
            if !query_string.is_empty() {
                url.set_query(Some(&query_string));
            }
            #[cfg(feature = "tracing")]
            tracing::debug!(
                method = %Method::GET,
                path,
                attempt,
                timeout_ms = self.config.timeout.as_millis() as u64,
                verify_ssl = self.config.verify_ssl,
                "sending request"
            );
            #[cfg(feature = "tracing")]
            let started = Instant::now();
            let response = self
                .execute_request(&Method::GET, path, self.http_client.get(url))
                .await;
            match response {
                Ok(response) => {
                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        method = %Method::GET,
                        path,
                        attempt,
                        status = response.status().as_u16(),
                        duration_ms = started.elapsed().as_millis() as u64,
                        "received response"
                    );
                    self.handle_response(response).await
                }
                Err(err) => {
                    #[cfg(feature = "tracing")]
                    tracing::warn!(
                        method = %Method::GET,
                        path,
                        attempt,
                        duration_ms = started.elapsed().as_millis() as u64,
                        error = %err,
                        "request send failed"
                    );
                    Err(err)
                }
            }
        })
        .await
    }

    /// make a raw http request and return json or null for empty bodies
    pub async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value> {
        self.retry_loop(method.clone(), path, false, move |attempt| {
            #[cfg(not(feature = "tracing"))]
            let _ = attempt;
            let method = method.clone();
            async move {
                let url = self.build_api_url(path)?;
                let mut request = self.http_client.request(method.clone(), url);
                if let Some(body) = body {
                    request = request.json(body);
                }
                #[cfg(feature = "tracing")]
                tracing::debug!(
                    method = %method,
                    path,
                    attempt,
                    timeout_ms = self.config.timeout.as_millis() as u64,
                    verify_ssl = self.config.verify_ssl,
                    "sending raw request"
                );
                #[cfg(feature = "tracing")]
                let started = Instant::now();
                let result = self.execute_request(&method, path, request).await;
                #[cfg(feature = "tracing")]
                if let Err(ref err) = result {
                    tracing::warn!(
                        method = %method,
                        path,
                        attempt,
                        duration_ms = started.elapsed().as_millis() as u64,
                        error = %err,
                        "raw request send failed"
                    );
                }
                let response = result?;
                let status = response.status();
                #[cfg(feature = "tracing")]
                tracing::debug!(
                    method = %method,
                    path,
                    attempt,
                    status = status.as_u16(),
                    duration_ms = started.elapsed().as_millis() as u64,
                    "received raw response"
                );
                if status.is_success() {
                    let body_text = response.text().await.map_err(Error::from)?;
                    if body_text.trim().is_empty() {
                        Ok(Value::Null)
                    } else {
                        Ok(serde_json::from_str(&body_text)?)
                    }
                } else {
                    let body_text = response.text().await.unwrap_or_default();
                    Err(Error::from_response(status, body_text))
                }
            }
        })
        .await
    }

    /// make a post request to the api
    pub(crate) async fn post<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.request(Method::POST, path, Some(body)).await
    }

    /// make a post request and return the status, ignoring the body of the response
    pub(crate) async fn post_for_status<B>(&self, path: &str, body: &B) -> Result<StatusCode>
    where
        B: Serialize + ?Sized,
    {
        self.retry_loop(Method::POST, path, false, |_attempt| async move {
            let url = self.build_api_url(path)?;
            self.send_for_status(&Method::POST, path, self.http_client.post(url).json(body))
                .await
        })
        .await
    }

    /// make a put request to the api
    pub(crate) async fn put<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.request(Method::PUT, path, Some(body)).await
    }

    /// make a patch request to the api
    pub(crate) async fn patch<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.request(Method::PATCH, path, Some(body)).await
    }

    /// make a delete request to the api
    pub(crate) async fn delete(&self, path: &str) -> Result<()> {
        self.retry_loop(Method::DELETE, path, false, |_attempt| async move {
            let url = self.build_api_url(path)?;
            self.send_for_status(&Method::DELETE, path, self.http_client.delete(url))
                .await
        })
        .await
        .map(drop)
    }

    /// make a delete request with a json body
    pub(crate) async fn delete_with_body<B>(&self, path: &str, body: &B) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        self.retry_loop(Method::DELETE, path, false, |_attempt| async move {
            let url = self.build_api_url(path)?;
            self.send_for_status(
                &Method::DELETE,
                path,
                self.http_client.delete(url).json(body),
            )
            .await
        })
        .await
        .map(drop)
    }

    #[cfg_attr(not(feature = "tracing"), allow(unused_variables))]
    async fn send_for_status(
        &self,
        method: &Method,
        path: &str,
        request: reqwest::RequestBuilder,
    ) -> Result<StatusCode> {
        #[cfg(feature = "tracing")]
        tracing::debug!(
            method = %method,
            path,
            timeout_ms = self.config.timeout.as_millis() as u64,
            verify_ssl = self.config.verify_ssl,
            "sending request"
        );
        #[cfg(feature = "tracing")]
        let started = Instant::now();
        let result = self.execute_request(method, path, request).await;
        #[cfg(feature = "tracing")]
        if let Err(ref err) = result {
            tracing::warn!(
                method = %method,
                path,
                duration_ms = started.elapsed().as_millis() as u64,
                error = %err,
                "request send failed"
            );
        }
        let response = result?;
        #[cfg(feature = "tracing")]
        tracing::debug!(
            method = %method,
            path,
            status = response.status().as_u16(),
            duration_ms = started.elapsed().as_millis() as u64,
            "received response"
        );

        let status = response.status();
        if status.is_success() {
            Ok(status)
        } else {
            let body = response.text().await.unwrap_or_default();
            Err(Error::from_response(status, body))
        }
    }

    /// make a generic http request
    async fn request<T, B>(&self, method: Method, path: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.request_with_retries(method, path, body).await
    }

    async fn request_with_retries<T, B>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.retry_loop(method.clone(), path, false, move |attempt| {
            let method = method.clone();
            async move { self.request_once(method, path, body, attempt).await }
        })
        .await
    }

    #[cfg_attr(not(feature = "tracing"), allow(unused_variables))]
    async fn request_once<T, B>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
        attempt: u32,
    ) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let url = self.build_api_url(path)?;

        let mut request = self.http_client.request(method.clone(), url);

        if let Some(body) = body {
            request = request.json(body);
        }

        #[cfg(feature = "tracing")]
        tracing::debug!(
            method = %method,
            path,
            attempt,
            timeout_ms = self.config.timeout.as_millis() as u64,
            verify_ssl = self.config.verify_ssl,
            "sending request"
        );
        #[cfg(feature = "tracing")]
        let started = Instant::now();
        let result = self.execute_request(&method, path, request).await;
        #[cfg(feature = "tracing")]
        if let Err(ref err) = result {
            tracing::warn!(
                method = %method,
                path,
                attempt,
                duration_ms = started.elapsed().as_millis() as u64,
                error = %err,
                "request send failed"
            );
        }
        let response = result?;
        #[cfg(feature = "tracing")]
        tracing::debug!(
            method = %method,
            path,
            attempt,
            status = response.status().as_u16(),
            duration_ms = started.elapsed().as_millis() as u64,
            "received response"
        );
        self.handle_response(response).await
    }

    #[cfg_attr(not(feature = "tracing"), allow(unused_variables))]
    pub(crate) async fn retry_loop<T, F, Fut>(
        &self,
        method: Method,
        path: &str,
        idempotent: bool,
        mut operation: F,
    ) -> Result<T>
    where
        F: FnMut(u32) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let mut attempts = 0;
        loop {
            let result = operation(attempts).await;
            match result {
                Ok(value) => return Ok(value),
                Err(err) => {
                    #[cfg(feature = "tracing")]
                    Self::trace_error(&method, path, attempts, &err);

                    let should_retry = Self::should_retry(
                        &err,
                        &method,
                        attempts,
                        self.config.max_retries,
                        idempotent,
                    );
                    if !should_retry {
                        #[cfg(feature = "tracing")]
                        tracing::debug!(
                            method = %method,
                            path,
                            attempt = attempts,
                            max_retries = self.config.max_retries,
                            "retry skipped"
                        );
                        return Err(err);
                    }
                    attempts += 1;
                    let delay = Self::retry_delay(attempts);
                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        method = %method,
                        path,
                        attempt = attempts,
                        backoff_ms = delay.as_millis() as u64,
                        "retrying request after backoff"
                    );
                    sleep(delay).await;
                }
            }
        }
    }

    fn should_retry(
        err: &Error,
        method: &Method,
        attempts: u32,
        max_retries: u32,
        idempotent: bool,
    ) -> bool {
        if attempts >= max_retries {
            return false;
        }
        if !idempotent && method != Method::GET && method != Method::DELETE {
            return false;
        }
        match err {
            Error::Http(inner) => inner.is_timeout() || inner.is_connect(),
            Error::ApiError { status, .. } => *status == 429 || *status >= 500,
            _ => false,
        }
    }

    fn build_api_url(&self, path: &str) -> Result<url::Url> {
        #[cfg(feature = "tracing")]
        tracing::trace!(path, "building request url");
        let result = self.config.build_url(path);
        #[cfg(feature = "tracing")]
        match &result {
            Ok(url) => tracing::trace!(path, url = %url, "built request url"),
            Err(err) => tracing::warn!(path, error = %err, "failed to build request url"),
        }
        result
    }

    fn apply_request_hooks(
        &self,
        method: &Method,
        path: &str,
        request: &mut reqwest::Request,
    ) -> Result<()> {
        if let Some(hooks) = &self.config.http_hooks {
            hooks.on_request(method, path, request)?;
        }
        Ok(())
    }

    fn emit_response_hooks(
        &self,
        method: &Method,
        path: &str,
        status: StatusCode,
        duration: Duration,
    ) {
        if let Some(hooks) = &self.config.http_hooks {
            hooks.on_response(method, path, status, duration);
        }
    }

    fn emit_error_hooks(&self, method: &Method, path: &str, error: &Error, duration: Duration) {
        if let Some(hooks) = &self.config.http_hooks {
            hooks.on_error(method, path, error, duration);
        }
    }

    pub(crate) async fn execute_request(
        &self,
        method: &Method,
        path: &str,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response> {
        let mut request = request.build().map_err(Error::from)?;
        self.apply_request_hooks(method, path, &mut request)?;

        let started = Instant::now();
        let response = self.http_client.execute(request).await;
        let duration = started.elapsed();

        match response {
            Ok(response) => {
                self.emit_response_hooks(method, path, response.status(), duration);
                Ok(response)
            }
            Err(err) => {
                let err = Error::from(err);
                self.emit_error_hooks(method, path, &err, duration);
                Err(err)
            }
        }
    }

    #[cfg(feature = "tracing")]
    fn trace_error(method: &Method, path: &str, attempt: u32, err: &Error) {
        match err {
            Error::ApiError {
                status, message, ..
            } => tracing::warn!(
                method = %method,
                path,
                attempt,
                status = *status,
                message,
                "request failed with api error"
            ),
            Error::Http(inner) => tracing::warn!(
                method = %method,
                path,
                attempt,
                timeout = inner.is_timeout(),
                connect = inner.is_connect(),
                error = %inner,
                "request failed with transport error"
            ),
            other => tracing::warn!(
                method = %method,
                path,
                attempt,
                error = %other,
                "request failed"
            ),
        }
    }

    fn retry_delay(attempt: u32) -> Duration {
        if attempt == 0 {
            return Duration::from_millis(0);
        }

        let exp = attempt.saturating_sub(1);
        let backoff_ms = 200u64.saturating_mul(2u64.saturating_pow(exp));
        let jitter = (backoff_ms / 4).min(500);
        let offset = if jitter == 0 {
            0
        } else {
            Self::jitter_seed(attempt) % (jitter + 1)
        };
        let delay = Duration::from_millis(backoff_ms.saturating_add(offset));
        delay.min(RETRY_MAX_BACKOFF)
    }

    fn jitter_seed(attempt: u32) -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos() as u64;
        nanos.wrapping_mul(31).wrapping_add(attempt as u64)
    }

    /// handle http response and deserialize or return error
    async fn handle_response<T>(&self, response: reqwest::Response) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let status = response.status();

        if status.is_success() {
            response.json().await.map_err(Error::from)
        } else {
            let body = response.text().await.unwrap_or_default();
            Err(Error::from_response(status, body))
        }
    }
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.config.base_url)
            .field("timeout", &self.config.timeout)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HttpHooks;
    use crate::test_support::mock_client;
    use httpmock::prelude::*;
    // httpmock 0.8's prelude also exports `Method`; disambiguate to reqwest's
    // (what `should_retry` and the client API take).
    use reqwest::Method;
    use reqwest::header::{HeaderName, HeaderValue};
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_client_invalid_config() {
        let config = ClientConfig::new("https://netbox.example.com", "");
        let client = Client::new(config);
        assert!(matches!(client, Err(Error::Config(_))));
    }

    #[test]
    fn test_client_debug() {
        let config = ClientConfig::new("https://netbox.example.com", "test-token");
        let client = Client::new(config).unwrap();
        let debug_str = format!("{:?}", client);
        assert!(debug_str.contains("netbox.example.com"));
        assert!(!debug_str.contains("test-token"));
    }

    #[test]
    fn test_openapi_config() {
        let config = ClientConfig::new("https://netbox.example.com", "test-token");
        let client = Client::new(config).unwrap();
        let openapi_config = client.openapi_config().unwrap();
        assert_eq!(openapi_config.base_path, "https://netbox.example.com");
        let api_key = openapi_config.api_key.expect("api key should be set");
        assert_eq!(api_key.prefix.as_deref(), Some("Token"));
        assert_eq!(api_key.key, "test-token");
    }

    #[test]
    fn test_should_retry() {
        // (status, method, attempts, max_retries, idempotent, expected)
        for (status, method, attempts, max, idempotent, expected) in [
            (500, Method::GET, 0, 3, false, true),
            (500, Method::DELETE, 0, 3, false, true),
            (500, Method::POST, 0, 3, false, false),
            (500, Method::GET, 3, 3, false, false),
            (500, Method::DELETE, 3, 3, false, false),
            (500, Method::POST, 0, 3, true, true),
            (500, Method::POST, 3, 3, true, false),
            (429, Method::GET, 0, 1, false, true),
            (500, Method::GET, 0, 1, false, true),
            (404, Method::GET, 0, 1, false, false),
        ] {
            let err = Error::ApiError {
                status,
                message: String::new(),
                body: String::new(),
            };
            assert_eq!(
                Client::should_retry(&err, &method, attempts, max, idempotent),
                expected,
                "status {status} {method} attempts {attempts}/{max} idempotent {idempotent}"
            );
        }
    }

    #[test]
    fn test_retry_delay_backoff() {
        assert_eq!(Client::retry_delay(0), Duration::from_millis(0));
        let delay1 = Client::retry_delay(1).as_millis();
        let delay2 = Client::retry_delay(2).as_millis();
        let delay3 = Client::retry_delay(3).as_millis();
        assert!((200..=700).contains(&delay1));
        assert!((400..=900).contains(&delay2));
        assert!((800..=1300).contains(&delay3));
    }

    #[test]
    fn test_retry_delay_capped_at_max() {
        for attempt in [9, 15, 30] {
            let delay = Client::retry_delay(attempt);
            assert_eq!(
                delay, RETRY_MAX_BACKOFF,
                "attempt {attempt} delay {delay:?} should hit cap {RETRY_MAX_BACKOFF:?}"
            );
        }
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn request_raw_returns_json() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/status/");
            then.status(200).json_body(json!({ "ready": true }));
        });

        let config = ClientConfig::new(server.base_url(), "test-token");
        let client = Client::new(config).unwrap();
        let value = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap();
        assert_eq!(value, json!({ "ready": true }));
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn request_raw_returns_null_on_empty_body() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(DELETE).path("/api/test/");
            then.status(204);
        });

        let config = ClientConfig::new(server.base_url(), "test-token");
        let client = Client::new(config).unwrap();
        let value = client
            .request_raw(Method::DELETE, "test/", None)
            .await
            .unwrap();
        assert_eq!(value, Value::Null);
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn request_raw_includes_extra_headers() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/status/")
                .header("x-custom", "value");
            then.status(200).json_body(json!({ "ready": true }));
        });

        let config = ClientConfig::new(server.base_url(), "test-token").with_header(
            HeaderName::from_static("x-custom"),
            HeaderValue::from_static("value"),
        );
        let client = Client::new(config).unwrap();
        let value = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap();
        assert_eq!(value, json!({ "ready": true }));
        mock.assert();
    }

    struct AddHeaderHook;

    impl HttpHooks for AddHeaderHook {
        fn on_request(
            &self,
            _method: &Method,
            _path: &str,
            request: &mut reqwest::Request,
        ) -> Result<()> {
            request.headers_mut().insert(
                HeaderName::from_static("x-hook"),
                HeaderValue::from_static("enabled"),
            );
            Ok(())
        }
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn request_hooks_can_modify_request() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/status/")
                .header("x-hook", "enabled");
            then.status(200).json_body(json!({ "ready": true }));
        });

        let config =
            ClientConfig::new(server.base_url(), "test-token").with_http_hooks(AddHeaderHook);
        let client = Client::new(config).unwrap();
        let value = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap();
        assert_eq!(value, json!({ "ready": true }));
        mock.assert();
    }

    struct ResponseCaptureHook {
        statuses: Arc<Mutex<Vec<u16>>>,
    }

    impl HttpHooks for ResponseCaptureHook {
        fn on_response(
            &self,
            _method: &Method,
            _path: &str,
            status: StatusCode,
            _duration: Duration,
        ) {
            self.statuses.lock().unwrap().push(status.as_u16());
        }
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn request_hooks_receive_responses() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/status/");
            then.status(200).json_body(json!({ "ready": true }));
        });

        let statuses = Arc::new(Mutex::new(Vec::new()));
        let hook = ResponseCaptureHook {
            statuses: statuses.clone(),
        };
        let config = ClientConfig::new(server.base_url(), "test-token").with_http_hooks(hook);
        let client = Client::new(config).unwrap();
        let _ = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap();

        let captured = statuses.lock().unwrap().clone();
        assert_eq!(captured, vec![200]);
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn prebuilt_http_client_is_used() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/status/")
                .header("x-prebuilt", "yes");
            then.status(200).json_body(json!({ "ready": true }));
        });

        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("x-prebuilt"),
            HeaderValue::from_static("yes"),
        );
        let prebuilt = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        let config = ClientConfig::new(server.base_url(), "test-token").with_http_client(prebuilt);
        let client = Client::new(config).unwrap();
        let value = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap();
        assert_eq!(value, json!({ "ready": true }));
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn delete_returns_ok_on_204() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(DELETE).path("/api/items/1/");
            then.status(204);
        });

        let config = ClientConfig::new(server.base_url(), "test-token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        client.delete("items/1/").await.unwrap();
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn delete_with_body_sends_json() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/items/")
                .json_body(json!([{"id": 1}, {"id": 2}]));
            then.status(204);
        });

        let config = ClientConfig::new(server.base_url(), "test-token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        client
            .delete_with_body("items/", &json!([{"id": 1}, {"id": 2}]))
            .await
            .unwrap();
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn delete_returns_error_on_404() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(DELETE).path("/api/items/999/");
            then.status(404).body("not found");
        });

        let config = ClientConfig::new(server.base_url(), "test-token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let err = client.delete("items/999/").await.unwrap_err();
        assert!(matches!(err, Error::ApiError { status: 404, .. }));
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn delete_retries_on_503() {
        let server = MockServer::start();

        let fail = server.mock(|when, then| {
            when.method(DELETE).path("/api/items/1/");
            then.status(503).body("service unavailable");
        });

        let config = ClientConfig::new(server.base_url(), "test-token").with_max_retries(2);
        let client = Client::new(config).unwrap();
        let err = client.delete("items/1/").await.unwrap_err();
        assert!(matches!(err, Error::ApiError { status: 503, .. }));
        // initial attempt + 2 retries = 3 total
        fail.assert_calls(3);
    }

    struct ErrorCaptureHook {
        errors: Arc<Mutex<Vec<String>>>,
    }

    impl HttpHooks for ErrorCaptureHook {
        fn on_error(&self, _method: &Method, _path: &str, error: &Error, _duration: Duration) {
            self.errors.lock().unwrap().push(error.to_string());
        }
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn error_hook_is_called_on_transport_failure() {
        let errors = Arc::new(Mutex::new(Vec::new()));
        let hook = ErrorCaptureHook {
            errors: errors.clone(),
        };
        let config = ClientConfig::new("http://127.0.0.1:1", "test-token")
            .with_max_retries(0)
            .with_timeout(Duration::from_millis(500))
            .with_http_hooks(hook);
        let client = Client::new(config).unwrap();
        let err = client
            .request_raw(Method::GET, "status/", None)
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Http(_)));

        let captured = errors.lock().unwrap().clone();
        assert_eq!(captured, vec![err.to_string()]);
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn openapi_http_client_sends_default_headers() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/test/")
                .header(
                    "user-agent",
                    format!("netbox-rs/{} (Rust)", env!("CARGO_PKG_VERSION")),
                )
                .header("content-type", "application/json");
            then.status(200).json_body(json!({ "ok": true }));
        });

        let openapi_config = mock_client(&server).openapi_config().unwrap();
        let url = format!("{}/api/test/", server.base_url());
        let resp = openapi_config.client.get(&url).send().await.unwrap();
        assert_eq!(resp.status(), 200);
        mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn openapi_http_client_omits_auth_from_defaults() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/test/")
                .header_missing("authorization");
            then.status(200).json_body(json!({ "ok": true }));
        });

        let openapi_config = mock_client(&server).openapi_config().unwrap();
        let url = format!("{}/api/test/", server.base_url());
        let resp = openapi_config.client.get(&url).send().await.unwrap();
        assert_eq!(resp.status(), 200);
        mock.assert();

        let api_key = openapi_config.api_key.expect("api key should be set");
        assert_eq!(api_key.prefix.as_deref(), Some("Token"));
        assert_eq!(api_key.key, "test-token");
    }
}
