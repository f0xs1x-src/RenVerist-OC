[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | **繁體中文** | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# RenVerist

為搭載聯發科 MT6789（Helio G99）、執行 One UI 9 / Linux 6.12 的三星手機超頻 GPU 與 CPU。這是一個 KernelSU 模組，可直接在 WebUI 調整時脈。

> [!WARNING]
> 本模組會強制載入直接寫入核心結構與硬體暫存器的程式碼。可能當機、重開、資料遺失、過熱或卡開機。風險自負。

## 支援裝置

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC 與驅動相同，但 DVFS 表、電壓餘量與溫控可能不同，同型號的兩支手機也可能有差。

## 安裝

1. 從 release 或 CI 下載 `renverist-oc.zip`。
2. 在 KernelSU 管理器進入 **模組 > 從儲存空間安裝**，選擇該 zip。
3. 重新開機（使用 temproot 時軟重開即可）。
4. 開啟模組的 WebUI。

安裝程式會檢查機型與 One UI 版本，並修補 `.ko` 以符合你的核心。核心變更後開機時會重新修補。

## temproot 專用

在 temproot 模式下，更新與解除安裝的方法和一般 root 不同：

### 更新

1. 從 release 或 CI 下載 `renverist-oc-latest.zip`。
2. 在 KernelSU 管理器進入 **模組 > 從儲存空間安裝**，選擇要更新的 zip。
3. 先軟重開，完成後再**完整重開機**。
4. 重新取得 temproot，然後軟重開。

### 解除安裝

1. 在 KernelSU 管理器進入 **模組 > `RenVerist`**，停用後按解除安裝。
2. 先軟重開，完成後再**完整重開機**。
3. 重新取得 temproot，然後軟重開。

為什麼要這樣做？因為 Android 運作中無法替換或卸下核心模組（`.ko`），所以更新或解除安裝必須重開機。

## 使用方式

| 控制項 | 功能 |
|---|---|
| GPU | 選預設或輸入時脈，按 **Apply GPU** |
| CPU | 選小核與大核預設，按 **Apply CPU** |
| Apply on boot | 每次開機套用已儲存的設定 |
| Restore stock | 恢復原廠，直到下次套用或開機 |
| Advanced presets | 解鎖更高時脈 |

套用成功後才會儲存。

> [!CAUTION]
> 不要在長時間重負載下同時拉高 GPU 與 CPU。手機可能硬重置，WebUI 不會阻止你。

## 設定

設定位於 `config/config.prop`（通常在 `/data/adb/modules/renverist-oc/`）。

| 鍵 | 功能 |
|---|---|
| `AUTO_APPLY` | 開機套用總開關 |
| `AUTO_GPU`, `AUTO_CPU` | 開機套用哪一部分 |
| `ADVANCED_PRESETS` | 開機時允許進階時脈 |
| `GPU_TARGET_KHZ` | GPU 時脈 |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU 時脈，以 50 MHz 取整 |
| `GPU_VOLT_OFFSET_RAW` | GPU 電壓微調 |
| `CPU_VOLT_OFFSET_RAW` | 小核電壓微調 |
| `GPU_FAULT_GUARD` | 出現 Mali 錯誤即恢復原廠 |

允許的機型與 One UI 檢查在 `config/device_profile.prop`。

## 電壓

原始單位為 10 uV（`80625` = 806.25 mV）。GPU 與小核依你晶片的表計算，大核維持原廠。

想降壓？每次將 `GPU_VOLT_OFFSET_RAW` 減 625，壓力測試 10-15 分鐘並查看 `dmesg`。出錯就退兩階。測試時保持 `AUTO_APPLY=0`。日常建議用低預設。

## 診斷與復原

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
su -c "sh $M/scripts/selftest.sh"            # read-only checks
su -c "sh $M/scripts/selftest.sh apply"      # apply, record, restore
su -c "sh $M/scripts/selftest.sh watch 60"   # record while something is running
```

- 套用成功時 `gpu_oc_result` 與 `cpu_oc_result` 顯示 `OK:`。
- 開機套用後手機撐不到 180 秒，`AUTO_APPLY` 會設為 `0`。
- 載入失敗兩次後停止嘗試。修好後刪除 `state/boot_attempts`。
- 若 `.ko` 無法卸載，停用模組並重開。

## 編譯

執行 GitHub 的 **Build** 工作流程並在 `kernel_release` 填入 `uname -r`，或用準備好的核心原始碼（`CONFIG_KALLSYMS_ALL=y`）自行編譯：

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

新的核心符號要加到 `config/Module.symvers`。

## 更多文件

- [模組內部](ksu_module/README_zh_TW.md)
- [技術筆記](PORT_NOTES_MT6789_zh_TW.md)
- [致謝](CREDITS_zh_TW.md)

## 回報問題

開 GitHub issue 或聯絡 [@f0xs1xsrc](https://t.me/f0xs1xsrc)，附上機型、One UI 版本、`uname -r`、模組版本、`verify.sh` 輸出、`load.log` 最後 80 行、`cpu_lut_table` 與重現步驟。

## 授權

GPL-2.0，見 [`LICENSE`](../LICENSE)。三星核心原始碼在 [Samsung Open Source](https://opensource.samsung.com)。
