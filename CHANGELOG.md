# changelog

this release captures the current state of the project. no prior published state exists for comparison.

## Unreleased

### client
- every collection of netbox 4.7 has a typed accessor. new are cooling sources, feeds, intakes and outflows, intake and outflow templates and module bay types (`dcim`), and owners and owner groups (`users`)
- **breaking:** the six cable traces return a list of `TraceSegment`, `list_circuit_termination_paths` and `list_virtual_circuit_termination_paths` a list of `CablePath`, and `enqueue_task`, `requeue_task` and `delete_task` nothing. `stop_task` returns whether a worker was told to stop the task, and `list_custom_field_choices` takes a query and returns a page of `CustomFieldChoice`. none of these calls could succeed before, as netbox answers with something else than they expected
- `render_config_template`, `render_vm_config` and `schema` without a format return what they promise; they always failed

### cli
- the same collections are resources: `dcim cooling-sources`, `dcim module-bay-types`, `users owners` and the others are listed by `resources`
- `virtualization render-vm-config` and `schema` without `--format` work; they always failed

### ci
- bump pinned netbox container from v4.7.7 to v4.7.8 (refs #147)

### openapi
- regenerate bindings from netbox v4.7.8, whose schema is unchanged apart from the version
- **breaking:** `ModuleBay.module` and `ModuleBay.installed_module` have types of their own, `ModuleBayModule` and `ModuleBayInstalledModule`, with the fields netbox sends. they could not be read as `BriefModule`: one bay that holds a module or sits in one failed the whole list call
- **breaking:** `description`, `result`, `timeout`, `result_ttl`, `enqueued_at`, `started_at`, `ended_at`, `worker_name`, `position` and `last_heartbeat` of `BackgroundTask` are nullable. netbox sends null for some of them while a job is queued, which failed the whole list call

## [0.14.0] - 2026-12-28

### ci
- bump pinned netbox container from v4.7.4 to v4.7.7 (refs #108, #138)

### openapi
- regenerate bindings from the netbox v4.7.7 schema
- **breaking:** the text lookups on the `object_type` filter (`object_type__ic`, `object_type__isw`, `object_type__regex`, ...) are gone from the list params of custom fields, custom links, event rules, export templates, saved filters and permissions, as netbox v4.7.6 no longer declares them. `object_type`, `object_type__n` and the `object_type_id` filters stay
- cable `profile` gains the `trunk-3c8p`, `trunk-3c12p` and `trunk-4c12p` choices

## [0.13.0] - 2026-12-05

### client
- `Resource::paginate` with a query keeps the endpoint's trailing slash (`dcim/devices/?limit=10`, was `dcim/devices?limit=10`)
- `QueryBuilder::build` is deprecated; it returns the builder unchanged
- `GraphqlApi::query_typed` deserializes a graphql query's result into your own type, and the http client in `Client::openapi_config` sends the configured user agent and `content-type: application/json` by default, like the hand-written client. `Authorization` stays out of its defaults (fixes #105)
- **breaking:** `Resource::get`, `update`, `patch` and `delete`, `BulkUpdate`, `BulkDelete`, the special endpoints (`available_ips_in_prefix`, `trace_interface`, `sync_config_template`, `merge_branch`, ...) and the branching plugin's `Branch`, `BranchEvent` and `ChangeDiff` take `i64` ids instead of `u64`, like the generated models, so an id read from a response goes back without a cast (fixes #103)
- **breaking:** the hand-written request structs (`CreateDeviceRequest`, `UpdateTunnelRequest`, `PatchSiteFieldsRequest`, ..., and the branching plugin's `WritableBranchRequest`) are removed; send the generated `netbox::models` requests (`WritableDeviceRequest`, `PatchedWritableTunnelRequest`, ...) or, for a branch, any serializable map. `CommitRequest` stays (fixes #101)
- each app api (`DcimApi`, `IpamApi`, ...) has a `RESOURCE_PATHS` const with the paths of its resource accessors (refs #106)
- **breaking:** the special endpoints are named verb first, with the same names as in nautobot.rs: `get_connected_device` (was `connected_device`), `list_available_ips_in_prefix` and `allocate_ips_in_prefix` (were `available_ips_in_prefix` and `create_available_ips_in_prefix`), `list_background_queues` (was `background_queues`), `UsersApi::get_config` (was `config`), ... (fixes #104)

### cli
- an id argument above `i64::MAX` is refused instead of being sent; negative ids are still refused (fixes #103)
- **breaking:** the special endpoint commands are subcommands of their app, named like the library methods: `ipam list-available-ips-in-prefix 42` (was `ipam-prefix-available-ips 42 list`), `extras sync-config-template 2` (was `extras-config-template-sync 2`), `dcim trace-interface 99` (was `dcim-trace interface 99`). `<app> <resource> <action>` is unchanged (fixes #106)

### openapi
- **breaking:** request models (`*Request`, `Patched*Request`) no longer derive `Deserialize`; they are only sent. `netbox-openapi` builds in about half the time

## [0.12.2] - 2026-11-17

### client
- **breaking:** reqwest 0.13. `Client::http_client` returns, and a prebuilt client must be, a `reqwest` 0.13 `Client`. tls stays rustls, now on its default aws-lc-rs provider instead of ring

## [0.12.1] - 2026-11-13

### client
- pagination follows an absolute `next` link by fetching its path under `/api/` from the configured base url, whatever scheme, host or port the link names, so a NetBox behind a TLS-terminating proxy no longer fails on the second page. a `next` link outside `/api/` is refused. `request_raw` and the other request methods refuse an absolute url, same origin included, with a configuration error instead of a pagination error (fixes #102)

### cli
- `--token` and `NETBOX_TOKEN` take precedence over a profile's `token_command` and `token_env`, as documented. the profile's token command no longer runs when either is set. an empty `--token` or `NETBOX_TOKEN` counts as unset and falls back to the profile (fixes #107)

## [0.12.0] - 2026-11-05

### client
- **breaking:** the hand-written create and update requests (`CreateProviderRequest`, `CreateCircuitRequest`, `CreateTunnelRequest`, ...) take `i64` ids for every foreign key and id list, matching the generated models since netbox v4.7.4. measurements such as `commit_rate`, `port_speed`, `memory`, `disk`, `mtu`, `weight` and `sa_lifetime` stay `i32`

### ci
- bump pinned netbox container from v4.7.3 to v4.7.4 (refs #96)

### openapi
- regenerate bindings from the netbox v4.7.4 schema
- **breaking:** ids are 64-bit. netbox v4.7.4 declares every id, foreign key and id filter as `int64`, so they are `i64` instead of `i32` across read models, write models, constructors and `*Params` structs, e.g. `IpAddress.id`, `TaggedItem.object_id` and `DcimDevicesListParams::site_id`
- **breaking:** the `region_id`, `site_group_id`, `tenant_group_id`, `location_id`, `group_id`, `role_id`, `platform_id`, `default_platform_id`, `module_bay_id`, `ancestor_id`, `contact_group` and `related_ip` filters (and their lookups) take `Vec<i64>` instead of `Vec<String>`
- **breaking:** `Script.result` and `ScriptDetail.result` are nullable, `Option<Option<Box<BriefJob>>>`
- cable `profile` gains the `trunk-8c1p`, `trunk-12c1p` and `trunk-24c1p` choices, and circuits, circuit terminations, virtual circuits and virtual circuit terminations gain the `provider_network` filter
- the schema normalizer also collapses foreign keys whose integer id carries a `format`, as netbox v4.7.4's do. without it the 74 wrapper types removed in this release came back as empty structs
- **breaking:** blank-able string fields (`dns_name`, `color`, `email`, `link`) are `Option<String>` again. they were generated as empty structs since the netbox 4.6.8 schema and failed to deserialize any value, e.g. listing ip addresses (fixes #91). `BriefIpAddressDnsName`, `BriefModuleBayTypeColor`, `EmailAddress`, `BulkContactRequestEmail` and `BulkContactRequestLink` are removed
- **breaking:** foreign keys on write models (`rir`, `tenant`, `owner`, `device`, `site`, ...) take the integer id. they were generated as empty structs that serialized as `{}`, so they could not be set. the 74 per-field wrapper types such as `AsnRequestRir` and `BulkDeviceRequestPlatform` are removed, and constructors with required foreign keys take `i64`
- **breaking:** on read models, the `label` of every choice field (`status`, `type`, `mode`, ...) is `Option<String>`, and so is the `value` of the choice fields that netbox's `FIELD_CHOICES` setting can replace or extend (`status` on most models, `airflow` on racks, devices and module types, journal entry `kind`, circuit group assignment `priority`, cooling source `type` and virtual machine `start_on_boot`). one row with a translated label, a custom choice, or a choice since removed from `FIELD_CHOICES` (sent with an empty label) failed the whole list call. console port and console server port `speed` is `Option<i32>`; it failed to deserialize whenever it was set. the per-model `Label` enums and the `Value` enums of these fields are removed. contact assignment `priority` and virtual circuit `status` keep their `Value` enums, under the new types `ContactAssignmentPriority` and `VirtualCircuitStatus`

## [0.11.0] - 2026-10-25

### ci
- bump pinned netbox container from v4.7.2 to v4.7.3 (refs #86)

### openapi
- regenerate bindings from the netbox v4.7.3 schema
- **breaking:** corrected `__empty` filters now take `Option<bool>`; the `vlan` and `vlan_id` filters on dcim and virtual-machine interfaces are numeric
- **breaking:** `CreateAvailablePrefixRequest` replaces `PrefixLengthRequest` and adds allocation fields such as status, tenant, description, tags and custom fields; `IpamPrefixesAvailablePrefixesCreateParams` uses `create_available_prefix_request`
- **breaking:** circuit `assignments` and module bay `installed_module` are read-only and are removed from generated write models; `CoreDataSourcesSyncCreateParams` no longer takes a request body
- circuit group assignments gain `custom_fields`, and power feeds gain location filters

## [0.10.1] - 2026-10-14

### cli
- release binaries are built against rustls 0.23.46, which fixes RUSTSEC-2026-0346, 0347, 0348 and 0349

## [0.10.0] - 2026-10-14

### cli
- yaml output uses serde-saphyr instead of the deprecated serde_yaml, dropping the unmaintained unsafe-libyaml (RUSTSEC-2024-0449). strings are now double-quoted, and yaml 1.1 words like `yes` are quoted

### ci
- bump pinned netbox container from v4.7.1 to v4.7.2 (closes #78)

### openapi
- **breaking:** generated api functions take one params struct instead of positional parameters: `dcim_devices_list(&config, DcimDevicesListParams { asset_tag: Some(vec![..]), ..Default::default() })`. all 1255 parameterised functions are affected. the structs derive `Default`, so a caller that spreads it keeps compiling when upstream adds a filter (closes #72)
- regenerate bindings from the netbox v4.7.2 schema
- **breaking:** `data_file` on config contexts, config context profiles, config templates and export templates is now nullable, so the field is `Option<Option<Box<BriefDataFile>>>`
- export templates gain `auto_sync_enabled`
- `ipam_vlans_list` gains the `related_to_site` and `related_to_site__n` filters

## [0.9.1] - 2026-09-21

### ci
- bump pinned netbox container from v4.7.0 to v4.7.1 (closes #73)

### openapi
- regenerate bindings from the netbox v4.7.1 schema
- rack type `form_factor` and l2vpn `type` are now declared required, so `RackTypeRequest::new` and `L2VpnRequest::new` take them and the fields are no longer `Option`, and `FormFactor` drops its `Empty` and `Null` variants. netbox 4.7.0 already rejected both fields when blank, so a call that compiled and then failed with a 400 now fails to compile instead
- vlan translation policies and rules gain the standard `display_url`, `tags`, `custom_fields`, `created` and `last_updated` fields, and `VlanTranslationPolicy::rules` holds `BriefVlanTranslationRule`
- data sources gain `tags`
- interface and interface-template types gain the infiniband `HDR100`, `NDR200` and `XDR400` variants

### scripts
- `generate.sh` deletes the generator's `.travis.yml` and `git_push.sh` after generating, instead of leaving them for the next regen to re-add

### docs
- drop the stale `[unreleased]` changelog link reference; it still named v0.3.3 as its base, five releases behind, and the compare-link references stop at 0.3.3 and are not maintained

## [0.9.0] - 2026-09-12

### added
- `netbox-cli raw` accepts repeatable `-H`/`--header "name: value"` request headers

### changed
- **breaking:** NetBox 4.7 folds config context into the plain device and virtual-machine serializers, so `DeviceWithConfigContext` is now `Device` and `VirtualMachineWithConfigContext` is now `VirtualMachine`, along with every bulk, patched, writable and paginated variant of the two. `netbox::dcim::Device` and `netbox::virtualization::VirtualMachine` follow the rename and keep `config_context`, so field access is unchanged; `netbox::dcim::ConnectedDevice` now aliases the same model as `Device` rather than a separate, smaller one

### ci
- bump pinned NetBox container from v4.6.8 to v4.7.0 (closes #68)

### openapi
- regenerate bindings from the NetBox v4.7.0 schema
- new dcim cooling subsystem: cooling feeds, sources, intakes and outflows, each with a template endpoint. devices gain `cooling_method`, `cooling_intake_count` and `cooling_outflow_count`, and racks gain `cooling_capacity`/`cooling_capability` filters
- new `/api/dcim/module-bay-types/` endpoint with the usual list, detail, bulk and patched models
- sixteen list endpoints gain filters, notably `dcim_module_types_list` (+38), `dcim_device_types_list` (+34), `dcim_devices_list` (+27), `dcim_racks_list` and `dcim_rack_types_list` (+20 each), and `dcim_interfaces_list` (`channels`, `channel_id`). the new filters are positional parameters, so callers of the affected functions pass `None` for them
- **breaking:** `ipam_services_list` and `ipam_service_templates_list` drop the twelve `protocol__*` string lookups and `port__empty`, and gain `port_mappings`/`port_mappings__n`

### docs
- update `docs/compat.md` compatibility matrix for v4.7.0
- correct `docs/compat.md`: the `≤ 0.3.3` row claimed a v4.4.2 CI pin, but integration CI only landed in 0.3.2, so 0.3.1 and older are now their own row and claim no pin

## [0.8.0] - 2026-08-13

### fixed
- table output over a list of plain values (e.g. `--select results.id --columns id`) now heads the column with the requested name instead of always calling it `value`, so the header no longer depends on how many rows came back — 0.7.0 printed `id` over an empty result and `value` over a non-empty one. asking for two or more names, asking for none (`--columns ""`), and lists that mix plain values with objects or nested lists all still fall back to a single `value` column, since those rows are summarised rather than printed and no single name describes them.

### ci
- bump pinned NetBox container from v4.6.3 to v4.6.8

### scripts
- `release_local.sh` stops before doing any work when `docs/compat.md` has no row for the version being released, which is how 0.7.0 shipped without one

### openapi
- regenerate bindings from NetBox v4.6.8 schema; 95 list endpoints gain `tag__any`/`tag_id__any` for matching any of several tags rather than all of them. circuit group assignments gain `member_type_id`/`member_type_id__n`, image attachments gain the `image_size` comparison filters, and vlans gain `available_at_site_group`. scripts gain an upload endpoint with `ScriptDetail` and `PatchedScriptModuleRequest`; `BriefJobRequest` and `PatchedScriptInputRequest` are gone. the new filters are positional parameters, so callers of the affected list functions pass `None` for them.

### docs
- update `docs/compat.md` compatibility matrix for v4.6.8
- document the release checklist in `docs/dev.md`

## [0.7.0] - 2026-08-07

### fixed
- delete requests now retry on transient errors (429 rate-limited, 500+ server errors) with exponential backoff, matching all other API methods
- graphql queries now retry on transient errors (429 rate-limited, 500+ server errors) with exponential backoff, matching the behaviour of all other API calls
- pagination now follows NetBox's absolute `next`/`previous` cursor URLs instead of re-prepending the base URL (which produced `.../api/https://...` and broke every page after the first); off-origin cursors are refused so the API token is never sent to another host
- table output no longer drops every row when `--columns` is combined with a list of plain values (e.g. `--select results.id --columns id`), which previously printed just the header line and exited 0; the values now render under a single `value` column

### ci
- bump pinned NetBox container from v4.6.2 to v4.6.3

### openapi
- regenerate bindings from NetBox v4.6.3 schema; adds ~250 `Bulk*Request` models for bulk PATCH/PUT endpoints, new enum values, and updated query parameters

### docs
- update `docs/compat.md` compatibility matrix for v4.6.3

## [0.6.0] - 2026-06-19

### fixed
- cap retry backoff at 30 seconds via `RETRY_MAX_BACKOFF` (previously grew unbounded at high attempt counts)

### openapi
- regenerate bindings from NetBox v4.6.2 schema; adds `RenderConfigInputRequest` and `RenderedConfig` models; `user`/`user__n` params on `core_jobs_list` changed from `i32` to `Vec<String>` (now array-valued), with new `user_id`/`user_id__n` integer filters added alongside
- **breaking** `generic_fk` now recognizes the generic relationships NetBox writes as a `<field>_type`/`<field>_id` pair — assigning an IP address to an interface, a prefix's or VLAN group's scope, contact and journal assignments, and more — not just the cable-termination form it knew before. each field now reports how it is encoded (`generic_fk_encoding()`), so these relationships can be created and read back correctly instead of being silently unrecognized. (entries in `GENERIC_FK_FIELDS` gain an encoding element; `is_generic_fk` is unchanged.)

### ci
- bump pinned NetBox container from v4.6.0 to v4.6.2
- refresh `scripts/openapi-schema.json` against v4.6.2

### docs
- update `docs/compat.md` compatibility matrix for v4.6.2

## [0.5.4] - 2026-06-01

### openapi
- generate a `generic_fk` module listing the `(app_label.model, field)` pairs whose write payload is a `GenericObjectRequest` (netbox's polymorphic generic foreign keys), derived from the openapi schema. against the v4.6.0 schema this is `dcim.cable.a_terminations` and `dcim.cable.b_terminations`. lets consumers (e.g. the alembic netbox adapter) detect which ref/list_ref fields must be encoded as `{ "object_type": ..., "object_id": ... }` instead of a bare id, without hardcoding a per-type allowlist

### client
- re-export `is_generic_fk` and `GENERIC_FK_FIELDS` at the `netbox` crate root (and under `openapi::generic_fk`)

### build
- `scripts/generate.sh`: emit `crates/netbox-openapi/src/generic_fk.rs` from the normalized schema on every regeneration. the table is sorted, so the `regen.sh` idempotency check still passes

## [0.5.3] - 2026-05-31

### build
- gate per-tag API modules (`dcim_api`, `ipam_api`, `vpn_api`, etc.) behind `#[cfg(not(docsrs))]` so docs.rs skips compiling them — they account for ~78% of `netbox-openapi`'s ~420k lines, and rustc OOMs on them at the docs.rs container limit (peak 6.58 GiB needed, 6 GiB available). the high-level `netbox` client never calls these per-tag functions (only re-exports them), so users on crates.io see no behaviour change; only `docs.rs/netbox-openapi/` loses the per-tag pages.
- the previous `[profile.dev.package.netbox-openapi] debug = 0` override (added in 0.5.1, propagated correctly in 0.5.2) was insufficient on its own — debuginfo wasn't the dominant cost; type-checking the generated derives was.
- post-processing in `scripts/generate.sh` injects the gates automatically on subsequent regenerations.
- added a `build.rs` to `netbox-openapi` that translates `DOCS_RS=1` (set by docs.rs) into `cfg(docsrs)` (the standard idiom for crate-local docs.rs cfg).

## [0.5.2] - 2026-05-31

### build
- duplicate the `[profile.dev.package.netbox-openapi] debug = 0` override into `crates/netbox/Cargo.toml` so it survives `cargo publish` and reaches docs.rs; the workspace-root setting added in 0.5.1 was stripped when packaging the per-crate manifest, leaving docs.rs unfixed

## [0.5.1] - 2026-05-23

### build
- override `[profile.dev.package.netbox-openapi] debug = 0` so docs.rs no longer OOMs compiling the generated bindings with `-C debuginfo=2`; affects only dev-profile builds of `netbox-openapi` as a dependency

## [0.5.0] - 2026-05-23

### openapi
- regenerate bindings from NetBox v4.6.0 schema; adds `CableBundle`, `RackGroup`, `VirtualMachineType`, and `JobNotifications` models; removes `CreateAvailableVlanRequestRole`

### client
- expose `cable_bundles()` and `rack_groups()` on `DcimApi` for new v4.6.0 DCIM endpoints
- expose `virtual_machine_types()` on `VirtualizationApi` for new v4.6.0 endpoint

### cli
- add `cable-bundles`, `rack-groups` (dcim) and `virtual-machine-types` (virtualization) to resource tables

### ci
- bump pinned NetBox container from v4.5.9 to v4.6.0
- refresh `scripts/openapi-schema.json` against v4.6.0

### docs
- update `docs/compat.md` compatibility matrix for v4.6.0

## [0.4.0] - 2026-05-06

### workspace
- bump MSRV from 1.85 to 1.91 (`floor_char_boundary` requires ≥1.82)

### cli
- fix `compact_json` panic on multi-byte UTF-8: use `floor_char_boundary` instead of raw byte offset for truncation

### openapi
- regenerate bindings from NetBox v4.5.9 schema; `TokenProvisionRequest` now exposes optional `version`, `enabled`, and `token` fields
- `scripts/generate.sh`: re-include `#![allow(clippy::all)]` in the generated `lib.rs` header so regeneration doesn't break workspace clippy

### ci
- bump pinned NetBox container from v4.5.8 to v4.5.9
- refresh `scripts/openapi-schema.json` against v4.5.9 (a new required `prefix_length` on `POST /api/ipam/prefixes/{id}/available-prefixes/` would otherwise fail the oasdiff breaking check)

## [0.3.3] - 2026-02-21

### cli
- fix table output: render explicit `--columns` headers even when the result set is empty

### openapi
- regenerate bindings from NetBox 4.4.2; adds `ObjectChangeAction` model
- fix `plugins/mod.rs`: define branch-related types locally since netbox-branching plugin models are no longer in the NetBox core schema

### ci
- add OpenAPI schema breaking-change detection via oasdiff in integration workflow
- add weekly upstream drift detection (`upstream-check.yml`) with automatic issue creation on new upstream releases
- add `docs/compat.md` compatibility matrix mapping client releases to tested NetBox versions

## [0.3.2] - 2026-02-08

### release
- add release SBOM generation and upload (CycloneDX)

### scripts
- add `regen.sh` combining schema fetch + generation with idempotency check
- document environment variables for generation scripts

### client
- add optional `tracing` feature for request lifecycle instrumentation (URL build, send/response timing, retries, and error classification)
- add configurable HTTP extension points: injected prebuilt reqwest client, client-builder callback, and request/response hooks (`HttpHooks`)

### tests
- add golden output test harness for CLI (`cargo test -p netbox-cli --test golden`)
- add GitHub Actions integration workflow with pinned NetBox service container running smoke + golden tests

## [0.3.1] - 2026-01-24

### cli
- add config file support at `~/.config/netbox-cli/config.toml` with named profiles
- add `--profile` flag to select a config profile (default: "default")
- add `config` subcommand with `path`, `list`, `show`, and `validate` actions
- support `token_env` and `token_command` for secure token retrieval
- add `--columns` flag for explicit table column selection
- add `--max-columns` flag to control auto-selected column count (default: 6)

### docs
- add config profiles documentation with examples
- expand `--select` documentation with examples for nested arrays and objects

## [0.3.0] - 2026-01-24

### client
- add IPAM availability endpoints: `available_ips_in_prefix`, `create_available_ips_in_prefix`, `available_prefixes_in_prefix`, `create_available_prefixes_in_prefix`, `available_ips_in_range`, `create_available_ips_in_range`, `available_vlans_in_group`, `create_available_vlans_in_group`, `available_asns_in_range`, `create_available_asns_in_range`
- add core task management: `enqueue_task`, `stop_task`, `requeue_task`, `delete_task`, `sync_data_source`
- add extras sync/render operations: `sync_config_context`, `sync_config_context_profile`, `sync_config_template`, `render_config_template`, `sync_export_template`, `custom_field_choices`
- add circuits path endpoints: `circuit_termination_paths`, `virtual_circuit_termination_paths`
- add dcim trace endpoints: `trace_interface`, `trace_console_port`, `trace_console_server_port`, `trace_power_port`, `trace_power_outlet`, `trace_power_feed`
- add virtualization render config: `render_vm_config`

### cli
- add IPAM availability commands: `ipam-prefix-available-ips`, `ipam-prefix-available-prefixes`, `ipam-range-available-ips`, `ipam-vlan-group-available-vlans`, `ipam-asn-range-available-asns`
- add core task management commands: `core-task-action` (enqueue/stop/requeue/delete), `core-data-source-sync`
- add extras sync/render commands: `extras-config-context-sync`, `extras-config-context-profile-sync`, `extras-config-template-sync`, `extras-config-template-render`, `extras-export-template-sync`, `extras-custom-field-choices`
- add circuits path commands: `circuits-termination-paths`, `circuits-virtual-termination-paths`
- add dcim trace command: `dcim-trace` (interface/console-port/console-server-port/power-port/power-outlet/power-feed)
- add virtualization render command: `virtualization-render-config`

## [0.2.1] - 2026-01-22

### client
- allow dynamic resource paths via `Resource::dynamic`
- add `Client::resource` helper for ad-hoc endpoints

## [0.2.0] - 2026-01-21

### client
- add read-only graphql helper with query variables
- add scope_type and scope_id to prefix create/update requests

### docs
- split user docs and dev docs, improve docs index entrypoints
- refresh readme text to reflect pre-release stability

### cli
- add output formats (json, yaml, table) with automatic table shaping for paginated results
- add simple --select for dot paths
- add --dry-run for write operations with full request output
- improve error messages with status, path, and request id when present

### tests
- expand smoke coverage for graphql, openapi status, pagination, and cli output modes

## [0.1.6] - 2026-01-20

### client
- add bulk create/update/patch/delete helpers on `Resource` plus `BulkUpdate`/`BulkDelete` wrappers
- remove duplicate root docs and point to crate docs as the source of truth

## [0.1.5] - 2026-01-16

### client
- add field patch request structs for dcim and ipam (custom fields, tags, and device local context) to support typed patch calls

## [0.1.4] - 2026-01-15

- fix a bug in the openapi generation that automatically assumed enums were strings and fixed them for integers

## [0.1.3] - 2026-01-14

### metadata
- fix repository and homepage urls for crates.io metadata

## [0.1.2] - 2026-01-14

### documentation
- add docs.rs link metadata for `netbox`

## [0.1.1] - 2026-01-14

### documentation
- add per-crate readme metadata so crates.io shows docs for each crate
- refresh cli docs to focus on end user usage and examples
- add local docs build guidance and entrypoints

### metadata
- add docs.rs metadata for `netbox-openapi`

## [0.1.0] - 2026-01-14

### crates
- `netbox-openapi`: generated bindings for all netbox endpoints and models
- `netbox`: high-level client with typed resources, pagination, and query builder
- `netbox-cli`: fully featured cli for listing, reading, and mutating resources

### client features
- token-based auth, configurable timeouts, retries, and ssl verification
- raw request support, openapi config access, and direct http client access
- error handling with structured api errors and helpers

### coverage
- full module coverage across dcim, ipam, circuits, tenancy, extras, core, users, virtualization, vpn, wireless, plugins
- status and schema endpoints

### tooling
- reproducible openapi generation and schema fetch scripts
- local smoke tests and assurance scripts
- ci workflows for docs, tests, coverage, and static analysis

### docs
- readme and rustdoc coverage for client and cli
- contributing guide and script documentation

[0.3.3]: https://github.com/cyberwitchery/netbox.rs/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/cyberwitchery/netbox.rs/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/cyberwitchery/netbox.rs/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/cyberwitchery/netbox.rs/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/cyberwitchery/netbox.rs/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.6...v0.2.0
[0.1.5]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.2...v0.1.4
[0.1.3]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/cyberwitchery/netbox.rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/cyberwitchery/netbox.rs/releases/tag/v0.1.0
