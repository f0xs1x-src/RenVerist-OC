[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | **Русский** | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Устройство модуля

`.ko` поставляется без патча и патчится на телефоне. Как пользоваться, смотрите в [README](../README_ru.md).

## Структура

| Путь | Что делает |
|---|---|
| `customize.sh` | Проверка устройства, патч, перенос настроек |
| `service.sh` | Загрузка при старте |
| `uninstall.sh` | Возврат к стоку и очистка |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Применение и откат частот |
| `scripts/gpu_auto_volt` | Расчёт напряжения GPU |
| `scripts/oc_lib.sh` | Общие переменные и функции |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Диагностика |
| `config/` | Настройки, разрешённые устройства, доп. CRC |
| `system/bin/kopatch` | Патч CRC и `vermagic` |
| `webroot/`, `state/` | WebUI, состояние и логи |

## Установка и загрузка

1. Проверяет модель и One UI, собирает CRC из модулей вендора и `extra_crcs.map`, патчит.
2. По возможности выгружает старые версии, отключает дубли, переносит настройки (кроме защитных лимитов).
3. При старте: проверка, повторный патч при смене ядра, загрузка (до двух неудач), применение если `AUTO_APPLY=1`.

## Как применяется

GPU растёт шагами по 100 МГц. CPU округляется вниз до 50 МГц, на каждом шаге вместе пишутся частота и напряжение little. Есть жёсткие пределы.

## Вручную

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Совместимость

Совпадение CRC не гарантирует совпадение структур ядра. Имейте способ восстановления.
