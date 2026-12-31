[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | **Español** | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Interior del módulo

El `.ko` viene sin parchear y se parchea en tu móvil. El uso está en el [README principal](../README_es.md).

## Estructura

| Ruta | Función |
|---|---|
| `customize.sh` | Revisa el equipo, parchea el `.ko`, migra la config |
| `service.sh` | Carga al arrancar |
| `uninstall.sh` | Restaura stock y limpia |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Aplica o revierte |
| `scripts/gpu_auto_volt` | Calcula el voltaje GPU |
| `scripts/oc_lib.sh` | Variables y funciones comunes |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Diagnóstico |
| `config/` | Ajustes, equipos permitidos, CRC extra |
| `system/bin/kopatch` | Parchea CRC y `vermagic` |
| `webroot/`, `state/` | WebUI, estado y logs |

## Instalación y arranque

1. Revisa modelo y One UI, junta CRC de los módulos del fabricante y `extra_crcs.map`, y parchea.
2. Descarga versiones viejas si puede, desactiva carpetas duplicadas y migra ajustes (no los límites de seguridad).
3. Al arrancar: revisa, reparchea si cambió el kernel, carga (máximo dos fallos) y aplica si `AUTO_APPLY=1`.

## Cómo aplica

La GPU sube en pasos de 100 MHz. La CPU se redondea hacia abajo a 50 MHz y cada paso escribe frecuencia y voltaje little juntos. Hay topes fijos.

## Uso manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilidad

Un CRC correcto no garantiza que las estructuras del kernel coincidan. Ten un modo de recuperación.
