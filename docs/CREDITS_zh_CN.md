[English](../CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | **简体中文** | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# 致谢

这是 KernelSU 模块 `overclock_mt6789` 的 Samsung MT6789 移植版，按 GPL-2.0 发布（见 [`LICENSE`](../LICENSE)）。感谢大家。

## 作者

| 作者 | 贡献 |
|---|---|
| **Anomali1304** and contributors ([Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0)) | 面向 POCO M5 的原始模块 |
| **Lemon UI ROM** ([UltraLemon based](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates)) | 移植到 Linux 6.12 |
| **mylove90** ([UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0)) | KernelSU zip 打包、`kopatch`、Galaxy A15 测试 |
| **f0xs1x-src** ([GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc)) | Samsung G99 移植：多机型检查、CRC 配置、`vermagic`、按芯片计算电压、WebUI 修复 |

## 平台组件

Samsung（内核与 GPLv2 源码）、MediaTek（MT6789 驱动）、KernelSU、Android/AOSP。

## 上游许可声明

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
