//! extras endpoints for tags, webhooks, scripts, and custom fields.
//!
//! includes sync operations for config contexts and templates, plus template rendering.
//!
//! basic usage:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! let tags = client.extras().tags().list(None).await?;
//! println!("{}", tags.count);
//! # Ok(())
//! # }
//! ```
//!
//! sync and render:
//! ```no_run
//! # use netbox::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://netbox.example.com", "token"))?;
//! // sync a config template from its data source
//! client.extras().sync_config_template(5).await?;
//!
//! // render a config template
//! let output = client.extras().render_config_template(5).await?;
//! println!("{output}");
//! # Ok(())
//! # }
//! ```

use crate::error::Result;
use crate::resource::resources;
use crate::{Client, Page, QueryBuilder};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// one choice of a custom field choice set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomFieldChoice {
    /// the value stored in the custom field.
    pub id: String,
    /// the label shown for it.
    pub display: String,
}

/// dashboard model.
pub type Dashboard = crate::models::Dashboard;
/// dashboard request model.
pub type DashboardRequest = crate::models::DashboardRequest;
/// patched dashboard request model.
pub type PatchedDashboardRequest = crate::models::PatchedDashboardRequest;

resources! {
    ExtrasApi(models) {
        bookmarks: BookmarksApi = "extras/bookmarks/", "bookmarks", Bookmark "bookmark";
        config_context_profiles: ConfigContextProfilesApi = "extras/config-context-profiles/", "config context profiles", ConfigContextProfile "config context profile";
        config_contexts: ConfigContextsApi = "extras/config-contexts/", "config contexts", ConfigContext "config context";
        config_templates: ConfigTemplatesApi = "extras/config-templates/", "config templates", ConfigTemplate "config template";
        custom_field_choice_sets: CustomFieldChoiceSetsApi = "extras/custom-field-choice-sets/", "custom field choice sets", CustomFieldChoiceSet "custom field choice set";
        custom_fields: CustomFieldsApi = "extras/custom-fields/", "custom fields", CustomField "custom field";
        custom_links: CustomLinksApi = "extras/custom-links/", "custom links", CustomLink "custom link";
        event_rules: EventRulesApi = "extras/event-rules/", "event rules", EventRule "event rule";
        export_templates: ExportTemplatesApi = "extras/export-templates/", "export templates", ExportTemplate "export template";
        image_attachments: ImageAttachmentsApi = "extras/image-attachments/", "image attachments", ImageAttachment "image attachment";
        journal_entries: JournalEntriesApi = "extras/journal-entries/", "journal entries", JournalEntry "journal entry";
        notification_groups: NotificationGroupsApi = "extras/notification-groups/", "notification groups", NotificationGroup "notification group";
        notifications: NotificationsApi = "extras/notifications/", "notifications", Notification "notification";
        object_types: ObjectTypesApi = "extras/object-types/", "object types", ObjectType "object type";
        saved_filters: SavedFiltersApi = "extras/saved-filters/", "saved filters", SavedFilter "saved filter";
        scripts: ScriptsApi = "extras/scripts/", "scripts", Script "script";
        subscriptions: SubscriptionsApi = "extras/subscriptions/", "subscriptions", Subscription "subscription";
        table_configs: TableConfigsApi = "extras/table-configs/", "table configs", TableConfig "table config";
        tagged_objects: TaggedObjectsApi = "extras/tagged-objects/", "tagged objects", TaggedItem "tagged item";
        tags: TagsApi = "extras/tags/", "tags", Tag "tag";
        webhooks: WebhooksApi = "extras/webhooks/", "webhooks", Webhook "webhook";
    }
}

/// api for extras endpoints.
#[derive(Clone)]
pub struct ExtrasApi {
    client: Client,
}

impl ExtrasApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// fetch the current dashboard configuration.
    pub async fn get_dashboard(&self) -> Result<Dashboard> {
        self.client.get("extras/dashboard/").await
    }

    /// update the dashboard configuration (full update).
    pub async fn update_dashboard(&self, body: &DashboardRequest) -> Result<Dashboard> {
        self.client.put("extras/dashboard/", body).await
    }

    /// update the dashboard configuration (partial update).
    pub async fn patch_dashboard(&self, body: &PatchedDashboardRequest) -> Result<Dashboard> {
        self.client.patch("extras/dashboard/", body).await
    }

    /// delete the current dashboard configuration.
    pub async fn delete_dashboard(&self) -> Result<()> {
        self.client.delete("extras/dashboard/").await
    }

    /// sync a config context from its data source.
    pub async fn sync_config_context(&self, id: i64) -> Result<ConfigContext> {
        self.client
            .post(&format!("extras/config-contexts/{}/sync/", id), &())
            .await
    }

    /// sync a config context profile from its data source.
    pub async fn sync_config_context_profile(&self, id: i64) -> Result<ConfigContextProfile> {
        self.client
            .post(&format!("extras/config-context-profiles/{}/sync/", id), &())
            .await
    }

    /// sync a config template from its data source.
    pub async fn sync_config_template(&self, id: i64) -> Result<ConfigTemplate> {
        self.client
            .post(&format!("extras/config-templates/{}/sync/", id), &())
            .await
    }

    /// render a config template.
    pub async fn render_config_template(&self, id: i64) -> Result<String> {
        render(
            &self.client,
            &format!("extras/config-templates/{}/render/", id),
        )
        .await
    }

    /// sync an export template from its data source.
    pub async fn sync_export_template(&self, id: i64) -> Result<ExportTemplate> {
        self.client
            .post(&format!("extras/export-templates/{}/sync/", id), &())
            .await
    }

    /// get a page of choices for a custom field choice set.
    ///
    /// `q` searches ids and labels, `limit` and `offset` select the page.
    pub async fn list_custom_field_choices(
        &self,
        id: i64,
        query: Option<QueryBuilder>,
    ) -> Result<Page<CustomFieldChoice>> {
        self.client
            .get_with_params(
                &format!("extras/custom-field-choice-sets/{}/choices/", id),
                &query.unwrap_or_default(),
            )
            .await
    }
}

