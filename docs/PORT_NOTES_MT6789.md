**English** | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Engineering notes: Samsung MT6789 (One UI 9 / Linux 6.12)

This document describes the internal workings. For usage, see [`README.md`](README.md).

## One `.ko` for several models

The same `overclock_mt6789.ko` covers every supported model because it is adjusted on the phone:

- Drivers (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) are found by symbol name, not fixed addresses.
- `kopatch` rewrites `vermagic` to match the phone's `uname -r`.
- CRCs come from the modules on the phone. `config/extra_crcs.map` fills the gaps.
- If a CRC is still missing, patching fails instead of skipping the check.
- The module has both the basic and the extended version table, so `kopatch` reports each imported symbol twice (67 symbols, 134 entries).

Things that can differ per device: DVFS/OPP tables, AVS, power table and thermal policy. `patch_em_table()` only changes the top state's frequency (not `power`/`cost`) and doesn't restore it on unload.

`config/Module.symvers` is only for modpost at build time. Its CRCs get replaced at install.

## Checking a new device

1. Run `scripts/verify.sh`. `state/load.log` should show `re-patched OK` or `module: loaded`.
2. Dump `cpu_lut_table`: both `sw_freq(RAM)` and `hw_freq(MMIO)` should be `OK`.
3. Dump `gpu_signed_opp_table` to see the chip's own voltages.
4. With `AUTO_APPLY=0`, apply one step by hand while watching `dmesg` and temperature.

Parameters are in `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Row 0 is skipped because a live OC overwrites it.
- The step follows the chip's curve, with a lower and upper limit.
- The result is rounded up to the PMIC step (625 raw, 1 raw = 10 uV).
- Without a runtime table, it falls back to the stock snapshot against the vendor anchors.

## CPU

`apply_oc.sh` raises clocks step by step. Each step writes the clock and little cluster voltage in one LUT update, then the writer is turned off.

- **Little:** voltage comes from LUT rows 1 and 3.
- **Big:** stays at stock voltage. `vproc12` is handled by EEM/MCUPM, so the LUT voltage field does nothing there.

## Known limits

- No `/dev/mem` or EEM/phyvolt interface, so USRAM/EEM tables and big cluster voltage can't be tuned.
- The stock thermal policy can still pull clocks down when the phone gets hot.
- Don't leave `CPU_VOLT_WRITE_ENABLE=1` on. Repeated writes can corrupt the LUT until you fully power off.
- The LUT voltage field (bits 28:12) isn't verified in source.

## Cluster stuck below target

cpufreq recalculates `policy->max` from QoS requests. A request still sitting on the old stock top can hold a cluster one step below the OC clock.

- The module only moves requests left on the old limit. Your own locks and thermal limits are left alone.
- Turn this off with `CPU_GUARD_STALE_TOP=0`.
- The old behavior that forces `policy->max` is `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

If both look normal and the cluster still drops, the limit is in firmware. Include the `cpu_limits` output and `dmesg | grep overclock_mt6789` in your report.

## Temproot

A full reboot drops root until you run temproot again. A soft reboot (`/data/adb/ksud soft-reboot`) keeps root and your active OC.
