[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | **한국어** | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# 크레딧

KernelSU 모듈 `overclock_mt6789`의 Samsung MT6789 포팅 버전이며 GPL-2.0으로 공유합니다([`LICENSE`](../LICENSE) 참고). 아래의 모든 분께 감사드립니다.

## 제작자

| 제작자 | 기여 내용 | 출처 |
|---|---|---|
| **Anomali1304** 및 기여자 | POCO M5(`rock`, Linux 5.10)용 원본 모듈: GPU OPP 테이블과 `cpufreq-hw` LUT 방식, 파라미터 설계 | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | 모듈의 Linux 6.12 포팅 | [UltraLemon 기반](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip 패키징, `kopatch`, Galaxy A15 테스트 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 포팅 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung 포팅 기여 사항

- 다중 모델 및 One UI 9 기기 검사
- 커널 CRC 프로파일과 `extra_crcs.map`
- 여러 모델용 `.ko`를 위한 `vermagic` 재작성
- 기본 프로파일과 칩별 전압 산출
- WebUI 수정, 라벨, 기본값

## 플랫폼 구성 요소

- **Samsung:** Galaxy 커널 6.12, 벤더 모듈, [GPLv2 소스](https://opensource.samsung.com)
- **MediaTek:** MT6789 플랫폼 드라이버(`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** 모듈 프레임워크와 WebUI 호스트
- **Android / AOSP:** 툴체인, 빌드 시스템, GKI 매니페스트

## 업스트림 라이선스 고지

다음은 업스트림 저장소의 고지입니다.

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

이 저장소는 위의 고지뿐 아니라 GPL-2.0 전문을 [`LICENSE`](../LICENSE)에 담고 있습니다.
