[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | **한국어** | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 기술 노트: Samsung MT6789 (One UI 9 / Linux 6.12)

이 문서는 내부 동작을 설명합니다. 사용법은 [`README_ko.md`](README_ko.md)를 참고하세요.

## 하나의 `.ko`로 여러 모델 지원

같은 `overclock_mt6789.ko`가 휴대폰에서 조정되므로 지원하는 모든 모델에 쓸 수 있습니다.

- 드라이버(`cpufreq-hw`, `gpufreq`, `fhctl`, GED)는 고정 주소가 아닌 심볼 이름으로 찾습니다.
- `kopatch`가 휴대폰의 `uname -r`에 맞게 `vermagic`을 다시 씁니다.
- CRC는 휴대폰의 모듈에서 가져옵니다. 빠진 부분은 `config/extra_crcs.map`이 채웁니다.
- 그래도 CRC가 없으면 검사를 건너뛰지 않고 패치가 실패합니다.
- 모듈에는 basic과 extended 버전 테이블이 모두 있어서 `kopatch`는 가져온 심볼을 두 번씩 보고합니다(심볼 67개, 항목 134개).

기기마다 다를 수 있는 것: DVFS/OPP 테이블, AVS, 전력 테이블, 발열 정책. `patch_em_table()`은 최상위 상태의 주파수만 바꾸며(`power`/`cost` 제외) 언로드할 때 복원하지 않습니다.

`config/Module.symvers`는 빌드 시 modpost에만 사용합니다. 그 CRC는 설치할 때 교체됩니다.

## 새 기기 확인하기

1. `scripts/verify.sh`를 실행하세요. `state/load.log`에 `re-patched OK` 또는 `module: loaded`가 보여야 합니다.
2. `cpu_lut_table`을 덤프하세요. `sw_freq(RAM)`과 `hw_freq(MMIO)` 모두 `OK`여야 합니다.
3. `gpu_signed_opp_table`을 덤프해 칩 고유의 전압을 확인하세요.
4. `AUTO_APPLY=0` 상태에서 `dmesg`와 온도를 보면서 한 단계를 직접 적용하세요.

파라미터는 `/sys/module/overclock_mt6789/parameters/`에 있습니다.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- 0번 행은 실행 중인 OC가 덮어쓰므로 건너뜁니다.
- 스텝은 칩의 곡선을 따르며 하한과 상한이 있습니다.
- 결과는 PMIC 스텝으로 올림합니다(625 raw, 1 raw = 10 uV).
- 런타임 테이블이 없으면 벤더 기준점에 대한 순정 스냅샷을 사용합니다.

## CPU

`apply_oc.sh`는 클럭을 단계적으로 올립니다. 각 단계에서 클럭과 little 클러스터 전압을 한 번의 LUT 업데이트로 쓰고, 그다음 라이터를 끕니다.

- **Little:** 전압은 LUT의 1번, 3번 행에서 가져옵니다.
- **Big:** 순정 전압을 유지합니다. `vproc12`는 EEM/MCUPM이 관리하므로 LUT 전압 필드는 효과가 없습니다.

## 알려진 한계

- `/dev/mem`이나 EEM/phyvolt 인터페이스가 없어 USRAM/EEM 테이블과 big 클러스터 전압은 조정할 수 없습니다.
- 휴대폰이 뜨거워지면 순정 발열 정책이 여전히 클럭을 낮출 수 있습니다.
- `CPU_VOLT_WRITE_ENABLE=1`을 켜둔 채로 두지 마세요. 반복해서 쓰면 전원을 완전히 끌 때까지 LUT가 손상될 수 있습니다.
- LUT 전압 필드(비트 28:12)는 소스에서 검증되지 않았습니다.

## 클러스터가 목표보다 낮게 멈추는 경우

cpufreq는 QoS 요청으로 `policy->max`를 다시 계산합니다. 이전 순정 최고값에 남은 요청이 있으면 클러스터가 OC 클럭보다 한 단계 아래에 머물 수 있습니다.

- 모듈은 이전 한계에 남은 요청만 옮깁니다. 직접 설정한 고정값과 발열 제한은 건드리지 않습니다.
- `CPU_GUARD_STALE_TOP=0`으로 끌 수 있습니다.
- `policy->max`를 강제하는 이전 동작은 `CPU_GUARD_FORCE_MAX=1`입니다.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

둘 다 정상인데도 클러스터가 떨어지면 제한은 펌웨어에 있습니다. 제보할 때 `cpu_limits` 출력과 `dmesg | grep overclock_mt6789`를 첨부하세요.

## Temproot

완전히 재부팅하면 temproot를 다시 실행할 때까지 root가 사라집니다. 소프트 리부트(`/data/adb/ksud soft-reboot`)는 root와 적용 중인 OC를 유지합니다.
