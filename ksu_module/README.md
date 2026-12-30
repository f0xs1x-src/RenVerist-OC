# Module internals

Contents of the KernelSU module. The bundled `oc_mt6789.ko` ships unpatched and is patched on the device. For usage and limits, see the [top-level README](../README.md).

## Layout

| Path | Purpose |
|---|---|
| `customize.sh` | Device check, `.ko` patching and config migration at install |
| `service.sh` | Boot-time loader |
| `uninstall.sh` | Restores stock and removes module files |
| `scripts/apply_oc.sh` | Applies the GPU/CPU profile |
| `scripts/restore_oc.sh` | Restores stock clocks |
| `scripts/gpu_auto_volt.sh` | Derives GPU voltage |
| `scripts/oc_lib.sh` | Shared helpers |
| `scripts/verify.sh`, `selftest.sh` | Diagnostics |
| `config/config.prop` | Clocks, voltage and boot settings |
| `config/device_profile.prop` | Allowed models and One UI version |
| `config/extra_crcs.map` | CRCs not found in vendor modules |
| `system/bin/kopatch` | Patches CRCs and `vermagic` |
| `bin/` | `kopatch` source, not shipped |
| `webroot/` | Built WebUI |
| `state/` | Runtime state and logs |

## Installation

1. Check the model and One UI major version. A missing or empty `EXPECTED_MODELS` rejects the device.
2. Collect symbol CRCs from `/vendor/lib/modules` and `/vendor_dlkm/lib/modules`, plus `extra_crcs.map`.
3. Patch the CRCs and rewrite `vermagic` to `uname -r`. Symbols without a CRC are resolved by name (`--prune-missing`).
4. Handle older builds: unload if possible (otherwise request a reboot), disable duplicate module folders and remove stray copies.
5. Migrate settings from the previous `config.prop`. Safety ceilings are never carried over.

## Boot

1. Check the device again and re-patch if the kernel changed.
2. Wait for Android and `gpufreqv2`.
3. Load the module. After two failed attempts, stop trying.
4. Run `apply_oc.sh`, which applies only when `AUTO_APPLY=1`.

With `ADVANCED_PRESETS=0`, a boot apply that finds GPU above 1.6 GHz, little above 2.6 GHz or big above 2.5 GHz falls back to at most GPU 1.6 GHz and CPU 2.1 / 2.3 GHz. The config file is not changed. Manual `gpu` and `cpu` runs skip this fallback.

## Apply behavior

- GPU transitions ramp in 100 MHz steps and end on the exact target.
- CPU targets are rounded down to 50 MHz. Each step writes clock and little-cluster voltage together, then disables the voltage writer.
- Hard ceilings: GPU 1.7 GHz, little 2.8 GHz, big 2.55 GHz.
- `applied_state` is tied to the loaded module instance and prevents redundant writes.

## Manual use

```sh
M=/data/adb/modules/oc_mt6789_g99
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibility

A patched CRC does not guarantee matching kernel struct layouts. A different kernel build can crash the device, so keep a recovery path available.
