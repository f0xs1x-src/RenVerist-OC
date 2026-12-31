[English](../CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | **한국어** | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# 크레딧

KernelSU 모듈 `overclock_mt6789`의 Samsung MT6789 포트이며 GPL-2.0입니다([`LICENSE`](../LICENSE)). 모두 감사합니다.

## 제작자

| 제작자 | 기여 |
|---|---|
| **Anomali1304** and contributors ([Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0)) | POCO M5용 원본 모듈 |
| **Lemon UI ROM** ([UltraLemon based](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates)) | Linux 6.12 포팅 |
| **mylove90** ([UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0)) | KernelSU zip 패키징, `kopatch`, Galaxy A15 테스트 |
| **f0xs1x-src** ([GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc)) | Samsung G99 포트: 다중 모델 검사, CRC 프로필, `vermagic`, 칩별 전압, WebUI 수정 |

## 플랫폼 구성 요소

Samsung(커널과 GPLv2 소스), MediaTek(MT6789 드라이버), KernelSU, Android/AOSP.

## 업스트림 라이선스 고지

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
