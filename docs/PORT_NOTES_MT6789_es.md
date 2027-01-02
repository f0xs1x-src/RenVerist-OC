[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | **Español** | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notas técnicas: Samsung MT6789 (One UI 9 / Linux 6.12)

Este documento describe el funcionamiento interno. Para el uso, consulta [`README_es.md`](README_es.md).

## Un solo `.ko` para varios modelos

El mismo `overclock_mt6789.ko` sirve para todos los modelos compatibles porque se ajusta en el teléfono:

- Los controladores (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) se localizan por nombre de símbolo, no por direcciones fijas.
- `kopatch` reescribe `vermagic` para que coincida con el `uname -r` del teléfono.
- Los CRC salen de los módulos del teléfono. `config/extra_crcs.map` cubre los huecos.
- Si aún falta un CRC, el parcheo falla en lugar de saltarse la comprobación.
- El módulo tiene la tabla de versiones básica y la extendida, así que `kopatch` informa cada símbolo importado dos veces (67 símbolos, 134 entradas).

Puede variar según el dispositivo: tablas DVFS/OPP, AVS, tabla de potencia y política térmica. `patch_em_table()` solo cambia la frecuencia del estado superior (no `power`/`cost`) y no la restaura al descargar.

`config/Module.symvers` solo se usa para modpost al compilar. Sus CRC se sustituyen al instalar.

## Revisar un dispositivo nuevo

1. Ejecuta `scripts/verify.sh`. `state/load.log` debería mostrar `re-patched OK` o `module: loaded`.
2. Vuelca `cpu_lut_table`: tanto `sw_freq(RAM)` como `hw_freq(MMIO)` deben estar en `OK`.
3. Vuelca `gpu_signed_opp_table` para ver los voltajes propios del chip.
4. Con `AUTO_APPLY=0`, aplica un paso a mano vigilando `dmesg` y la temperatura.

Los parámetros están en `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- La fila 0 se omite porque un OC activo la sobrescribe.
- El paso sigue la curva del chip, con un límite inferior y superior.
- El resultado se redondea hacia arriba al paso del PMIC (625 raw, 1 raw = 10 uV).
- Sin tabla en tiempo de ejecución, recurre a la copia de stock frente a los anclajes del vendor.

## CPU

`apply_oc.sh` sube la frecuencia paso a paso. Cada paso escribe la frecuencia y el voltaje del clúster pequeño en una sola actualización de la LUT, y luego se apaga el escritor.

- **Little:** el voltaje sale de las filas 1 y 3 de la LUT.
- **Big:** se mantiene en el voltaje de stock. `vproc12` lo gestiona EEM/MCUPM, así que el campo de voltaje de la LUT no hace nada ahí.

## Límites conocidos

- No hay interfaz `/dev/mem` ni EEM/phyvolt, así que no se pueden ajustar las tablas USRAM/EEM ni el voltaje del clúster grande.
- La política térmica de stock aún puede bajar la frecuencia cuando el teléfono se calienta.
- No dejes `CPU_VOLT_WRITE_ENABLE=1` activado. Las escrituras repetidas pueden corromper la LUT hasta que apagues el teléfono por completo.
- El campo de voltaje de la LUT (bits 28:12) no está verificado en el código fuente.

## Clúster atascado por debajo del objetivo

cpufreq recalcula `policy->max` a partir de las peticiones QoS. Una petición que siga en el tope de stock antiguo puede dejar un clúster un paso por debajo de la frecuencia OC.

- El módulo solo mueve las peticiones que quedaron en el límite antiguo. Tus propios bloqueos y los límites térmicos no se tocan.
- Desactívalo con `CPU_GUARD_STALE_TOP=0`.
- El comportamiento antiguo que fuerza `policy->max` es `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Si ambos se ven normales y el clúster sigue bajando, el límite está en el firmware. Incluye en tu informe la salida de `cpu_limits` y `dmesg | grep overclock_mt6789`.

## Temproot

Un reinicio completo pierde root hasta que vuelvas a ejecutar temproot. Un soft reboot (`/data/adb/ksud soft-reboot`) conserva root y tu OC activo.
