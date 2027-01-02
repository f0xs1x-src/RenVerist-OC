[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | **Español** | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Funcionamiento interno del módulo

El contenido del módulo KernelSU. El `overclock_mt6789.ko` incluido se entrega sin parchear y se parchea en el teléfono. Para el uso, consulta el [README principal](../README_es.md).

## Estructura

| Ruta | Función |
|---|---|
| `customize.sh` | Comprobación del dispositivo, parcheo del `.ko` y migración de la configuración al instalar |
| `service.sh` | Carga todo al arrancar |
| `uninstall.sh` | Restaura el stock y limpia los archivos del módulo |
| `scripts/apply_oc.sh` | Aplica el perfil de GPU/CPU |
| `scripts/restore_oc.sh` | Vuelve a las frecuencias de stock |
| `system/bin/gpuvolt` | Calcula el voltaje de la GPU (compilado desde Rust en `system/bin/src/gpuvolt` con Cargo) |
| `scripts/oc_lib.sh` | Variables y funciones compartidas |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnóstico |
| `config/config.prop` | Ajustes de frecuencia, voltaje y arranque |
| `config/device_profile.prop` | Modelos y versión de One UI permitidos |
| `config/extra_crcs.map` | CRC de reserva para símbolos que ningún módulo del dispositivo importa |
| `system/bin/kopatch` | Parchea los CRC y `vermagic` |
| `system/bin/src/` | Código fuente de `kopatch` y `gpuvolt`, no se distribuye |
| `webroot/` | WebUI compilada |
| `state/` | Estado en ejecución y registros |

## Instalación

1. Comprueba el modelo y la versión principal de One UI. Si `EXPECTED_MODELS` falta o está vacío, se rechaza el dispositivo.
2. Recoge los CRC de símbolos de `/system_dlkm/lib/modules`, `/vendor/lib/modules` y `/vendor_dlkm/lib/modules`. `extra_crcs.map` solo cubre los huecos.
3. Parchea los CRC y reescribe `vermagic` para que coincida con `uname -r`. La instalación se detiene si algún símbolo no tiene CRC.
4. Gestiona versiones anteriores: las descarga si puede (si no, te pide reiniciar), desactiva carpetas de módulo duplicadas y elimina copias sueltas.
5. Conserva tus elecciones del `config.prop` antiguo (frecuencias, opciones de arranque, ajuste de voltaje). Los pasos y límites de seguridad siempre vienen del archivo nuevo.

## Arranque

1. Vuelve a comprobar el dispositivo y parchea de nuevo si el kernel cambió.
2. Espera a Android y a `gpufreqv2`.
3. Carga el módulo. Tras dos intentos fallidos se detiene.
4. Ejecuta `apply_oc.sh`, que solo aplica si `AUTO_APPLY=1`.

Con `ADVANCED_PRESETS=0`, si al arrancar se encuentra una frecuencia Advanced, se usa una más segura. El archivo de configuración no se toca. Ejecutar `gpu` o `cpu` a mano omite esta alternativa.

## Cómo funciona la aplicación

- La frecuencia de la GPU sube en pasos de 100 MHz y termina en el objetivo exacto.
- La frecuencia de la CPU sube en pasos de 50 MHz y termina en el objetivo exacto. Cada paso escribe a la vez la frecuencia y el voltaje del clúster pequeño, y luego apaga el escritor de voltaje.
- Se imponen topes fijos para la GPU y ambos clústeres de CPU.
- `applied_state` está ligado al módulo cargado, así que los mismos valores no se escriben dos veces.

## Uso manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilidad

Un CRC parcheado no significa que las estructuras del kernel coincidan. Una compilación de kernel distinta aún puede colgar el teléfono, así que ten listo un método de recuperación.
