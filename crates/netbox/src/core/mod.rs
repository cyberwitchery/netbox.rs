//! core endpoints for background tasks, data sources, and system metadata.
//!
//! includes task management (enqueue, stop, requeue, delete) and data source sync.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let changes = client.core().object_changes().list(None).await?;
//! println!("{}", changes.count);
//! # Ok(())
//! # }
//! ```
//!
//! task management:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // enqueue a background task
//! client.core().enqueue_task("task-id").await?;
//!
//! // sync a data source
//! client.core().sync_data_source(7).await?;
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;
use serde_json::Value;
use std::collections::HashMap;

/// background queue summary model.
pub type BackgroundQueue = HashMap<String, Value>;
/// background worker summary model.
pub type BackgroundWorker = HashMap<String, Value>;

resources! {
    CoreApi(models) {
        background_tasks: BackgroundTasksApi = "core/background-tasks/", "background tasks", BackgroundTask "background task";
        data_files: DataFilesApi = "core/data-files/", "data files", DataFile "data file";
        data_sources: DataSourcesApi = "core/data-sources/", "data sources", DataSource "data source";
        jobs: JobsApi = "core/jobs/", "jobs", Job "job";
        object_changes: ObjectChangesApi = "core/object-changes/", "object changes", ObjectChange "object change";
        object_types: ObjectTypesApi = "core/object-types/", "object types", ObjectType "object type";
    }
}

/// api for core endpoints.
#[derive(Clone)]
pub struct CoreApi {
    client: Client,
}

impl CoreApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// fetch the background queues summary.
    pub async fn list_background_queues(&self) -> Result<BackgroundQueue> {
        self.client.get("core/background-queues/").await
    }

    /// fetch a background queue summary by name.
    pub async fn get_background_queue(&self, name: &str) -> Result<BackgroundQueue> {
        self.client
            .get(&format!("core/background-queues/{}/", name))
            .await
    }

    /// fetch the background workers summary.
    pub async fn list_background_workers(&self) -> Result<BackgroundWorker> {
        self.client.get("core/background-workers/").await
    }

    /// fetch a background worker summary by name.
    pub async fn get_background_worker(&self, name: &str) -> Result<BackgroundWorker> {
        self.client
            .get(&format!("core/background-workers/{}/", name))
            .await
    }

    /// enqueue a background task.
    pub async fn enqueue_task(&self, id: &str) -> Result<BackgroundTask> {
        self.client
            .post(&format!("core/background-tasks/{}/enqueue/", id), &())
            .await
    }

    /// stop a background task.
    pub async fn stop_task(&self, id: &str) -> Result<BackgroundTask> {
        self.client
            .post(&format!("core/background-tasks/{}/stop/", id), &())
            .await
    }

    /// requeue a background task.
    pub async fn requeue_task(&self, id: &str) -> Result<BackgroundTask> {
        self.client
            .post(&format!("core/background-tasks/{}/requeue/", id), &())
            .await
    }

    /// delete a background task.
    pub async fn delete_task(&self, id: &str) -> Result<BackgroundTask> {
        self.client
            .post(&format!("core/background-tasks/{}/delete/", id), &())
            .await
    }

    /// sync a data source.
    pub async fn sync_data_source(&self, id: i64) -> Result<DataSource> {
        self.client
            .post(&format!("core/data-sources/{}/sync/", id), &())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_path, mock_client, test_client};
    use httpmock::prelude::*;
    use serde_json::json;

    #[test]
    fn core_accessors_return_expected_paths() {
        let api = CoreApi::new(test_client());

        assert_path(api.background_tasks(), "core/background-tasks/");
        assert_path(api.data_files(), "core/data-files/");
        assert_path(api.data_sources(), "core/data-sources/");
        assert_path(api.jobs(), "core/jobs/");
        assert_path(api.object_changes(), "core/object-changes/");
        assert_path(api.object_types(), "core/object-types/");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn queued_background_task_round_trips() {
        let tasks = json!([{
            "id": "1a399842-8fb3-4c73-ad81-dc9c77f9179f",
            "url": "http://localhost:8000/api/core/background-tasks/1a399842-8fb3-4c73-ad81-dc9c77f9179f/",
            "description": "handle(job=<Job: Render config context>)",
            "origin": "default",
            "func_name": "handle",
            "args": [],
            "kwargs": {"job": "Render config context"},
            "result": null,
            "timeout": 300,
            "result_ttl": null,
            "created_at": "2026-12-28T21:26:29.511198Z",
            "enqueued_at": "2026-12-28T21:26:29.511731Z",
            "started_at": null,
            "ended_at": null,
            "worker_name": null,
            "position": 0,
            "status": "queued",
            "meta": {},
            "last_heartbeat": null,
            "is_finished": false,
            "is_queued": true,
            "is_failed": false,
            "is_started": false,
            "is_deferred": false,
            "is_canceled": false,
            "is_scheduled": false,
            "is_stopped": false,
        }]);
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/core/background-tasks/");
            then.status(200)
                .json_body(json!({"count": 1, "next": null, "previous": null, "results": tasks}));
        });

        let page = mock_client(&server)
            .core()
            .background_tasks()
            .list(None)
            .await
            .unwrap();
        assert_eq!(page.results[0].timeout, Some(300));
        assert_eq!(page.results[0].started_at, None);
        assert_eq!(serde_json::to_value(&page.results).unwrap(), tasks);
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn task_actions_use_expected_paths() {
        let server = MockServer::start();
        let client = mock_client(&server);

        let enqueue_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/core/background-tasks/abc123/enqueue/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.core().enqueue_task("abc123").await;
        enqueue_mock.assert();

        let stop_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/core/background-tasks/task-id/stop/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.core().stop_task("task-id").await;
        stop_mock.assert();

        let requeue_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/core/background-tasks/xyz/requeue/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.core().requeue_task("xyz").await;
        requeue_mock.assert();

        let delete_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/core/background-tasks/del-me/delete/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.core().delete_task("del-me").await;
        delete_mock.assert();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn sync_data_source_uses_expected_path() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST).path("/api/core/data-sources/7/sync/");
            then.status(200).json_body(json!({}));
        });

        let client = mock_client(&server);
        let _ = client.core().sync_data_source(7).await;
        mock.assert();
    }
}
