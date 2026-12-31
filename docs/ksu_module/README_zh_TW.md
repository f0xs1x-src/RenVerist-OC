[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | **繁體中文** | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 模組內部

內附的 `.ko` 未修補，會在手機上修補。用法見 [README](../README_zh_TW.md).

## 目錄結構

| 路徑 | 功能 |
|---|---|
| `customize.sh` | 檢查裝置、修補、轉移設定 |
| `service.sh` | 開機載入 |
| `uninstall.sh` | 恢復原廠並清理 |
| `scripts/apply_oc.sh`, `restore_oc.sh` | 套用或還原時脈 |
| `scripts/gpu_auto_volt` | 計算 GPU 電壓 |
| `scripts/oc_lib.sh` | 共用變數與函式 |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | 診斷 |
| `config/` | 設定、允許裝置、額外 CRC |
| `system/bin/kopatch` | 修補 CRC 與 `vermagic` |
| `webroot/`, `state/` | WebUI、狀態與記錄 |

## 安裝與開機

1. 檢查機型與 One UI，收集廠商模組與 `extra_crcs.map` 的 CRC，再修補。
2. 盡量卸載舊版、停用重複資料夾、轉移舊設定（安全上限除外）。
3. 開機時檢查、核心變更就重新修補、載入（最多失敗兩次），`AUTO_APPLY=1` 時套用。

## 套用過程

GPU 每次增加 100 MHz。CPU 向下取整到 50 MHz，每步同時寫入時脈與小核電壓。有硬性上限。

## 手動使用

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 相容性

CRC 相符不代表核心結構佈局一致，請備妥復原方法。
