[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | **繁體中文** | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# 致謝

這是 KernelSU 模組 `overclock_mt6789` 的 Samsung MT6789 移植版，以 GPL-2.0 釋出（見 [`LICENSE`](../LICENSE)）。感謝以下所有人。

## 作者

| 作者 | 貢獻 | 來源 |
|---|---|---|
| **Anomali1304** 及貢獻者 | 適用於 POCO M5（`rock`，Linux 5.10）的原始模組：GPU OPP 表與 `cpufreq-hw` LUT 作法、參數設計 | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | 將模組移植到 Linux 6.12 | [基於 UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip 打包、`kopatch`、在 Galaxy A15 上測試 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 移植 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung 移植版的貢獻

- 多機型與 One UI 9 裝置檢查
- 核心 CRC 設定檔與 `extra_crcs.map`
- 改寫 `vermagic`，做出跨機型通用的 `.ko`
- 預設設定檔與依晶片推算電壓
- WebUI 修正、標籤與預設值

## 平台元件

- **Samsung:** Galaxy 核心 6.12、vendor 模組與 [GPLv2 原始碼](https://opensource.samsung.com)
- **MediaTek:** MT6789 平台驅動程式（`gpufreq`、GED、`cpufreq-hw`、MFGPLL）
- **KernelSU:** 模組框架與 WebUI 宿主
- **Android / AOSP:** 工具鏈、建置系統與 GKI manifest

## 上游授權聲明

以下是上游儲存庫的聲明：

> This project builds and packages Linux kernel sources and out-of-tree kernel
> modules, which are themselves licensed GPL-2.0. The build scripts, stage
> definitions, and CI configuration in this repository are likewise distributed
> under the terms of the GNU General Public License, version 2, as published by
> the Free Software Foundation.
>
> The full license text is available at:
> <https://www.gnu.org/licenses/old-licenses/gpl-2.0.html>
>
> Individual components (the kernel source pulled by `stages/10-download.sh`,
> KernelSU / KernelSU-Next / ReSukiSU, SUSFS, vendor MediaTek modules) retain
> their own upstream licenses — see each project's own repository for details.

本儲存庫在 [`LICENSE`](../LICENSE) 中附上完整的 GPL-2.0 條文，而不只是上面的聲明。
