[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | **Русский** | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Технические заметки: Samsung MT6789

Как всё работает внутри. Использование смотрите в [README](README_ru.md).

## Один `.ko` на несколько моделей

- Драйверы ищутся по имени символа.
- `kopatch` переписывает `vermagic` и CRC на телефоне; недостающее берётся из `config/extra_crcs.map` или ищется по имени.
- OPP, AVS, таблица мощности и троттлинг могут отличаться. `patch_em_table()` меняет только верхнюю частоту и не восстанавливает её.

## Проверка нового устройства

Запустите `verify.sh`, убедитесь в `OK` у `cpu_lut_table`, снимите `gpu_signed_opp_table` и примените один шаг с `AUTO_APPLY=0`, следя за `dmesg` и температурой.

## Напряжение

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Строка 0 пропускается, результат округляется вверх до 625. Little берётся из строк 1 и 3 LUT; big остаётся стоковым, им управляет EEM/MCUPM.

## Ограничения

- Напряжение big и таблицы USRAM/EEM не настраиваются.
- Стоковый троттлинг всё ещё может снижать частоты.
- Не оставляйте `CPU_VOLT_WRITE_ENABLE=1`: LUT может повредиться до полного выключения.
- Поле напряжения LUT (биты 28:12) не подтверждено исходниками.

## Кластер ниже цели

Мешать может старый QoS-запрос. Модуль переносит только запросы на старом стоковом пределе (`CPU_GUARD_STALE_TOP=0` выключает, `CPU_GUARD_FORCE_MAX=1` старый режим).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Если значения в норме, а частота падает, это ограничение прошивки.

## Temproot

Полная перезагрузка убирает root; мягкая (`/data/adb/ksud soft-reboot`) сохраняет root и разгон.
