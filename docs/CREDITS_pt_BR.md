[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | **Português (BR)** | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Créditos

Este é o port para Samsung MT6789 do módulo KernelSU `overclock_mt6789`, compartilhado sob GPL-2.0 (veja [`LICENSE`](../LICENSE)). Obrigado a todos listados abaixo.

## Autores

| Autor | Contribuição | Fonte |
|---|---|---|
| **Anomali1304** e colaboradores | Módulo original para o POCO M5 (`rock`, Linux 5.10): abordagem com tabela OPP da GPU e LUT do `cpufreq-hw`, design dos parâmetros | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Port do módulo para Linux 6.12 | [Baseado no UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Empacotamento zip do KernelSU, `kopatch`, testes no Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Port para Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Contribuições do port Samsung

- Checagem de vários modelos e da One UI 9
- Perfil de CRC do kernel e `extra_crcs.map`
- Reescrita do `vermagic` para um `.ko` válido em vários modelos
- Perfil padrão e cálculo de tensão por chip
- Correções, rótulos e padrões da WebUI

## Componentes da plataforma

- **Samsung:** kernel Galaxy 6.12, módulos vendor e [fontes GPLv2](https://opensource.samsung.com)
- **MediaTek:** drivers de plataforma MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** framework de módulos e host da WebUI
- **Android / AOSP:** toolchain, sistema de build e manifesto GKI

## Aviso de licença do upstream

Este é o aviso do repositório upstream:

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

Este repositório inclui o texto completo da GPL-2.0 em [`LICENSE`](../LICENSE), não apenas o aviso acima.
