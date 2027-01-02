**English** | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Module internals

The contents of the KernelSU module. The bundled `overclock_mt6789.ko` is shipped unpatched and is patched on the phone. For usage, see the [main README](../README.md).

## Layout

| Path | What it does |
|---|---|
| `customize.sh` | Device check, `.ko` patching and config migration at install |
| `service.sh` | Loads everything at boot |
| `uninstall.sh` | Restores stock and cleans up the module files |
| `scripts/apply_oc.sh` | Applies the GPU/CPU profile |
| `scripts/restore_oc.sh` | Puts stock clocks back |
| `system/bin/gpuvolt` | Works out the GPU voltage (built from Rust in `system/bin/src/gpuvolt` with Cargo) |
| `scripts/oc_lib.sh` | Shared variables and helpers |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnostics |
| `config/config.prop` | Clocks, voltage and boot settings |
| `config/device_profile.prop` | Allowed models and One UI version |
| `config/extra_crcs.map` | Fallback CRCs for symbols no device module imports |
| `system/bin/kopatch` | Patches CRCs and `vermagic` |
| `system/bin/src/` | Source for `kopatch` and `gpuvolt`, not shipped |
| `webroot/` | Built WebUI |
| `state/` | Runtime state and logs |

## Installation

1. Checks your model and One UI major version. If `EXPECTED_MODELS` is missing or empty, the device is rejected.
2. Collects symbol CRCs from `/system_dlkm/lib/modules`, `/vendor/lib/modules` and `/vendor_dlkm/lib/modules`. `extra_crcs.map` only fills the gaps.
3. Patches the CRCs and rewrites `vermagic` to match `uname -r`. Installation stops if any symbol has no CRC.
4. Handles older builds: unloads them if it can (otherwise asks you to reboot), disables duplicate module folders and removes stray copies.
5. Carries over your own choices from the old `config.prop` (clocks, boot switches, voltage trim). Steps and safety limits always come from the new file.

## Boot

1. Checks the device again and re-patches if the kernel changed.
2. Waits for Android and `gpufreqv2`.
3. Loads the module. After two failed tries it stops.
4. Runs `apply_oc.sh`, which only applies if `AUTO_APPLY=1`.

With `ADVANCED_PRESETS=0`, a boot apply that finds an Advanced clock falls back to a safer one. The config file isn't touched. Running `gpu` or `cpu` by hand skips this fallback.

## How applying works

- GPU clocks ramp up in 100 MHz steps and land on the exact target.
- CPU clocks ramp up in 50 MHz steps and land on the exact target. Each step writes the clock and little cluster voltage together, then turns the voltage writer off.
- Hard ceilings are enforced for the GPU and both CPU clusters.
- `applied_state` is tied to the loaded module, so the same values are not written twice.

## Manual use

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibility

A patched CRC doesn't mean the kernel struct layouts match. A different kernel build can still crash the phone, so keep a recovery method ready.
