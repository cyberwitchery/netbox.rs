//! generic api resource wrapper for standard netbox crud endpoints.

use crate::Client;
use crate::error::Result;
use crate::pagination::{Page, Paginator};
use crate::query::QueryBuilder;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::borrow::Cow;

/// generic resource wrapper for list/get/create/update/patch/delete operations.
#[derive(Clone)]
pub struct Resource<T> {
    client: Client,
    path: Cow<'static, str>,
    _marker: std::marker::PhantomData<T>,
}

/// bulk update wrapper that includes an id with the update payload.
#[derive(Debug, Clone, Serialize)]
pub struct BulkUpdate<T> {
    /// resource id.
    pub id: i64,
    /// update payload to serialize alongside the id.
    #[serde(flatten)]
    pub data: T,
}

impl<T> BulkUpdate<T> {
    /// create a new bulk update entry.
    pub fn new(id: i64, data: T) -> Self {
        Self { id, data }
    }
}

/// bulk delete wrapper that includes the id to delete.
#[derive(Debug, Clone, Serialize)]
pub struct BulkDelete {
    /// resource id.
    pub id: i64,
}

impl BulkDelete {
    /// create a new bulk delete entry.
    pub fn new(id: i64) -> Self {
        Self { id }
    }
}

impl<T> Resource<T>
where
    T: DeserializeOwned,
{
    pub(crate) fn new(client: Client, path: impl Into<Cow<'static, str>>) -> Self {
        Self {
            client,
            path: path.into(),
            _marker: std::marker::PhantomData,
        }
    }

    /// create a resource with a dynamic path.
    pub fn dynamic(client: Client, path: impl Into<String>) -> Self {
        Self {
            client,
            path: Cow::Owned(path.into()),
            _marker: std::marker::PhantomData,
        }
    }

    /// list all resources for this endpoint.
    pub async fn list(&self, query: Option<QueryBuilder>) -> Result<Page<T>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(self.path.as_ref(), &query)
            .await
    }

    /// get a paginator for iterating through all resources.
    pub fn paginate(&self, query: Option<QueryBuilder>) -> Result<Paginator<T>> {
        let path = if let Some(q) = query {
            let query_string = serde_urlencoded::to_string(&q)?;
            if query_string.is_empty() {
                self.path.to_string()
            } else {
                format!("{}?{}", self.path.as_ref(), query_string)
            }
        } else {
            self.path.to_string()
        };
        Ok(Paginator::new(self.client.clone(), path))
    }

    /// get a resource by id.
    pub async fn get(&self, id: i64) -> Result<T> {
        self.client
            .get(&format!("{}{}/", self.path.as_ref(), id))
            .await
    }

    /// create a resource.
    pub async fn create<B>(&self, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client.post(self.path.as_ref(), body).await
    }

    /// create resources in bulk.
    pub async fn bulk_create<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.post(self.path.as_ref(), body).await
    }

    /// update a resource (full update).
    pub async fn update<B>(&self, id: i64, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client
            .put(&format!("{}{}/", self.path.as_ref(), id), body)
            .await
    }

    /// update resources in bulk (full update).
    pub async fn bulk_update<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.put(self.path.as_ref(), body).await
    }

    /// partially update a resource.
    pub async fn patch<B>(&self, id: i64, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client
            .patch(&format!("{}{}/", self.path.as_ref(), id), body)
            .await
    }

    /// partially update resources in bulk.
    pub async fn bulk_patch<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.patch(self.path.as_ref(), body).await
    }

    /// delete a resource.
    pub async fn delete(&self, id: i64) -> Result<()> {
        self.client
            .delete(&format!("{}{}/", self.path.as_ref(), id))
            .await
    }

    /// delete resources in bulk.
    pub async fn bulk_delete<B>(&self, body: &[B]) -> Result<()>
    where
        B: Serialize,
    {
        self.client.delete_with_body(self.path.as_ref(), body).await
    }
}

