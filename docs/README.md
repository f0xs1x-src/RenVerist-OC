**English** | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Overclock the GPU and CPU on Samsung phones running the MediaTek MT6789 (Helio G99), One UI 9 and Linux 6.12. It is a KernelSU module, and clocks can be changed at runtime from its WebUI.

> [!WARNING]
> This module force-loads kernel code that writes straight into live kernel structures and hardware registers. It may cause hangs, reboots, data loss, overheating or a bootloop. Use it at your own risk.

## Supported devices

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

They all share the same SoC and vendor drivers, but DVFS tables, voltage margins and thermal behavior can still differ. Even two units of the same model may behave differently.

## Installation

1. Download `renverist-oc.zip` from a release or a CI run.
2. In KernelSU Manager, go to **Modules > Install from storage** and pick the zip.
3. Reboot (on temproot, a soft reboot is fine).
4. Open the module's WebUI from KernelSU Manager.

The installer checks your model and One UI version, then patches the bundled `.ko` to match your kernel. If the kernel changes later, the module is patched again at boot.

## Temproot only

On temproot, updating and uninstalling work differently from a regular root setup:

### Update

1. Download `renverist-oc-latest.zip` from a release or a CI run.
2. In KernelSU Manager, go to **Modules > Install from storage** and pick the new zip.
3. Soft reboot, and once it's done, do a **full reboot**.
4. Get temproot again, then soft reboot.

### Uninstall

1. In KernelSU Manager, open **Modules > `RenVerist`**, disable it, then select uninstall.
2. Soft reboot, and once it's done, do a **full reboot**.
3. Get temproot again, then soft reboot.

These steps are required because the kernel module (`.ko`) cannot be replaced or removed while Android is running.

## Usage

| Control | What it does |
|---|---|
| GPU | Pick a preset or type your own clock, then select **Apply GPU** |
| CPU | Pick presets for the little and big clusters, then select **Apply CPU** |
| Apply on boot | Puts your saved profile back after every boot |
| Restore stock | Goes back to stock clocks until the next apply or boot |
| Advanced presets | Unlocks higher clocks |

A clock is only saved after it applies successfully.

> [!CAUTION]
> Avoid setting both GPU and CPU clocks high under heavy, sustained load. The phone can hard-reset, and the WebUI does not block that combination.

## Configuration

Settings live in `config/config.prop` (usually `/data/adb/modules/renverist-oc/`).

| Key | What it's for |
|---|---|
| `AUTO_APPLY` | Main switch for applying at boot |
| `AUTO_GPU`, `AUTO_CPU` | Which side gets applied at boot |
| `ADVANCED_PRESETS` | Allows Advanced clocks at boot |
| `GPU_TARGET_KHZ` | GPU clock |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU clocks |
| `GPU_VOLT_OFFSET_RAW` | GPU voltage trim |
| `CPU_VOLT_OFFSET_RAW` | Little cluster voltage trim |
| `GPU_FAULT_GUARD` | Goes back to stock if Mali faults show up after an apply |

Allowed models and the One UI check are set in `config/device_profile.prop`.

## Voltage

Raw voltage units are 10 uV (`80625` = 806.25 mV).

GPU and CPU little voltages are worked out from your own chip's tables, CPU big stays stock.

To undervolt the GPU, lower `GPU_VOLT_OFFSET_RAW` by 625 at a time, stress test for 10-15 minutes and check `dmesg` for Mali faults. If a fault appears, go back two steps. Keep `AUTO_APPLY=0` while testing. For daily use, the lower presets are recommended.

## Diagnostics and recovery

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

To diagnose problems, press **Action** on the module in your manager. It labels each check PASS, WARN or FAIL and saves a report to `Download/RenVerist/`. Attach that file to bug reports.

- A successful apply shows `OK:` in `gpu_oc_result` and `cpu_oc_result`.
- If the phone doesn't stay up for 180 seconds after a boot apply, `AUTO_APPLY` gets set to `0`.
- After two failed load attempts the module stops trying. Fix the problem, then delete `state/boot_attempts`.
- If the loaded `.ko` won't unload, disable the module and reboot.

## Building

Run the **Build** workflow on GitHub with your `uname -r` in `kernel_release`, or build it yourself against a prepared kernel tree (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

If the module starts using a new kernel symbol, add it to `config/Module.symvers`.

## More docs

- [Module internals](ksu_module/README.md)
- [Engineering notes](PORT_NOTES_MT6789.md)
- [Credits](CREDITS.md)

## Bug reports

Open a GitHub issue or contact [@f0xs1xsrc](https://t.me/f0xs1xsrc). Include your model, One UI build, `uname -r`, module version, `verify.sh` output, the last 80 lines of `load.log`, the `cpu_lut_table` dump and how to reproduce it.

## License

GPL-2.0, see [`LICENSE`](../LICENSE). Samsung's kernel sources are on the [Samsung Open Source Release Center](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
