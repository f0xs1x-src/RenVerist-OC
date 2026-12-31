[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | **한국어** | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# RenVerist

MediaTek MT6789(Helio G99), One UI 9, Linux 6.12 삼성 폰의 GPU와 CPU를 오버클럭하는 KernelSU 모듈입니다. 클럭은 WebUI에서 바로 바꿀 수 있어요.

> [!WARNING]
> 커널 구조체와 하드웨어 레지스터에 직접 쓰는 코드를 강제로 로드합니다. 멈춤, 재부팅, 데이터 손실, 발열, 부트루프가 생길 수 있어요. 책임은 본인에게 있습니다.

## 지원 기기

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC와 드라이버는 같지만 DVFS 테이블, 전압 여유, 발열 제어는 다를 수 있고 같은 모델끼리도 차이가 날 수 있어요.

## 설치

1. release나 CI에서 `renverist-oc.zip`을 받으세요.
2. KernelSU Manager에서 **모듈 > 저장소에서 설치**로 zip을 선택하세요.
3. 재부팅하세요(temproot라면 소프트 재부팅도 됩니다).
4. 모듈의 WebUI를 여세요.

설치 프로그램은 모델과 One UI를 확인하고 `.ko`를 커널에 맞게 패치합니다. 커널이 바뀌면 부팅 때 다시 패치해요.

## temproot 전용

temproot에서는 업데이트와 삭제 방법이 일반 root와 다릅니다:

### 업데이트

1. release나 CI에서 `renverist-oc-latest.zip`을 받으세요.
2. KernelSU Manager에서 **모듈 > 저장소에서 설치**로 새 zip을 선택하세요.
3. 소프트 재부팅 후, 끝나면 **완전 재부팅**하세요.
4. temproot를 다시 실행한 뒤 소프트 재부팅하세요.

### 삭제

1. KernelSU Manager에서 **모듈 > `RenVerist`**를 비활성화한 뒤 삭제를 누르세요.
2. 소프트 재부팅 후, 끝나면 **완전 재부팅**하세요.
3. temproot를 다시 실행한 뒤 소프트 재부팅하세요.

왜 이렇게 해야 할까요? Android가 켜져 있는 동안에는 커널 모듈(`.ko`)을 교체하거나 제거할 수 없어서 업데이트나 삭제에는 재부팅이 필요합니다.

## 사용법

| 항목 | 기능 |
|---|---|
| GPU | 프리셋 선택 또는 직접 입력 후 **Apply GPU** |
| CPU | little, big 프리셋 선택 후 **Apply CPU** |
| Apply on boot | 부팅할 때마다 저장된 설정 적용 |
| Restore stock | 다음 적용이나 부팅 전까지 순정 복원 |
| Advanced presets | 더 높은 클럭 해제 |

적용에 성공해야 저장됩니다.

> [!CAUTION]
> 무거운 부하가 오래 걸릴 때 GPU와 CPU를 함께 높이지 마세요. 폰이 강제 재부팅될 수 있고 WebUI는 막지 않아요.

## 설정

설정은 `config/config.prop`에 있습니다(보통 `/data/adb/modules/renverist-oc/`).

| 키 | 기능 |
|---|---|
| `AUTO_APPLY` | 부팅 적용 메인 스위치 |
| `AUTO_GPU`, `AUTO_CPU` | 부팅 때 적용할 대상 |
| `ADVANCED_PRESETS` | 부팅 때 Advanced 클럭 허용 |
| `GPU_TARGET_KHZ` | GPU 클럭 |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU 클럭(50 MHz 단위) |
| `GPU_VOLT_OFFSET_RAW` | GPU 전압 미세 조정 |
| `CPU_VOLT_OFFSET_RAW` | little 전압 미세 조정 |
| `GPU_FAULT_GUARD` | Mali 오류가 나면 순정 복원 |

허용 모델과 One UI 검사는 `config/device_profile.prop`에서 설정합니다.

## 전압

raw 단위는 10 uV(`80625` = 806.25 mV)입니다. GPU와 little은 칩의 자체 테이블로 계산하고 big은 순정 그대로예요.

언더볼팅은 `GPU_VOLT_OFFSET_RAW`를 625씩 낮추고 10~15분 부하 테스트 후 `dmesg`를 확인하세요. 오류가 나면 두 단계 되돌리세요. 테스트 중에는 `AUTO_APPLY=0`. 평소에는 낮은 프리셋을 권장합니다.

## 진단과 복구

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
su -c "sh $M/scripts/selftest.sh"            # read-only checks
su -c "sh $M/scripts/selftest.sh apply"      # apply, record, restore
su -c "sh $M/scripts/selftest.sh watch 60"   # record while something is running
```

- 성공하면 `gpu_oc_result`와 `cpu_oc_result`에 `OK:`가 표시됩니다.
- 부팅 적용 후 180초를 버티지 못하면 `AUTO_APPLY`가 `0`이 됩니다.
- 로드에 두 번 실패하면 멈춥니다. 문제를 고친 뒤 `state/boot_attempts`를 지우세요.
- `.ko`가 언로드되지 않으면 모듈을 끄고 재부팅하세요.

## 빌드

GitHub **Build** 워크플로의 `kernel_release`에 `uname -r`을 넣거나, 준비된 커널 트리(`CONFIG_KALLSYMS_ALL=y`)로 빌드하세요:

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

새 커널 심볼은 `config/Module.symvers`에 추가하세요.

## 다른 문서

- [모듈 내부](ksu_module/README_ko.md)
- [기술 노트](PORT_NOTES_MT6789_ko.md)
- [크레딧](CREDITS_ko.md)

## 버그 신고

GitHub issue나 [@f0xs1xsrc](https://t.me/f0xs1xsrc)로 모델, One UI 빌드, `uname -r`, 모듈 버전, `verify.sh` 출력, `load.log` 마지막 80줄, `cpu_lut_table`, 재현 방법을 보내 주세요.

## 라이선스

GPL-2.0, [`LICENSE`](../LICENSE) 참고. 삼성 커널 소스는 [Samsung Open Source](https://opensource.samsung.com)에 있습니다.
