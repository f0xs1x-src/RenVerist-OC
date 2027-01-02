[English](CREDITS.md) | **Bahasa Indonesia** | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Kredit

Ini adalah port Samsung MT6789 dari modul KernelSU `overclock_mt6789`, dibagikan di bawah GPL-2.0 (lihat [`LICENSE`](../LICENSE)). Terima kasih kepada semua pihak di bawah ini.

## Pembuat

| Pembuat | Kontribusi | Sumber |
|---|---|---|
| **Anomali1304** dan kontributor | Modul asli untuk POCO M5 (`rock`, Linux 5.10): pendekatan tabel OPP GPU dan LUT `cpufreq-hw`, rancangan parameter | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Port modul ke Linux 6.12 | [Berbasis UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Paket zip KernelSU, `kopatch`, pengujian di Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Port Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Kontribusi port Samsung

- Pemeriksaan perangkat multi-model dan One UI 9
- Profil CRC kernel dan `extra_crcs.map`
- Penulisan ulang `vermagic` agar satu `.ko` bisa dipakai lintas model
- Profil bawaan dan perhitungan voltase per chip
- Perbaikan, label, dan nilai bawaan WebUI

## Komponen platform

- **Samsung:** kernel Galaxy 6.12, modul vendor, dan [source GPLv2](https://opensource.samsung.com)
- **MediaTek:** driver platform MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** framework modul dan host WebUI
- **Android / AOSP:** toolchain, sistem build, dan manifest GKI

## Pemberitahuan lisensi upstream

Berikut pemberitahuan dari repo upstream:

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

Repo ini menyertakan teks lengkap GPL-2.0 di [`LICENSE`](../LICENSE), bukan hanya pemberitahuan di atas.
