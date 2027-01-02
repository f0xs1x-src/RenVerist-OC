[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | **简体中文** | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技术笔记：Samsung MT6789（One UI 9 / Linux 6.12）

本文档说明内部工作原理。使用方法请见 [`README_zh_CN.md`](README_zh_CN.md)。

## 一个 `.ko` 适配多个机型

同一个 `overclock_mt6789.ko` 覆盖所有支持的机型，因为它会在手机上进行适配：

- 驱动（`cpufreq-hw`、`gpufreq`、`fhctl`、GED）按符号名查找，而不是固定地址。
- `kopatch` 改写 `vermagic`，使其匹配手机的 `uname -r`。
- CRC 取自手机上的模块，缺失部分由 `config/extra_crcs.map` 补齐。
- 如果仍缺少某个 CRC，补丁会直接失败，而不是跳过检查。
- 模块同时带有 basic 和 extended 版本表，因此 `kopatch` 会把每个导入符号报告两次（67 个符号，134 条记录）。

各设备可能不同的部分：DVFS/OPP 表、AVS、功耗表和温控策略。`patch_em_table()` 只修改最高档的频率（不改 `power`/`cost`），卸载时也不会恢复。

`config/Module.symvers` 仅供编译时的 modpost 使用，其中的 CRC 会在安装时被替换。

## 检查新设备

1. 运行 `scripts/verify.sh`。`state/load.log` 应显示 `re-patched OK` 或 `module: loaded`。
2. 导出 `cpu_lut_table`：`sw_freq(RAM)` 和 `hw_freq(MMIO)` 都应为 `OK`。
3. 导出 `gpu_signed_opp_table` 查看芯片自身的电压。
4. 保持 `AUTO_APPLY=0`，手动应用一档，同时观察 `dmesg` 和温度。

参数位于 `/sys/module/overclock_mt6789/parameters/`。

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- 跳过第 0 行，因为正在生效的超频会覆盖它。
- 步进遵循芯片曲线，并设有上下限。
- 结果向上取整到 PMIC 步进（625 raw，1 raw = 10 uV）。
- 没有运行时表时，回退为用原厂快照对照 vendor 锚点。

## CPU

`apply_oc.sh` 逐级提升频率。每一级在一次 LUT 更新中同时写入频率和小核簇电压，随后关闭写入器。

- **小核：**电压取自 LUT 第 1 行和第 3 行。
- **大核：**保持原厂电压。`vproc12` 由 EEM/MCUPM 管理，LUT 电压字段在此不起作用。

## 已知限制

- 没有 `/dev/mem` 或 EEM/phyvolt 接口，因此无法调整 USRAM/EEM 表和大核簇电压。
- 手机发热时，原厂温控策略仍可能降频。
- 不要让 `CPU_VOLT_WRITE_ENABLE=1` 一直开启。反复写入可能损坏 LUT，直到完全关机才能恢复。
- LUT 电压字段（28:12 位）未经源码验证。

## 簇卡在目标以下

cpufreq 会根据 QoS 请求重新计算 `policy->max`。仍停留在旧原厂上限的请求，可能让某个簇比超频频率低一档。

- 模块只移动停留在旧上限的请求，你自己设置的锁定和温控限制保持不变。
- 可用 `CPU_GUARD_STALE_TOP=0` 关闭此功能。
- 强制 `policy->max` 的旧行为是 `CPU_GUARD_FORCE_MAX=1`。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

如果两者看起来正常但簇仍掉频，限制来自固件。请在报告中附上 `cpu_limits` 输出和 `dmesg | grep overclock_mt6789`。

## Temproot

完全重启后会失去 root，需要重新运行 temproot。软重启（`/data/adb/ksud soft-reboot`）可保留 root 和当前超频。
