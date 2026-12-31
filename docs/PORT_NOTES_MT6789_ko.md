[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | **한국어** | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 기술 노트: Samsung MT6789

내부 동작 방식. 사용법은 [README](README_ko.md).

## 하나의 `.ko`로 여러 모델

- 드라이버는 심볼 이름으로 찾습니다.
- `kopatch`가 폰에서 `vermagic`과 CRC를 다시 씁니다. 없는 것은 `config/extra_crcs.map`이나 이름으로 해결합니다.
- OPP, AVS, 전력표, 발열 제어는 다를 수 있습니다. `patch_em_table()`은 최상위 주파수만 바꾸며 복원하지 않아요.

## 새 기기 확인

`verify.sh` 실행, `cpu_lut_table`이 `OK`인지 확인, `gpu_signed_opp_table` 덤프 후 `AUTO_APPLY=0`으로 한 단계만 적용하며 `dmesg`와 온도를 보세요.

## 전압

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

0번 행은 무시하고 625 단위로 올림합니다. little은 LUT 1, 3번 행에서 계산하고 big은 EEM/MCUPM이 관리해 순정 유지입니다.

## 알려진 한계

- big 전압과 USRAM/EEM 테이블은 조정할 수 없습니다.
- 순정 발열 제어가 클럭을 낮출 수 있습니다.
- `CPU_VOLT_WRITE_ENABLE=1`을 계속 두지 마세요. LUT가 손상되어 완전히 전원을 꺼야 할 수 있어요.
- LUT 전압 필드(비트 28:12)는 소스에서 검증되지 않았습니다.

## 클러스터가 목표보다 낮게 멈출 때

오래된 QoS 요청이 원인일 수 있습니다. 모듈은 이전 순정 상한의 요청만 옮깁니다(`CPU_GUARD_STALE_TOP=0`은 끄기, `CPU_GUARD_FORCE_MAX=1`은 이전 방식).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

값이 정상인데도 낮아지면 펌웨어 제한입니다.

## Temproot

완전 재부팅하면 root가 사라집니다. 소프트 재부팅(`/data/adb/ksud soft-reboot`)은 root와 OC를 유지합니다.
