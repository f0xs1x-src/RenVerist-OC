[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | **简体中文** | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技术笔记：Samsung MT6789

内部工作原理。用法见 [README](README_zh_CN.md)。

## 一个 `.ko` 适配多机型

- 驱动按符号名查找。
- `kopatch` 在手机上改写 `vermagic` 和 CRC，缺的来自 `config/extra_crcs.map` 或按名称解析。
- OPP、AVS、功耗表和温控可能不同。`patch_em_table()` 只改最高档频率，且不会还原。

## 验证新设备

运行 `verify.sh`，确认 `cpu_lut_table` 为 `OK`，导出 `gpu_signed_opp_table`，再以 `AUTO_APPLY=0` 手动应用一档，同时观察 `dmesg` 和温度。

## 电压

GPU：

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

忽略第 0 行，结果向上取整到 625。小核电压由 LUT 第 1、3 行推算；大核由 EEM/MCUPM 管理，保持原厂。

## 已知限制

- 无法调整大核电压和 USRAM/EEM 表。
- 原厂温控仍可能降频。
- 不要长期设 `CPU_VOLT_WRITE_ENABLE=1`，可能损坏 LUT，需完全关机才恢复。
- LUT 电压字段（位 28:12）尚未在源码中验证。

## 集群卡在目标以下

旧的 QoS 请求可能限制集群。模块只移动停在旧原厂上限的请求（`CPU_GUARD_STALE_TOP=0` 关闭，`CPU_GUARD_FORCE_MAX=1` 启用旧模式）。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

数值正常但仍降频，说明限制在固件里。

## 临时 root

完全重启会丢失 root；软重启（`/data/adb/ksud soft-reboot`）保留 root 和超频。
