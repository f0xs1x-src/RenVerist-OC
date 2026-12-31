[English](../CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | **Deutsch** | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Mitwirkende

Samsung-MT6789-Port des KernelSU-Moduls `overclock_mt6789`, unter GPL-2.0 (siehe [`LICENSE`](../LICENSE)). Danke an alle.

## Autoren

| Autor | Beitrag |
|---|---|
| **Anomali1304** and contributors ([Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0)) | Ursprüngliches Modul für POCO M5 |
| **Lemon UI ROM** ([UltraLemon based](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates)) | Port auf Linux 6.12 |
| **mylove90** ([UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0)) | KernelSU-ZIP, `kopatch`, Tests auf dem Galaxy A15 |
| **f0xs1x-src** ([GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc)) | Samsung-G99-Port: Multi-Modell-Prüfung, CRC-Profil, `vermagic`, Spannung pro Chip, WebUI-Fixes |

## Plattform-Komponenten

Samsung (Kernel und GPLv2-Quellen), MediaTek (MT6789-Treiber), KernelSU, Android/AOSP.

## Lizenzhinweis des Originals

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
