[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | **Español** | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notas técnicas: Samsung MT6789

Cómo funciona por dentro. El uso está en el [README](README_es.md).

## Un `.ko` para varios modelos

- Los drivers se buscan por nombre de símbolo.
- `kopatch` reescribe `vermagic` y CRC en el móvil; lo que falta sale de `config/extra_crcs.map` o se resuelve por nombre.
- OPP, AVS, potencia y temperatura pueden variar. `patch_em_table()` solo cambia la frecuencia más alta y no la restaura.

## Probar un equipo nuevo

Ejecuta `verify.sh`, confirma `OK` en `cpu_lut_table`, vuelca `gpu_signed_opp_table` y aplica un paso con `AUTO_APPLY=0` vigilando `dmesg` y temperatura.

## Voltaje

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Se ignora la fila 0 y se redondea hacia arriba a 625. Little sale de las filas 1 y 3 del LUT; big queda en stock porque lo gestiona EEM/MCUPM.

## Límites

- No se puede ajustar el voltaje big ni las tablas USRAM/EEM.
- La política térmica stock puede bajar frecuencias.
- No dejes `CPU_VOLT_WRITE_ENABLE=1`: puede corromper el LUT hasta apagar del todo.
- El campo de voltaje del LUT (bits 28:12) no está verificado en el código fuente.

## Clúster por debajo del objetivo

Una petición QoS antigua puede frenarlo. El módulo solo mueve las del viejo tope stock (`CPU_GUARD_STALE_TOP=0` lo apaga, `CPU_GUARD_FORCE_MAX=1` es el modo antiguo).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Si todo está normal y aun así baja, el límite está en el firmware.

## Temproot

Un reinicio completo quita root; el suave (`/data/adb/ksud soft-reboot`) conserva root y OC.
