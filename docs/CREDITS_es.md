[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | **Español** | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Créditos

Este es el port para Samsung MT6789 del módulo KernelSU `overclock_mt6789`, compartido bajo GPL-2.0 (ver [`LICENSE`](../LICENSE)). Gracias a todos los que aparecen abajo.

## Autores

| Autor | Contribución | Fuente |
|---|---|---|
| **Anomali1304** y colaboradores | Módulo original para el POCO M5 (`rock`, Linux 5.10): enfoque de tabla OPP de GPU y LUT de `cpufreq-hw`, diseño de parámetros | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Port del módulo a Linux 6.12 | [Basado en UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Empaquetado zip para KernelSU, `kopatch`, pruebas en el Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Port para Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Contribuciones del port de Samsung

- Comprobación de varios modelos y de One UI 9
- Perfil de CRC del kernel y `extra_crcs.map`
- Reescritura de `vermagic` para un `.ko` válido en varios modelos
- Perfil por defecto y cálculo de voltaje por chip
- Correcciones, etiquetas y valores por defecto de la WebUI

## Componentes de la plataforma

- **Samsung:** kernel Galaxy 6.12, módulos vendor y [fuentes GPLv2](https://opensource.samsung.com)
- **MediaTek:** controladores de plataforma MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** framework de módulos y host de la WebUI
- **Android / AOSP:** toolchain, sistema de compilación y manifiesto GKI

## Aviso de licencia del upstream

Este es el aviso del repositorio upstream:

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

Este repositorio incluye el texto completo de GPL-2.0 en [`LICENSE`](../LICENSE), no solo el aviso anterior.
