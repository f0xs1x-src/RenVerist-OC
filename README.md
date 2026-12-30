# RenVerist

GPU and CPU overclocking for Samsung MediaTek MT6789 (Helio G99) phones on One UI 9 and Linux 6.12, packaged as a KernelSU module. Clocks are applied live from a WebUI.

> [!WARNING]
> This module force-loads kernel code that writes to live kernel structures and hardware registers. It can cause hangs, reboots, data loss, overheating or a bootloop. Use it at your own risk.

## Supported devices

| Model | Device | Status |
|---|---|---|
| `SM-A075*` | Galaxy A07 4G | Tested |
| `SM-A155*` | Galaxy A15 4G | Untested |
| `SM-A165*` | Galaxy A16 4G | Untested |
| `SM-A175*` | Galaxy A17 4G | Untested |
| `SM-A245*` | Galaxy A24 4G | Untested |

Development target: `SM-A075F`, build `A075FXXS7DZK3`, kernel `6.12.69-android16-6-abA075FXXS7DZK3-4k`.

All clock and voltage figures come from a single A07 unit. Other devices share the SoC and vendor drivers, but not necessarily the same DVFS tables, voltage margins or thermal policy.

## Installation

1. Download `oc_mt6789_g99_ksu.zip` from a release or a CI run.
2. In KernelSU Manager, open **Modules > Install from storage** and select the zip.
3. Reboot.
4. Open the module's WebUI from KernelSU Manager.

The installer checks the model and One UI version, then patches the bundled `.ko` for the running kernel. The patch is repeated at boot if the kernel changes.

With temporary root, run it again after a full reboot. A soft reboot keeps root:

```sh
su -c "/data/adb/ksud soft-reboot"
```

## Usage

| Control | Behavior |
|---|---|
| GPU | Pick a preset or enter 1000-1700 MHz, then **Apply GPU** |
| CPU | Pick little and big cluster presets, then **Apply CPU** |
| Apply on boot | Reapplies the saved profile after each boot |
| Restore stock | Returns to stock clocks for the current boot |
| Advanced presets | Unlocks the clocks listed below |

A clock is saved only after it applies successfully.

### Clock ranges

| | Default | Standard | Advanced |
|---|---|---|---|
| GPU | 1.1 GHz | 1.0-1.6 GHz | up to 1.7 GHz |
| CPU little | 2.1 GHz | 2.0-2.6 GHz | 2.7, 2.8 GHz |
| CPU big | 2.3 GHz | 2.2-2.5 GHz | 2.55 GHz |

Stock clocks on the A07 are 1.003 GHz (GPU) and 2.0 / 2.2 GHz (little / big).

### Turning Advanced presets off

- The WebUI lowers any Advanced selection to the highest standard clock. This does not change the running clocks until you press **Apply**.
- If the saved boot profile contains an Advanced clock, boot apply uses a tested fallback instead: GPU capped at 1.6 GHz and CPU at 2.1 / 2.3 GHz. The saved profile is not modified.

> [!CAUTION]
> Do not combine GPU 1.5 GHz or higher with CPU 2.4 GHz or higher under sustained load. GPU 1.6 GHz with CPU 2.4 / 2.5 GHz hard-reset the test unit within about 7 seconds. All of these are standard presets, so the WebUI allows the combination.

## Configuration

Settings are stored as `KEY=VALUE` pairs in `config/config.prop` inside the module directory (usually `/data/adb/modules/oc_mt6789_g99/`).

| Key | Purpose |
|---|---|
| `AUTO_APPLY` | Master switch for boot apply |
| `AUTO_GPU`, `AUTO_CPU` | Which side is applied at boot |
| `ADVANCED_PRESETS` | Allows Advanced clocks at boot |
| `GPU_TARGET_KHZ` | GPU clock |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU clocks, rounded to 50 MHz |
| `GPU_VOLT_OFFSET_RAW` | GPU voltage trim, -2500 to +6250 |
| `CPU_VOLT_OFFSET_RAW` | Little-cluster voltage trim, -5000 to +5000 |
| `GPU_FAULT_GUARD` | Restores stock if Mali faults appear after an apply |

Accepted models and the One UI check are defined in `config/device_profile.prop`.

## Voltage

Raw voltage units are 10 uV (`80625` = 806.25 mV).

- **GPU:** derived from the chip's AVS-trimmed table, about 50 mV per 100 MHz above 1.1 GHz, capped at 75 mV per 100 MHz for steeper chips.
- **CPU little:** derived from the chip's CPU LUT and written once per clock step.
- **CPU big:** kept at stock.

To undervolt the GPU, lower `GPU_VOLT_OFFSET_RAW` by 625 at a time, stress-test for 10-15 minutes and check `dmesg` for Mali faults. After the first fault, go back two steps. Keep `AUTO_APPLY=0` while testing.

Estimated GPU power at full load, relative to stock:

| Clock | 1.1 | 1.2 | 1.3 | 1.4 | 1.5 | 1.6 | 1.7 GHz |
|---|---|---|---|---|---|---|---|
| Power | 1.2x | 1.5x | 1.8x | 2.2x | 2.6x | 3.1x | 3.6x |

These are calculated from voltage and clock, not measured. For daily use, 1.1-1.2 GHz is recommended.

## Diagnostics and recovery

```sh
M=/data/adb/modules/oc_mt6789_g99
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore one side
su -c "sh $M/scripts/selftest.sh"            # read-only checks
su -c "sh $M/scripts/selftest.sh apply"      # apply, record, restore
su -c "sh $M/scripts/selftest.sh watch 60"   # record during a workload
```

- A successful apply reports `OK:` in `gpu_oc_result` and `cpu_oc_result`.
- If the phone does not stay up for 180 seconds after a boot apply, `AUTO_APPLY` is set to `0`.
- After two failed load attempts the module stops loading. Fix the cause, then delete `state/boot_attempts`.
- The loaded `.ko` cannot be unloaded. Disable the module and reboot to remove it.

## Building

Run the **Build (Samsung MT6789 / One UI 9 / Linux 6.12)** workflow with your phone's `uname -r` as `kernel_release`. It builds the kernel module, `kopatch` and the WebUI, and uploads a flashable zip.

Manual build against a prepared kernel tree (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Add any new kernel symbol used by the module to `config/Module.symvers`.

## Documentation

- [`ksu_module/README.md`](ksu_module/README.md): module internals
- [`PORT_NOTES_MT6789.md`](PORT_NOTES_MT6789.md): test data and engineering notes (Indonesian)
- [`CREDITS.md`](CREDITS.md): attribution

## Bug reports

Open a GitHub issue or contact [@f0xs1xsrc](https://t.me/f0xs1xsrc). Include the model, One UI build, `uname -r`, module version, `verify.sh` output, the last 80 lines of `load.log`, the `cpu_lut_table` dump and the steps to reproduce.

## License

GPL-2.0. See [`LICENSE`](LICENSE). Samsung kernel sources are available from the [Samsung Open Source Release Center](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
