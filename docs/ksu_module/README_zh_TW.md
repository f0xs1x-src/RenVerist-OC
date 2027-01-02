[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | **繁體中文** | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 模組內部說明

KernelSU 模組的內容。隨附的 `overclock_mt6789.ko` 以未修補狀態釋出，在手機上修補。使用方法請見[主要 README](../README_zh_TW.md)。

## 目錄結構

| 路徑 | 功能 |
|---|---|
| `customize.sh` | 安裝時檢查裝置、修補 `.ko` 並轉移設定 |
| `service.sh` | 開機時載入全部內容 |
| `uninstall.sh` | 還原原廠並清理模組檔案 |
| `scripts/apply_oc.sh` | 套用 GPU/CPU 設定檔 |
| `scripts/restore_oc.sh` | 還原原廠時脈 |
| `system/bin/gpuvolt` | 計算 GPU 電壓（以 Cargo 從 `system/bin/src/gpuvolt` 的 Rust 程式碼建置） |
| `scripts/oc_lib.sh` | 共用變數與輔助函式 |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | 診斷 |
| `config/config.prop` | 時脈、電壓與開機設定 |
| `config/device_profile.prop` | 允許的機型與 One UI 版本 |
| `config/extra_crcs.map` | 為裝置模組皆未匯入的符號提供備用 CRC |
| `system/bin/kopatch` | 修補 CRC 與 `vermagic` |
| `system/bin/src/` | `kopatch` 與 `gpuvolt` 的原始碼，不隨套件釋出 |
| `webroot/` | 建置好的 WebUI |
| `state/` | 執行狀態與日誌 |

## 安裝

1. 檢查機型與 One UI 主版本。若 `EXPECTED_MODELS` 缺少或為空，則拒絕該裝置。
2. 從 `/system_dlkm/lib/modules`、`/vendor/lib/modules` 與 `/vendor_dlkm/lib/modules` 收集符號 CRC。`extra_crcs.map` 只補缺漏。
3. 修補 CRC 並改寫 `vermagic` 以符合 `uname -r`。只要有符號缺少 CRC，安裝即停止。
4. 處理舊版本：能卸載就卸載（否則要求重新開機），停用重複的模組資料夾並刪除殘留副本。
5. 沿用舊 `config.prop` 中你自己的選擇（時脈、開機開關、電壓微調）。步進與安全限制一律取自新檔案。

## 開機

1. 再次檢查裝置，核心若有變更則重新修補。
2. 等待 Android 與 `gpufreqv2`。
3. 載入模組，失敗兩次後停止嘗試。
4. 執行 `apply_oc.sh`，僅在 `AUTO_APPLY=1` 時套用。

當 `ADVANCED_PRESETS=0`，開機套用若發現 Advanced 時脈，會退回較安全的時脈。設定檔不會更動。手動執行 `gpu` 或 `cpu` 會略過此退回機制。

## 套用原理

- GPU 時脈以 100 MHz 為步進提高，並精確到達目標值。
- CPU 時脈以 50 MHz 為步進提高，並精確到達目標值。每一步同時寫入時脈與小核叢集電壓，接著關閉電壓寫入器。
- GPU 與兩個 CPU 叢集都設有硬性上限。
- `applied_state` 與已載入的模組綁定，相同的值不會寫入兩次。

## 手動使用

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 相容性

CRC 已修補不代表核心結構配置相符。不同的核心版本仍可能讓手機當機，請備好復原方式。
