# netbox api generation scripts

scripts for generating the netbox openapi client.

## workflow

### 1. start netbox

use the official netbox-docker setup:
https://github.com/netbox-community/netbox-docker

wait until netbox is ready.

### 2. regenerate bindings

```bash
./scripts/regen.sh http://localhost:8000
```

this fetches the schema, generates bindings, verifies build, and checks idempotency.

alternatively, run the steps individually:

```bash
./scripts/fetch_schema.sh http://localhost:8000  # writes scripts/openapi-schema.json
./scripts/generate.sh                             # writes crates/netbox-openapi/src/
```

the generated code is committed so users do not need java/npm/docker to build.

the generator uses a pinned image by default:
`openapitools/openapi-generator-cli:v6.6.0`.

override with:

```bash
OPENAPI_GENERATOR_VERSION=v6.6.0 ./scripts/generate.sh
OPENAPI_GENERATOR_IMAGE=openapitools/openapi-generator-cli:v6.6.0 ./scripts/generate.sh
```

notes about the generator:
- uses workspace version as `packageVersion`
- passes `useSingleRequestParameter=true`, so each parameterised function takes one
  `<Operation>Params` struct instead of positional parameters. the structs derive
  `Default`, so callers spread `..Default::default()` and survive upstream filter
  additions
- normalizes the schema first (`scripts/normalize_schema.py`): enums with value
  `"---------"` become `"none"`, inline `oneOf`s that the rust generator
  would turn into empty structs are collapsed (string-or-empty fields to a
  string, integer-or-nested foreign keys to the integer id), and choice fields
  on read models lose their enums where a server can send other values: the
  `label` of every `{value, label}` choice object, and the `value` of the
  fields whose choices netbox's `FIELD_CHOICES` setting can replace or extend
  (`CONFIGURABLE_CHOICES`). properties whose schema doesn't match what netbox
  sends are corrected by name (`correct_mistyped_properties`): the two modules of
  a `ModuleBay`, and the fields of a `BackgroundTask` that can be null. the script
  fails when one of them is gone from the schema
- injects crate-level allow attributes in `crates/netbox-openapi/src/lib.rs`
- writes `crates/netbox-openapi/src/generic_fk.rs` from the template
  `scripts/templates/generic_fk.rs`, replacing its `// @GENERIC_FK_FIELDS@` line
  with one row per generic foreign key in the schema's write requests
- routes array query parameters in `src/apis/*_api.rs` through `query_multi` and
  `query_csv`, which it appends to `src/apis/mod.rs` from
  `scripts/templates/query_helpers.rs`
- normalizes generated `Cargo.toml` for `rustls-tls`

## update for a new netbox version

1. update the netbox-docker image tag
2. run fetch + generate
3. update workspace version
4. run `cargo test`
5. update `CHANGELOG.md`
6. commit

## manual schema download

```bash
curl -fsSL https://netbox.example.com/api/schema/?format=json \
  -H "Authorization: Token YOUR_TOKEN" \
  -o scripts/openapi-schema.json
```

## generator options

we use openapi generator with the `rust` generator and set `packageName`,
`packageVersion` and `useSingleRequestParameter`. to customize further, edit the
`--additional-properties` line in `scripts/generate.sh`.

see https://openapi-generator.tech/docs/generators/rust

## environment variables

| variable | default | description |
|----------|---------|-------------|
| `NETBOX_URL` | `http://localhost:8000` | netbox instance url |
| `NETBOX_TOKEN` | (none) | api token for authenticated schema access |
| `OPENAPI_GENERATOR_VERSION` | `v6.6.0` | openapi-generator docker tag |
| `OPENAPI_GENERATOR_IMAGE` | `openapitools/openapi-generator-cli:${VERSION}` | full docker image |
| `SKIP_IDEMPOTENCY` | (unset) | set to `1` to skip idempotency check in regen.sh |

## local release script

run the local release checklist with:

```bash
./scripts/release_local.sh
```

set `SKIP_COVERAGE=1` to skip coverage.

notes:
- `netbox-openapi` must be published before `netbox`
- the script packages `netbox` with `--no-verify` because the dependency is not on crates.io yet

## golden output tests

run the cli golden output tests:

```bash
NETBOX_URL=http://localhost:8000 NETBOX_TOKEN=... cargo test -p netbox-cli --test golden -- --ignored
```

to update golden files when output intentionally changes:

```bash
UPDATE_GOLDEN=1 NETBOX_URL=... NETBOX_TOKEN=... cargo test -p netbox-cli --test golden -- --ignored
```

golden files are stored in `crates/netbox-cli/tests/golden/`.

## local assurance script

run the local assurance checks with:

```bash
./scripts/run_assurance.sh
```

this runs:
- `cargo doc --workspace --all-features --no-deps`
- `cargo llvm-cov --workspace --all-features --ignore-filename-regex 'crates/netbox-openapi' --fail-under-lines 75`
- `./scripts/run_smoke.sh`
- `./scripts/run_cli_smoke.sh`

requirements:
- `cargo-llvm-cov` installed
- `NETBOX_TOKEN` set for smoke tests

## local static analysis script

run the static checks with:

```bash
./scripts/run_static.sh
```

this runs:
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo audit`
- `cargo +nightly miri test`

requirements:
- `cargo-audit` installed
- `miri` component installed
- nightly toolchain available for miri
