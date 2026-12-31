[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | **한국어** | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 모듈 내부

동봉된 `.ko`는 패치 전 상태이며 폰에서 패치됩니다. 사용법은 [README](../README_ko.md).

## 구조

| 경로 | 기능 |
|---|---|
| `customize.sh` | 기기 확인, 패치, 설정 이전 |
| `service.sh` | 부팅 시 로드 |
| `uninstall.sh` | 순정 복원 후 정리 |
| `scripts/apply_oc.sh`, `restore_oc.sh` | 클럭 적용과 복원 |
| `scripts/gpu_auto_volt` | GPU 전압 계산 |
| `scripts/oc_lib.sh` | 공용 변수와 함수 |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | 진단 |
| `config/` | 설정, 허용 기기, 추가 CRC |
| `system/bin/kopatch` | CRC와 `vermagic` 패치 |
| `webroot/`, `state/` | WebUI, 상태, 로그 |

## 설치와 부팅

1. 모델과 One UI 확인, 벤더 모듈과 `extra_crcs.map`에서 CRC를 모아 패치.
2. 가능하면 이전 버전 언로드, 중복 폴더 비활성화, 설정 이전(안전 상한 제외).
3. 부팅 때 확인, 커널이 바뀌면 재패치, 로드(실패 2회까지), `AUTO_APPLY=1`이면 적용.

## 적용 방식

GPU는 100 MHz씩 올립니다. CPU는 50 MHz 단위로 내림하고 단계마다 클럭과 little 전압을 함께 씁니다. 고정 상한이 있어요.

## 수동 사용

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 호환성

CRC가 맞아도 구조체 레이아웃이 같다는 뜻은 아닙니다. 복구 수단을 준비하세요.
