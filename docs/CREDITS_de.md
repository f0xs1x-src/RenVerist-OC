[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | **Deutsch** | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Mitwirkende

Dies ist der Samsung-MT6789-Port des KernelSU-Moduls `overclock_mt6789`, veröffentlicht unter GPL-2.0 (siehe [`LICENSE`](../LICENSE)). Danke an alle unten Genannten.

## Autoren

| Autor | Beitrag | Quelle |
|---|---|---|
| **Anomali1304** und Mitwirkende | Ursprüngliches Modul für das POCO M5 (`rock`, Linux 5.10): Ansatz mit GPU-OPP-Tabelle und `cpufreq-hw`-LUT, Parameterdesign | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Portierung des Moduls auf Linux 6.12 | [Basiert auf UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU-Zip-Paketierung, `kopatch`, Tests auf dem Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung-G99-Port | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Beiträge zum Samsung-Port

- Geräteprüfung für mehrere Modelle und One UI 9
- Kernel-CRC-Profil und `extra_crcs.map`
- Umschreiben von `vermagic` für eine modellübergreifende `.ko`
- Standardprofil und Spannungsableitung je Chip
- WebUI-Korrekturen, Beschriftungen und Standardwerte

## Plattformkomponenten

- **Samsung:** Galaxy-Kernel 6.12, Vendor-Module und [GPLv2-Quellen](https://opensource.samsung.com)
- **MediaTek:** MT6789-Plattformtreiber (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** Modul-Framework und WebUI-Host
- **Android / AOSP:** Toolchain, Build-System und GKI-Manifest

## Lizenzhinweis des Upstreams

Hier der Hinweis aus dem Upstream-Repo:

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

Dieses Repo enthält den vollständigen GPL-2.0-Text in [`LICENSE`](../LICENSE), nicht nur den Hinweis oben.
