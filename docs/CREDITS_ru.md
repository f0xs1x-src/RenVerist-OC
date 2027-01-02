[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | **Русский** | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# Благодарности

Это порт модуля KernelSU `overclock_mt6789` для Samsung MT6789, распространяемый под GPL-2.0 (см. [`LICENSE`](../LICENSE)). Спасибо всем, кто перечислен ниже.

## Авторы

| Автор | Вклад | Источник |
|---|---|---|
| **Anomali1304** и участники | Оригинальный модуль для POCO M5 (`rock`, Linux 5.10): подход с таблицей OPP GPU и LUT `cpufreq-hw`, дизайн параметров | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Порт модуля на Linux 6.12 | [На базе UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Упаковка zip для KernelSU, `kopatch`, тестирование на Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Порт для Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Вклад порта Samsung

- Проверка устройства для нескольких моделей и One UI 9
- Профиль CRC ядра и `extra_crcs.map`
- Перезапись `vermagic` для общего `.ko` на разные модели
- Профиль по умолчанию и расчёт напряжения для каждого чипа
- Исправления WebUI, подписи и значения по умолчанию

## Компоненты платформы

- **Samsung:** ядро Galaxy 6.12, вендорные модули и [исходники GPLv2](https://opensource.samsung.com)
- **MediaTek:** платформенные драйверы MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** фреймворк модулей и хост WebUI
- **Android / AOSP:** тулчейн, система сборки и манифест GKI

## Лицензионное уведомление апстрима

Вот уведомление из апстрим-репозитория:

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

В этом репозитории есть полный текст GPL-2.0 в [`LICENSE`](../LICENSE), а не только уведомление выше.
