[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | **Español** | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Overclock de GPU y CPU para móviles Samsung con MediaTek MT6789 (Helio G99), One UI 9 y Linux 6.12. Es un módulo de KernelSU y cambias las frecuencias desde su WebUI.

> [!WARNING]
> El módulo carga a la fuerza código de kernel que escribe directo en estructuras y registros de hardware. Puedes tener cuelgues, reinicios, pérdida de datos, calentamiento o un bootloop. Bajo tu propio riesgo.

## Dispositivos compatibles

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

Comparten SoC y drivers, pero las tablas DVFS, los márgenes de voltaje y la temperatura pueden variar, incluso entre dos unidades iguales.

## Instalación

1. Descarga `renverist-oc.zip` de un release o de CI.
2. En KernelSU Manager, entra en **Módulos > Instalar desde almacenamiento** y elige el zip.
3. Reinicia (con temproot basta un reinicio suave).
4. Abre la WebUI del módulo desde KernelSU Manager.

El instalador revisa tu modelo y One UI y parchea el `.ko` para tu kernel. Si el kernel cambia, lo vuelve a parchear al arrancar.

## Solo para temproot

Con temproot, actualizar y desinstalar se hace distinto que con root normal:

### Actualizar

1. Descarga `renverist-oc-latest.zip` de un release o de CI.
2. En KernelSU Manager, entra en **Módulos > Instalar desde almacenamiento** y elige el zip nuevo.
3. Haz un reinicio suave y, al terminar, un **reinicio completo**.
4. Activa temproot otra vez y haz un reinicio suave.

### Desinstalar

1. En KernelSU Manager, abre **Módulos > `RenVerist`**, desactívalo y pulsa desinstalar.
2. Haz un reinicio suave y, al terminar, un **reinicio completo**.
3. Activa temproot otra vez y haz un reinicio suave.

¿Por qué tantos pasos? El módulo de kernel (`.ko`) no se puede cambiar ni quitar con Android encendido, así que hacen falta los reinicios.

## Uso

| Control | Qué hace |
|---|---|
| GPU | Elige un preset o escribe la frecuencia y pulsa **Apply GPU** |
| CPU | Elige presets little y big y pulsa **Apply CPU** |
| Apply on boot | Reaplica tu perfil en cada arranque |
| Restore stock | Vuelve a stock hasta el siguiente apply o arranque |
| Advanced presets | Desbloquea frecuencias más altas |

La frecuencia solo se guarda si se aplica bien.

> [!CAUTION]
> No subas mucho GPU y CPU a la vez con carga pesada y larga. El móvil puede reiniciarse de golpe y la WebUI no te lo impide.

## Configuración

Los ajustes están en `config/config.prop` (normalmente en `/data/adb/modules/renverist-oc/`).

| Clave | Para qué |
|---|---|
| `AUTO_APPLY` | Interruptor general de arranque |
| `AUTO_GPU`, `AUTO_CPU` | Qué se aplica al arrancar |
| `ADVANCED_PRESETS` | Permite frecuencias Advanced al arrancar |
| `GPU_TARGET_KHZ` | Frecuencia de GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Frecuencias de CPU |
| `GPU_VOLT_OFFSET_RAW` | Ajuste de voltaje GPU |
| `CPU_VOLT_OFFSET_RAW` | Ajuste de voltaje little |
| `GPU_FAULT_GUARD` | Vuelve a stock si hay fallos de Mali |

Los modelos permitidos y el chequeo de One UI van en `config/device_profile.prop`.

## Voltaje

La unidad raw es 10 uV (`80625` = 806.25 mV).

GPU y little se calculan con las tablas de tu chip; big se queda en stock.

¿Undervolt de GPU? Baja `GPU_VOLT_OFFSET_RAW` de 625 en 625, prueba 10-15 minutos y busca fallos de Mali en `dmesg`. Si hay fallo, retrocede dos pasos. Usa `AUTO_APPLY=0` mientras pruebas. Para diario, presets bajos.

## Diagnóstico y recuperación

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Para diagnosticar, pulsa **Action** en el módulo desde tu gestor. Cada comprobación se marca como PASS, WARN o FAIL y el informe se guarda en `Download/RenVerist/`. Adjúntalo al reportar un error.

- Un apply correcto muestra `OK:` en `gpu_oc_result` y `cpu_oc_result`.
- Si el móvil no aguanta 180 segundos tras el apply de arranque, `AUTO_APPLY` pasa a `0`.
- Tras dos cargas fallidas deja de intentarlo. Arregla el problema y borra `state/boot_attempts`.
- Si el `.ko` no se descarga, desactiva el módulo y reinicia.

## Compilación

Usa el workflow **Build** poniendo tu `uname -r` en `kernel_release`, o compila con un árbol de kernel preparado (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Los símbolos nuevos van en `config/Module.symvers`.

## Más documentos

- [Interior del módulo](ksu_module/README_es.md)
- [Notas técnicas](PORT_NOTES_MT6789_es.md)
- [Créditos](CREDITS_es.md)

## Reportar fallos

Abre un issue o escribe a [@f0xs1xsrc](https://t.me/f0xs1xsrc) con modelo, build de One UI, `uname -r`, versión del módulo, salida de `verify.sh`, últimas 80 líneas de `load.log`, `cpu_lut_table` y cómo reproducirlo.

## Licencia

GPL-2.0, ver [`LICENSE`](../LICENSE). Fuentes del kernel en [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
