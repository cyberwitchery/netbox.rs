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
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::Resource;

/// bookmark model.
pub type Bookmark = crate::models::Bookmark;
/// config context profile model.
pub type ConfigContextProfile = crate::models::ConfigContextProfile;
/// config context model.
pub type ConfigContext = crate::models::ConfigContext;
/// config template model.
pub type ConfigTemplate = crate::models::ConfigTemplate;
/// custom field choice set model.
pub type CustomFieldChoiceSet = crate::models::CustomFieldChoiceSet;
/// custom field model.
pub type CustomField = crate::models::CustomField;
/// custom link model.
pub type CustomLink = crate::models::CustomLink;
/// dashboard model.
pub type Dashboard = crate::models::Dashboard;
/// dashboard request model.
pub type DashboardRequest = crate::models::DashboardRequest;
/// patched dashboard request model.
pub type PatchedDashboardRequest = crate::models::PatchedDashboardRequest;
/// event rule model.
pub type EventRule = crate::models::EventRule;
/// export template model.
pub type ExportTemplate = crate::models::ExportTemplate;
/// image attachment model.
pub type ImageAttachment = crate::models::ImageAttachment;
/// journal entry model.
pub type JournalEntry = crate::models::JournalEntry;
/// notification group model.
pub type NotificationGroup = crate::models::NotificationGroup;
/// notification model.
pub type Notification = crate::models::Notification;
/// object type model.
pub type ObjectType = crate::models::ObjectType;
/// saved filter model.
pub type SavedFilter = crate::models::SavedFilter;
/// script model.
pub type Script = crate::models::Script;
/// subscription model.
pub type Subscription = crate::models::Subscription;
/// table config model.
pub type TableConfig = crate::models::TableConfig;
/// tagged item model.
pub type TaggedItem = crate::models::TaggedItem;
/// tag model.
pub type Tag = crate::models::Tag;
/// webhook model.
pub type Webhook = crate::models::Webhook;

/// resource for bookmarks.
pub type BookmarksApi = Resource<crate::models::Bookmark>;
/// resource for config context profiles.
pub type ConfigContextProfilesApi = Resource<crate::models::ConfigContextProfile>;
/// resource for config contexts.
pub type ConfigContextsApi = Resource<crate::models::ConfigContext>;
/// resource for config templates.
pub type ConfigTemplatesApi = Resource<crate::models::ConfigTemplate>;
/// resource for custom field choice sets.
pub type CustomFieldChoiceSetsApi = Resource<crate::models::CustomFieldChoiceSet>;
/// resource for custom fields.
pub type CustomFieldsApi = Resource<crate::models::CustomField>;
/// resource for custom links.
pub type CustomLinksApi = Resource<crate::models::CustomLink>;
/// resource for event rules.
pub type EventRulesApi = Resource<crate::models::EventRule>;
/// resource for export templates.
pub type ExportTemplatesApi = Resource<crate::models::ExportTemplate>;
/// resource for image attachments.
pub type ImageAttachmentsApi = Resource<crate::models::ImageAttachment>;
/// resource for journal entries.
pub type JournalEntriesApi = Resource<crate::models::JournalEntry>;
/// resource for notification groups.
pub type NotificationGroupsApi = Resource<crate::models::NotificationGroup>;
/// resource for notifications.
pub type NotificationsApi = Resource<crate::models::Notification>;
/// resource for object types.
pub type ObjectTypesApi = Resource<crate::models::ObjectType>;
/// resource for saved filters.
pub type SavedFiltersApi = Resource<crate::models::SavedFilter>;
/// resource for scripts.
pub type ScriptsApi = Resource<crate::models::Script>;
/// resource for subscriptions.
pub type SubscriptionsApi = Resource<crate::models::Subscription>;
/// resource for table configs.
pub type TableConfigsApi = Resource<crate::models::TableConfig>;
/// resource for tagged objects.
pub type TaggedObjectsApi = Resource<crate::models::TaggedItem>;
/// resource for tags.
pub type TagsApi = Resource<crate::models::Tag>;
/// resource for webhooks.
pub type WebhooksApi = Resource<crate::models::Webhook>;

/// api for extras endpoints.
#[derive(Clone)]
pub struct ExtrasApi {
    client: Client,
}

