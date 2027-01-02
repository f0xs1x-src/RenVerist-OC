[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | **Français** | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Crédits

Ceci est le portage Samsung MT6789 du module KernelSU `overclock_mt6789`, partagé sous GPL-2.0 (voir [`LICENSE`](../LICENSE)). Merci à toutes les personnes ci-dessous.

## Auteurs

| Auteur | Contribution | Source |
|---|---|---|
| **Anomali1304** et contributeurs | Module original pour le POCO M5 (`rock`, Linux 5.10) : approche par table OPP GPU et LUT `cpufreq-hw`, conception des paramètres | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Portage du module vers Linux 6.12 | [Basé sur UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Empaquetage zip KernelSU, `kopatch`, tests sur le Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Portage Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Contributions du portage Samsung

- Vérification multi-modèle et One UI 9
- Profil CRC du noyau et `extra_crcs.map`
- Réécriture de `vermagic` pour un `.ko` commun à plusieurs modèles
- Profil par défaut et calcul de tension par puce
- Correctifs, libellés et valeurs par défaut de la WebUI

## Composants de la plateforme

- **Samsung:** noyau Galaxy 6.12, modules vendor et [sources GPLv2](https://opensource.samsung.com)
- **MediaTek:** pilotes de plateforme MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** framework de modules et hôte de la WebUI
- **Android / AOSP:** toolchain, système de build et manifeste GKI

## Avis de licence en amont

Voici l’avis du dépôt en amont :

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

Ce dépôt fournit le texte complet de la GPL-2.0 dans [`LICENSE`](../LICENSE), pas seulement l’avis ci-dessus.
