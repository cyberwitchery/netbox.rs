# compatibility

maps `netbox.rs` releases to the NetBox upstream versions they are tested against.
the integration CI pins to a specific patch release; compatibility across the minor
series is inferred from the absence of breaking api changes in that range.

| netbox.rs | netbox  | notes                                |
|-----------|---------|--------------------------------------|
| main      | 4.7.x   | CI pinned to v4.7.7                  |
| 0.14.0    | 4.7.x   | CI pinned to v4.7.7                  |
| 0.13.0    | 4.7.x   | CI pinned to v4.7.4                  |
| 0.12.2    | 4.7.x   | CI pinned to v4.7.4                  |
| 0.12.1    | 4.7.x   | CI pinned to v4.7.4                  |
| 0.12.0    | 4.7.x   | CI pinned to v4.7.4                  |
| 0.11.0    | 4.7.x   | CI pinned to v4.7.3                  |
| 0.10.1    | 4.7.x   | CI pinned to v4.7.2                  |
| 0.10.0    | 4.7.x   | CI pinned to v4.7.2                  |
| 0.9.1     | 4.7.x   | CI pinned to v4.7.1                  |
| 0.9.0     | 4.7.x   | CI pinned to v4.7.0                  |
| 0.8.0     | 4.6.x   | CI pinned to v4.6.8                  |
| 0.7.0     | 4.6.x   | CI pinned to v4.6.3                  |
| 0.6.0     | 4.6.x   | CI pinned to v4.6.2                  |
| 0.5.x     | 4.6.x   | CI pinned to v4.6.0                  |
| 0.4.0     | 4.5.x   | CI pinned to v4.5.9                  |
| 0.3.2-0.3.3 | 4.4.x | CI pinned to v4.4.2                  |
| ≤ 0.3.1   | 4.4.x   | no integration CI yet                |

older client releases have not been retroactively tested.

the authoritative pin lives in `.github/workflows/integration.yml`. update the
`main` row when the pin changes; rename it to the released version when a
release is cut, then start a fresh `main` row.