/// `Api(module) { accessor: Alias = "path", "nouns", Model ["model noun"]; }` generates each
/// `Alias` of `Resource<crate::module::Model>`, its accessor on `Api` and, given a model noun, a `Model` alias.
macro_rules! resources {
    ($api:ident($models:ident) {
        $($accessor:ident: $alias:ident = $path:literal, $noun:literal, $model:ident $($model_noun:literal)?;)*
    }) => {
        $($(
            #[doc = concat!($model_noun, " model.")]
            pub type $model = $crate::$models::$model;
        )?)*

        $(
            #[doc = concat!("resource for ", $noun, ".")]
            pub type $alias = $crate::resource::Resource<$crate::$models::$model>;
        )*

        impl $api {
            /// paths of the resource accessors, in declaration order, relative to `/api/`.
            pub const RESOURCE_PATHS: &'static [&'static str] = &[$($path),*];

            #[cfg(test)]
            pub(crate) const RESOURCE_MODELS: &'static [(&'static str, &'static str)] =
                &[$(($path, stringify!($model))),*];

            $(
                #[doc = concat!("returns the ", $noun, " resource.")]
                pub fn $accessor(&self) -> $alias {
                    $crate::resource::Resource::new(self.client.clone(), $path)
                }
            )*
        }
    };
}
pub(crate) use resources;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientConfig;
    use crate::test_support::test_client;
    use httpmock::Method::GET;
    use httpmock::{Method::DELETE, Method::PATCH, Method::POST, Method::PUT, MockServer};
    use std::collections::BTreeSet;
    use std::path::Path;

    #[cfg_attr(miri, ignore)]
    #[test]
    fn every_list_in_the_schema_has_a_resource_of_its_model() {
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        // the published crate comes without the schema
        if !scripts.is_dir() {
            return;
        }
        let schema = std::fs::read(scripts.join("openapi-schema.json")).unwrap();
        let schema: serde_json::Value = serde_json::from_slice(&schema).unwrap();
        let lists: BTreeSet<_> = schema["paths"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(path, _)| !path.contains('{'))
            .filter_map(|(path, item)| {
                let content = &item["get"]["responses"]["200"]["content"];
                let model = content["application/json"]["schema"]["$ref"]
                    .as_str()?
                    .strip_prefix("#/components/schemas/Paginated")?
                    .strip_suffix("List")?;
                Some((path.strip_prefix("/api/")?, model.to_lowercase()))
            })
            .collect();
        assert!(!lists.is_empty());
        let resources: BTreeSet<_> = [
            crate::circuits::CircuitsApi::RESOURCE_MODELS,
            crate::core::CoreApi::RESOURCE_MODELS,
            crate::dcim::DcimApi::RESOURCE_MODELS,
            crate::extras::ExtrasApi::RESOURCE_MODELS,
            crate::ipam::IpamApi::RESOURCE_MODELS,
            crate::plugins::PluginsApi::RESOURCE_MODELS,
            crate::tenancy::TenancyApi::RESOURCE_MODELS,
            crate::users::UsersApi::RESOURCE_MODELS,
            crate::virtualization::VirtualizationApi::RESOURCE_MODELS,
            crate::vpn::VpnApi::RESOURCE_MODELS,
            crate::wireless::WirelessApi::RESOURCE_MODELS,
        ]
        .concat()
        .into_iter()
        .map(|(path, model)| (path, model.to_lowercase()))
        .collect();

        let missing: Vec<_> = lists.difference(&resources).collect();
        assert!(
            missing.is_empty(),
            "lists without a resource of their model: {missing:#?}"
        );
    }

    #[test]
    fn paginate_without_query_uses_base_path() {
        let resource: Resource<serde_json::Value> = Resource::new(test_client(), "dcim/devices/");
        let paginator = resource.paginate(None).unwrap();
        assert_eq!(paginator.next_url(), Some("dcim/devices/"));
    }

    #[test]
    fn dynamic_resource_accepts_owned_paths() {
        let resource: Resource<serde_json::Value> =
            Resource::dynamic(test_client(), "dcim/devices/".to_string());
        let paginator = resource.paginate(None).unwrap();
        assert_eq!(paginator.next_url(), Some("dcim/devices/"));
    }

    #[test]
    fn paginate_with_query_encodes_path() {
        let resource: Resource<serde_json::Value> = Resource::new(test_client(), "dcim/devices/");
        let query = QueryBuilder::new().filter("status", "active").limit(10);
        let paginator = resource.paginate(Some(query)).unwrap();
        let actual = paginator.next_url().expect("expected paginator url");
        let (actual_path, actual_query) = actual.split_once('?').unwrap_or((actual, ""));
        assert_eq!(actual_path, "dcim/devices/");

        let mut actual_pairs: Vec<(String, String)> =
            url::form_urlencoded::parse(actual_query.as_bytes())
                .into_owned()
                .collect();
        actual_pairs.sort();
        assert_eq!(
            actual_pairs,
            vec![
                ("limit".to_string(), "10".to_string()),
                ("status".to_string(), "active".to_string()),
            ]
        );
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn resource_crud_calls_expected_paths() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let list_response = serde_json::json!({
            "count": 1,
            "next": null,
            "previous": null,
            "results": [{"id": 1}]
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/");
            then.status(200).json_body(list_response.clone());
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/1/");
            then.status(200).json_body(serde_json::json!({"id": 1}));
        });

        server.mock(|when, then| {
            when.method(POST).path("/api/dcim/devices/");
            then.status(201).json_body(serde_json::json!({"id": 2}));
        });

        server.mock(|when, then| {
            when.method(PUT).path("/api/dcim/devices/1/");
            then.status(200)
                .json_body(serde_json::json!({"id": 1, "updated": true}));
        });

        server.mock(|when, then| {
            when.method(PATCH).path("/api/dcim/devices/1/");
            then.status(200)
                .json_body(serde_json::json!({"id": 1, "patched": true}));
        });

        server.mock(|when, then| {
            when.method(DELETE).path("/api/dcim/devices/1/");
            then.status(204);
        });

        let page = resource.list(None).await.unwrap();
        assert_eq!(page.count, 1);
        let id = page.results[0]["id"].as_i64().unwrap();
        assert_eq!(id, 1);

        let item = resource.get(id).await.unwrap();
        assert_eq!(item["id"], 1);

        let created = resource
            .create(&serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(created["id"], 2);

        let updated = resource
            .update(id, &serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(updated["updated"], true);

        let patched = resource
            .patch(id, &serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(patched["patched"], true);

        resource.delete(id).await.unwrap();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn resource_bulk_calls_expected_paths() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let bulk_response = serde_json::json!([{"id": 1}, {"id": 2}]);

        server.mock(|when, then| {
            when.method(POST)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"name": "a"}, {"name": "b"}]));
            then.status(201).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(PUT)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"id": 1}, {"id": 2}]));
            then.status(200).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(PATCH)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"id": 1}, {"id": 2}]));
            then.status(200).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"id": 1}, {"id": 2}]));
            then.status(204);
        });

        let created = resource
            .bulk_create(&[
                serde_json::json!({"name": "a"}),
                serde_json::json!({"name": "b"}),
            ])
            .await
            .unwrap();
        assert_eq!(created.len(), 2);

        let updated = resource
            .bulk_update(&[serde_json::json!({"id": 1}), serde_json::json!({"id": 2})])
            .await
            .unwrap();
        assert_eq!(updated.len(), 2);

        let patched = resource
            .bulk_patch(&[serde_json::json!({"id": 1}), serde_json::json!({"id": 2})])
            .await
            .unwrap();
        assert_eq!(patched.len(), 2);

        let deleted = resource
            .bulk_delete(&[serde_json::json!({"id": 1}), serde_json::json!({"id": 2})])
            .await;
        assert!(deleted.is_ok());
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn list_with_query_encodes_parameters() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let list_response = serde_json::json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/devices/")
                .query_param("limit", "5");
            then.status(200).json_body(list_response);
        });

        let query = QueryBuilder::new().limit(5);
        let page = resource.list(Some(query)).await.unwrap();
        assert_eq!(page.count, 0);
        mock.assert();
    }
}
