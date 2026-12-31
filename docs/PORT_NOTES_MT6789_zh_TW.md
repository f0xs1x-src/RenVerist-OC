[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | **繁體中文** | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技術筆記: Samsung MT6789

內部運作原理。用法見 [README](README_zh_TW.md).

## 一個 `.ko` 支援多機型

- 驅動以符號名稱尋找。
- `kopatch` 在手機上改寫 `vermagic` 與 CRC，缺少的取自 `config/extra_crcs.map` 或依名稱解析。
- OPP、AVS、功耗表與溫控可能不同。`patch_em_table()` 只改最高檔頻率，且不會還原。

## 驗證新裝置

執行 `verify.sh`，確認 `cpu_lut_table` 為 `OK`，匯出 `gpu_signed_opp_table`，以 `AUTO_APPLY=0` 手動套用一階並觀察 `dmesg` 與溫度。

## 電壓

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

忽略第 0 列，結果向上取整到 625。小核取自 LUT 第 1、3 列；大核由 EEM/MCUPM 管理，維持原廠。

## 已知限制

- 無法調整大核電壓與 USRAM/EEM 表。
- 原廠溫控仍可能降頻。
- 不要長期設 `CPU_VOLT_WRITE_ENABLE=1`，LUT 可能損壞，需完全關機。
- LUT 電壓欄位（位元 28:12）尚未在原始碼中驗證。

## 叢集卡在目標以下

舊的 QoS 請求可能限制叢集。模組只移動停在舊原廠上限的請求（`CPU_GUARD_STALE_TOP=0` 關閉，`CPU_GUARD_FORCE_MAX=1` 舊模式）。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

數值正常仍降頻，代表限制在韌體。

## Temproot

完整重開會失去 root；軟重開（`/data/adb/ksud soft-reboot`）保留 root 與超頻。
