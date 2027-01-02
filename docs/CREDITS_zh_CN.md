[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | **简体中文** | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# 致谢

这是 KernelSU 模块 `overclock_mt6789` 的 Samsung MT6789 移植版，以 GPL-2.0 发布（见 [`LICENSE`](../LICENSE)）。感谢下列所有人。

## 作者

| 作者 | 贡献 | 来源 |
|---|---|---|
| **Anomali1304** 及贡献者 | 面向 POCO M5（`rock`，Linux 5.10）的原始模块：GPU OPP 表与 `cpufreq-hw` LUT 方案、参数设计 | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | 将模块移植到 Linux 6.12 | [基于 UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip 打包、`kopatch`、在 Galaxy A15 上测试 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 移植 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung 移植版的贡献

- 多机型与 One UI 9 设备检查
- 内核 CRC 配置与 `extra_crcs.map`
- 改写 `vermagic`，实现跨机型通用的 `.ko`
- 默认配置与按芯片推算电压
- WebUI 修复、标签与默认值

## 平台组件

- **Samsung:** Galaxy 内核 6.12、vendor 模块和 [GPLv2 源码](https://opensource.samsung.com)
- **MediaTek:** MT6789 平台驱动（`gpufreq`、GED、`cpufreq-hw`、MFGPLL）
- **KernelSU:** 模块框架与 WebUI 宿主
- **Android / AOSP:** 工具链、构建系统与 GKI manifest

## 上游许可声明

以下是上游仓库的声明：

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

本仓库在 [`LICENSE`](../LICENSE) 中附带完整的 GPL-2.0 文本，而不只是上面的声明。
