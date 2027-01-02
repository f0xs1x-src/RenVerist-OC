[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | **繁體中文** | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技術筆記：Samsung MT6789（One UI 9 / Linux 6.12）

本文件說明內部運作方式。使用方法請見 [`README_zh_TW.md`](README_zh_TW.md)。

## 一個 `.ko` 支援多個機型

同一個 `overclock_mt6789.ko` 涵蓋所有支援機型，因為它會在手機上調整：

- 驅動程式（`cpufreq-hw`、`gpufreq`、`fhctl`、GED）依符號名稱尋找，而非固定位址。
- `kopatch` 改寫 `vermagic`，使其符合手機的 `uname -r`。
- CRC 取自手機上的模組，缺漏由 `config/extra_crcs.map` 補齊。
- 若仍缺少某個 CRC，修補會直接失敗，而不是略過檢查。
- 模組同時具有 basic 與 extended 版本表，因此 `kopatch` 會將每個匯入符號回報兩次（67 個符號，134 筆項目）。

各裝置可能不同之處：DVFS/OPP 表、AVS、功耗表與溫控策略。`patch_em_table()` 只修改最高檔的頻率（不改 `power`/`cost`），卸載時也不會還原。

`config/Module.symvers` 僅供建置時的 modpost 使用，其中的 CRC 會在安裝時被取代。

## 檢查新裝置

1. 執行 `scripts/verify.sh`。`state/load.log` 應顯示 `re-patched OK` 或 `module: loaded`。
2. 匯出 `cpu_lut_table`：`sw_freq(RAM)` 與 `hw_freq(MMIO)` 都應為 `OK`。
3. 匯出 `gpu_signed_opp_table` 查看晶片本身的電壓。
4. 保持 `AUTO_APPLY=0`，手動套用一階，同時觀察 `dmesg` 與溫度。

參數位於 `/sys/module/overclock_mt6789/parameters/`。

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- 略過第 0 列，因為作用中的超頻會覆寫它。
- 步進依循晶片曲線，並設有上下限。
- 結果向上進位到 PMIC 步進（625 raw，1 raw = 10 uV）。
- 沒有執行期表格時，退回以原廠快照對照 vendor 錨點。

## CPU

`apply_oc.sh` 逐階提高時脈。每一階在一次 LUT 更新中同時寫入時脈與小核叢集電壓，接著關閉寫入器。

- **小核：**電壓取自 LUT 第 1 與第 3 列。
- **大核：**維持原廠電壓。`vproc12` 由 EEM/MCUPM 管理，LUT 電壓欄位在此沒有作用。

## 已知限制

- 沒有 `/dev/mem` 或 EEM/phyvolt 介面，因此無法調整 USRAM/EEM 表與大核叢集電壓。
- 手機發熱時，原廠溫控策略仍可能降頻。
- 不要讓 `CPU_VOLT_WRITE_ENABLE=1` 一直開啟。重複寫入可能損壞 LUT，直到完全關機才會恢復。
- LUT 電壓欄位（28:12 位元）未經原始碼驗證。

## 叢集卡在目標以下

cpufreq 會依 QoS 請求重新計算 `policy->max`。仍停在舊原廠上限的請求，可能讓某個叢集比超頻時脈低一階。

- 模組只移動停在舊上限的請求，你自行設定的鎖定與溫控限制保持不變。
- 可用 `CPU_GUARD_STALE_TOP=0` 關閉此功能。
- 強制 `policy->max` 的舊行為是 `CPU_GUARD_FORCE_MAX=1`。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

若兩者看起來正常但叢集仍掉頻，限制來自韌體。請在回報中附上 `cpu_limits` 輸出與 `dmesg | grep overclock_mt6789`。

## Temproot

完全重新開機後會失去 root，需重新執行 temproot。軟重啟（`/data/adb/ksud soft-reboot`）可保留 root 與目前的超頻。
