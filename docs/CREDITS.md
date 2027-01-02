**English** | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Credits

This is the Samsung MT6789 port of the `overclock_mt6789` KernelSU module, shared under GPL-2.0 (see [`LICENSE`](../LICENSE)). Thank you to everyone listed below.

## Authors

| Author | Contribution | Source |
|---|---|---|
| **Anomali1304** and contributors | Original module for the POCO M5 (`rock`, Linux 5.10): GPU OPP table and `cpufreq-hw` LUT approach, parameter design | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Linux 6.12 port of the module | [UltraLemon based](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip packaging, `kopatch`, testing on the Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 port | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung port contributions

- Multi-model and One UI 9 device check
- Kernel CRC profile and `extra_crcs.map`
- `vermagic` rewriting for a cross-model `.ko`
- Default profile and per-chip voltage derivation
- WebUI fixes, labels and defaults

## Platform components

- **Samsung:** Galaxy kernel 6.12, vendor modules and [GPLv2 sources](https://opensource.samsung.com)
- **MediaTek:** MT6789 platform drivers (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** module framework and WebUI host
- **Android / AOSP:** toolchain, build system and GKI manifest

## Upstream license notice

Here's the notice from the upstream repo:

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

This repo ships the full GPL-2.0 text in [`LICENSE`](../LICENSE), not just the notice above.
