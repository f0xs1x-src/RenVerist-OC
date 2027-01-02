[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | **한국어** | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 모듈 내부 구성

KernelSU 모듈의 내용물입니다. 포함된 `overclock_mt6789.ko`는 패치되지 않은 상태로 배포되며 휴대폰에서 패치됩니다. 사용법은 [메인 README](../README_ko.md)를 참고하세요.

## 구조

| 경로 | 역할 |
|---|---|
| `customize.sh` | 설치 시 기기 검사, `.ko` 패치, 설정 이전 |
| `service.sh` | 부팅 시 모든 것을 로드 |
| `uninstall.sh` | 순정으로 복원하고 모듈 파일 정리 |
| `scripts/apply_oc.sh` | GPU/CPU 프로파일 적용 |
| `scripts/restore_oc.sh` | 순정 클럭으로 복원 |
| `system/bin/gpuvolt` | GPU 전압 계산(`system/bin/src/gpuvolt`의 Rust를 Cargo로 빌드) |
| `scripts/oc_lib.sh` | 공용 변수와 함수 |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | 진단 |
| `config/config.prop` | 클럭, 전압, 부팅 설정 |
| `config/device_profile.prop` | 허용 모델과 One UI 버전 |
| `config/extra_crcs.map` | 기기의 어떤 모듈도 가져오지 않는 심볼용 예비 CRC |
| `system/bin/kopatch` | CRC와 `vermagic` 패치 |
| `system/bin/src/` | `kopatch`와 `gpuvolt` 소스(배포에 미포함) |
| `webroot/` | 빌드된 WebUI |
| `state/` | 실행 상태와 로그 |

## 설치

1. 모델과 One UI 메이저 버전을 확인합니다. `EXPECTED_MODELS`가 없거나 비어 있으면 기기를 거부합니다.
2. `/system_dlkm/lib/modules`, `/vendor/lib/modules`, `/vendor_dlkm/lib/modules`에서 심볼 CRC를 수집합니다. `extra_crcs.map`은 빠진 부분만 채웁니다.
3. CRC를 패치하고 `uname -r`에 맞게 `vermagic`을 다시 씁니다. CRC가 없는 심볼이 있으면 설치를 중단합니다.
4. 이전 빌드를 처리합니다. 가능하면 언로드하고(불가하면 재부팅 요청), 중복 모듈 폴더를 비활성화하며, 남은 사본을 삭제합니다.
5. 이전 `config.prop`의 사용자 선택(클럭, 부팅 스위치, 전압 트림)을 이어받습니다. 스텝과 안전 한계는 항상 새 파일의 값을 씁니다.

## 부팅

1. 기기를 다시 확인하고 커널이 바뀌었으면 다시 패치합니다.
2. Android와 `gpufreqv2`를 기다립니다.
3. 모듈을 로드합니다. 두 번 실패하면 중단합니다.
4. `apply_oc.sh`를 실행하며, `AUTO_APPLY=1`일 때만 적용합니다.

`ADVANCED_PRESETS=0`이면 부팅 적용 중 Advanced 클럭이 발견될 때 더 안전한 값으로 낮춥니다. 설정 파일은 바뀌지 않습니다. `gpu`나 `cpu`를 직접 실행하면 이 대체 동작을 건너뜁니다.

## 적용 방식

- GPU 클럭은 100 MHz 단위로 올라가 목표값에 정확히 도달합니다.
- CPU 클럭은 50 MHz 단위로 올라가 목표값에 정확히 도달합니다. 각 단계에서 클럭과 little 클러스터 전압을 함께 쓴 뒤 전압 라이터를 끕니다.
- GPU와 두 CPU 클러스터에는 고정 상한이 적용됩니다.
- `applied_state`는 로드된 모듈에 연결되어 같은 값을 두 번 쓰지 않습니다.

## 수동 사용

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 호환성

CRC를 패치했다고 커널 구조체 레이아웃이 일치하는 것은 아닙니다. 다른 커널 빌드에서는 여전히 휴대폰이 멈출 수 있으니 복구 수단을 준비하세요.
