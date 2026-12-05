# Device profiles

One JSON file = one device shape. Profiles replace form-factor-specific code, so adding "TV" or
"fold" does not touch supervisor code.

The pattern comes from Cuttlefish, which keeps `config_phone.json`, `config_tablet.json`,
`config_tv.json`, and `config_wear.json` with the same structure and only different values.

## Schema

| Key | Type | Required | Meaning |
|---|---|---|---|
| `name` | string | yes | must match the file name without `.json`, using lowercase letters, digits, `-` or `_` |
| `description` | string | no | one sentence, for humans |
| `display.width` | int | yes | logical width in pixels |
| `display.height` | int | yes | logical height in pixels |
| `display.dpi` | int | yes | logical density |
| `display.refresh` | int | yes | refresh rate reported to SurfaceFlinger |
| `resources.vcpus` | int | yes | number of guest vCPUs |
| `resources.memory_mb` | int | yes | guest RAM, in MB |
| `gpu_mode` | enum | yes | `host`, `guest`, or `none` |
| `snapshot_ok` | bool | yes | whether this profile allows snapshot |

## Rules

1. **`name` must match the file name.** The `tablet` profile may only live in
   `profiles/tablet.json`. The name uses lowercase letters, digits, `-` or `_`, so `pixel_8`
   and `tv-4k` are valid names.
2. **`snapshot_ok: true` is only valid when `gpu_mode` is `guest`.** crosvm and Cuttlefish
   reject accelerated graphics combined with snapshot
   ([ADR-0005](../docs/adr/0005-snapshot-as-separate-mode.md)). `snapshot.json` is the only
   profile that meets this.
3. **Profiles must not store host paths.** There is no key for shared folders, ports, or image
   locations; all of it comes from CLI options. A profile with a path in it breaks as soon as it
   moves to another machine.
4. **Values are a contract.** Changing `phone.json` changes the display for every user on the
   default profile, so a value change counts as a behavior change and is recorded in the
   CHANGELOG.

## Mapping to boot properties

Each key is passed to the guest as an `androidboot.serapis_*` property:

| Profile | Property |
|---|---|
| `display.width` | `serapis_width` |
| `display.height` | `serapis_height` |
| `display.dpi` | `serapis_dpi` |
| `display.refresh` | `serapis_refresh` |
| `gpu_mode` | `serapis_gpu_mode` |
| `name` | `serapis_profile` |
| `snapshot_ok` | `serapis_snapshot_ok` |

`resources.vcpus` and `resources.memory_mb` are not passed to the guest as properties; the
supervisor uses them when building the crosvm arguments.

Property contract details are in [boot-properties](../docs/reference/boot-properties.md).