/// render the config behind `path` and return its text.
pub(crate) async fn render(client: &Client, path: &str) -> Result<String> {
    #[derive(Deserialize)]
    struct RenderedConfig {
        content: String,
    }

    let rendered: RenderedConfig = client.post(path, &json!({})).await?;
    Ok(rendered.content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_path, mock_client, test_client};
    use httpmock::prelude::*;
    use serde_json::json;

    #[test]
    fn extras_accessors_return_expected_paths() {
        let api = ExtrasApi::new(test_client());

        assert_path(api.bookmarks(), "extras/bookmarks/");
        assert_path(
            api.config_context_profiles(),
            "extras/config-context-profiles/",
        );
        assert_path(api.config_contexts(), "extras/config-contexts/");
        assert_path(api.config_templates(), "extras/config-templates/");
        assert_path(
            api.custom_field_choice_sets(),
            "extras/custom-field-choice-sets/",
        );
        assert_path(api.custom_fields(), "extras/custom-fields/");
        assert_path(api.custom_links(), "extras/custom-links/");
        assert_path(api.event_rules(), "extras/event-rules/");
        assert_path(api.export_templates(), "extras/export-templates/");
        assert_path(api.image_attachments(), "extras/image-attachments/");
        assert_path(api.journal_entries(), "extras/journal-entries/");
        assert_path(api.notification_groups(), "extras/notification-groups/");
        assert_path(api.notifications(), "extras/notifications/");
        assert_path(api.object_types(), "extras/object-types/");
        assert_path(api.saved_filters(), "extras/saved-filters/");
        assert_path(api.scripts(), "extras/scripts/");
        assert_path(api.subscriptions(), "extras/subscriptions/");
        assert_path(api.table_configs(), "extras/table-configs/");
        assert_path(api.tagged_objects(), "extras/tagged-objects/");
        assert_path(api.tags(), "extras/tags/");
        assert_path(api.webhooks(), "extras/webhooks/");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn sync_and_render_actions_use_expected_paths() {
        let server = MockServer::start();
        let client = mock_client(&server);

        let mock1 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-contexts/5/sync/");
            then.status(200)
                .json_body(json!({"id": 5, "name": "ntp", "data": {"ntp": "10.0.0.1"}}));
        });
        let context = client.extras().sync_config_context(5).await.unwrap();
        assert_eq!(context.name, "ntp");
        mock1.assert();

        let mock2 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-context-profiles/3/sync/");
            then.status(200)
                .json_body(json!({"id": 3, "name": "servers"}));
        });
        let profile = client
            .extras()
            .sync_config_context_profile(3)
            .await
            .unwrap();
        assert_eq!(profile.name, "servers");
        mock2.assert();

        let mock3 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-templates/2/sync/");
            then.status(200).json_body(
                json!({"id": 2, "name": "switch", "template_code": "hostname {{ name }}"}),
            );
        });
        let template = client.extras().sync_config_template(2).await.unwrap();
        assert_eq!(template.template_code, "hostname {{ name }}");
        mock3.assert();

        let mock4 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-templates/2/render/")
                .json_body(json!({}));
            then.status(200).json_body(json!({
                "configtemplate": {"id": 2, "name": "switch"},
                "content": "hostname switch-01",
            }));
        });
        let result = client.extras().render_config_template(2).await;
        assert_eq!(result.unwrap(), "hostname switch-01");
        mock4.assert();

        let mock5 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/export-templates/4/sync/");
            then.status(200).json_body(json!({
                "id": 4,
                "object_types": ["dcim.site"],
                "name": "sites",
                "template_code": "{{ queryset }}",
            }));
        });
        let template = client.extras().sync_export_template(4).await.unwrap();
        assert_eq!(template.object_types, ["dcim.site"]);
        mock5.assert();

        let mock6 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/extras/custom-field-choice-sets/1/choices/")
                .query_param("q", "vlan")
                .query_param("offset", "50");
            then.status(200).json_body(json!({
                "count": 52,
                "next": null,
                "previous": "http://localhost:8000/api/extras/custom-field-choice-sets/1/choices/?limit=50&q=vlan",
                "results": [{"id": "vlan51", "display": "VLAN 51"}, {"id": "vlan52", "display": "VLAN 52"}],
            }));
        });
        let query = QueryBuilder::new().search("vlan").offset(50);
        let choices = client
            .extras()
            .list_custom_field_choices(1, Some(query))
            .await
            .unwrap();
        assert_eq!(choices.count, 52);
        assert_eq!(choices.results[0].id, "vlan51");
        assert_eq!(choices.results[1].display, "VLAN 52");
        mock6.assert();
    }
}