impl ExtrasApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the bookmarks resource.
    pub fn bookmarks(&self) -> BookmarksApi {
        Resource::new(self.client.clone(), "extras/bookmarks/")
    }

    /// returns the config context profiles resource.
    pub fn config_context_profiles(&self) -> ConfigContextProfilesApi {
        Resource::new(self.client.clone(), "extras/config-context-profiles/")
    }

    /// returns the config contexts resource.
    pub fn config_contexts(&self) -> ConfigContextsApi {
        Resource::new(self.client.clone(), "extras/config-contexts/")
    }

    /// returns the config templates resource.
    pub fn config_templates(&self) -> ConfigTemplatesApi {
        Resource::new(self.client.clone(), "extras/config-templates/")
    }

    /// returns the custom field choice sets resource.
    pub fn custom_field_choice_sets(&self) -> CustomFieldChoiceSetsApi {
        Resource::new(self.client.clone(), "extras/custom-field-choice-sets/")
    }

    /// returns the custom fields resource.
    pub fn custom_fields(&self) -> CustomFieldsApi {
        Resource::new(self.client.clone(), "extras/custom-fields/")
    }

    /// returns the custom links resource.
    pub fn custom_links(&self) -> CustomLinksApi {
        Resource::new(self.client.clone(), "extras/custom-links/")
    }

    /// fetch the current dashboard configuration.
    pub async fn dashboard(&self) -> Result<Dashboard> {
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

    /// returns the event rules resource.
    pub fn event_rules(&self) -> EventRulesApi {
        Resource::new(self.client.clone(), "extras/event-rules/")
    }

    /// returns the export templates resource.
    pub fn export_templates(&self) -> ExportTemplatesApi {
        Resource::new(self.client.clone(), "extras/export-templates/")
    }

    /// returns the image attachments resource.
    pub fn image_attachments(&self) -> ImageAttachmentsApi {
        Resource::new(self.client.clone(), "extras/image-attachments/")
    }

    /// returns the journal entries resource.
    pub fn journal_entries(&self) -> JournalEntriesApi {
        Resource::new(self.client.clone(), "extras/journal-entries/")
    }

    /// returns the notification groups resource.
    pub fn notification_groups(&self) -> NotificationGroupsApi {
        Resource::new(self.client.clone(), "extras/notification-groups/")
    }

    /// returns the notifications resource.
    pub fn notifications(&self) -> NotificationsApi {
        Resource::new(self.client.clone(), "extras/notifications/")
    }

    /// returns the object types resource.
    pub fn object_types(&self) -> ObjectTypesApi {
        Resource::new(self.client.clone(), "extras/object-types/")
    }

    /// returns the saved filters resource.
    pub fn saved_filters(&self) -> SavedFiltersApi {
        Resource::new(self.client.clone(), "extras/saved-filters/")
    }

    /// returns the scripts resource.
    pub fn scripts(&self) -> ScriptsApi {
        Resource::new(self.client.clone(), "extras/scripts/")
    }

    /// returns the subscriptions resource.
    pub fn subscriptions(&self) -> SubscriptionsApi {
        Resource::new(self.client.clone(), "extras/subscriptions/")
    }

    /// returns the table configs resource.
    pub fn table_configs(&self) -> TableConfigsApi {
        Resource::new(self.client.clone(), "extras/table-configs/")
    }

    /// returns the tagged objects resource.
    pub fn tagged_objects(&self) -> TaggedObjectsApi {
        Resource::new(self.client.clone(), "extras/tagged-objects/")
    }

    /// returns the tags resource.
    pub fn tags(&self) -> TagsApi {
        Resource::new(self.client.clone(), "extras/tags/")
    }

    /// returns the webhooks resource.
    pub fn webhooks(&self) -> WebhooksApi {
        Resource::new(self.client.clone(), "extras/webhooks/")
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
        self.client
            .post(&format!("extras/config-templates/{}/render/", id), &())
            .await
    }

    /// sync an export template from its data source.
    pub async fn sync_export_template(&self, id: i64) -> Result<ExportTemplate> {
        self.client
            .post(&format!("extras/export-templates/{}/sync/", id), &())
            .await
    }

    /// get choices for a custom field choice set.
    pub async fn custom_field_choices(&self, id: i64) -> Result<CustomFieldChoiceSet> {
        self.client
            .get(&format!("extras/custom-field-choice-sets/{}/choices/", id))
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
            then.status(200).json_body(json!({}));
        });
        let _ = client.extras().sync_config_context(5).await;
        mock1.assert();

        let mock2 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-context-profiles/3/sync/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.extras().sync_config_context_profile(3).await;
        mock2.assert();

        let mock3 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-templates/2/sync/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.extras().sync_config_template(2).await;
        mock3.assert();

        let mock4 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/config-templates/2/render/");
            then.status(200).json_body(json!("hostname switch-01"));
        });
        let result = client.extras().render_config_template(2).await;
        assert_eq!(result.unwrap(), "hostname switch-01");
        mock4.assert();

        let mock5 = server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/export-templates/4/sync/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.extras().sync_export_template(4).await;
        mock5.assert();

        let mock6 = server.mock(|when, then| {
            when.method(GET)
                .path("/api/extras/custom-field-choice-sets/1/choices/");
            then.status(200).json_body(json!({}));
        });
        let _ = client.extras().custom_field_choices(1).await;
        mock6.assert();
    }
}
