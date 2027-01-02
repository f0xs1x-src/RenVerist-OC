[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | **Русский** | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Разгон GPU и CPU на телефонах Samsung с MediaTek MT6789 (Helio G99), One UI 9 и Linux 6.12. Это модуль KernelSU, частоты меняются прямо из WebUI.

> [!WARNING]
> Модуль принудительно загружает код ядра, который пишет напрямую в структуры ядра и регистры железа. Возможны зависания, перезагрузки, потеря данных, перегрев и бутлуп. Всё на ваш риск.

## Поддерживаемые устройства

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC и драйверы одинаковые, но таблицы DVFS, запас по напряжению и троттлинг могут отличаться, даже у двух одинаковых телефонов.

## Установка

1. Скачайте `renverist-oc.zip` из релиза или CI.
2. В KernelSU Manager откройте **Модули > Установить из памяти** и выберите zip.
3. Перезагрузитесь (на temproot хватит мягкой перезагрузки).
4. Откройте WebUI модуля из KernelSU Manager.

Установщик проверяет модель и One UI и патчит `.ko` под ваше ядро. Если ядро изменится, он пропатчит снова при загрузке.

## Только для temproot

В режиме temproot обновление и удаление делаются не так, как с обычным root:

### Обновление

1. Скачайте `renverist-oc-latest.zip` из релиза или CI.
2. В KernelSU Manager откройте **Модули > Установить из памяти** и выберите новый zip.
3. Сделайте мягкую перезагрузку, затем **полную**.
4. Снова получите temproot и сделайте мягкую перезагрузку.

### Удаление

1. В KernelSU Manager откройте **Модули > `RenVerist`**, отключите и удалите.
2. Сделайте мягкую перезагрузку, затем **полную**.
3. Снова получите temproot и сделайте мягкую перезагрузку.

Зачем всё это? Модуль ядра (`.ko`) нельзя заменить или выгрузить, пока Android работает, поэтому нужны перезагрузки.

## Использование

| Элемент | Что делает |
|---|---|
| GPU | Выберите пресет или введите частоту и нажмите **Apply GPU** |
| CPU | Выберите пресеты little и big и нажмите **Apply CPU** |
| Apply on boot | Применяет профиль при каждой загрузке |
| Restore stock | Возвращает сток до следующего применения или загрузки |
| Advanced presets | Открывает более высокие частоты |

Частота сохраняется только после успешного применения.

> [!CAUTION]
> Не поднимайте сильно GPU и CPU одновременно под долгой тяжёлой нагрузкой. Телефон может жёстко перезагрузиться, WebUI это не запрещает.

## Настройки

Настройки в `config/config.prop` (обычно `/data/adb/modules/renverist-oc/`).

| Ключ | Что делает |
|---|---|
| `AUTO_APPLY` | Главный выключатель применения при загрузке |
| `AUTO_GPU`, `AUTO_CPU` | Что применять при загрузке |
| `ADVANCED_PRESETS` | Разрешить Advanced при загрузке |
| `GPU_TARGET_KHZ` | Частота GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Частоты CPU |
| `GPU_VOLT_OFFSET_RAW` | Подстройка напряжения GPU |
| `CPU_VOLT_OFFSET_RAW` | Подстройка напряжения little |
| `GPU_FAULT_GUARD` | Возврат к стоку при сбоях Mali |

Разрешённые модели и проверка One UI задаются в `config/device_profile.prop`.

## Напряжение

Единица raw = 10 мкВ (`80625` = 806.25 мВ).

GPU и little считаются по таблицам вашего чипа, big остаётся стоковым.

Андервольт GPU: снижайте `GPU_VOLT_OFFSET_RAW` по 625, тестируйте 10-15 минут и проверяйте `dmesg` на сбои Mali. Появился сбой, вернитесь на два шага. На время тестов `AUTO_APPLY=0`. Для повседневки берите низкие пресеты.

## Диагностика и восстановление

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Для диагностики нажмите **Action** у модуля в менеджере. Каждая проверка получает PASS, WARN или FAIL, отчёт сохраняется в `Download/RenVerist/`. Приложите его к сообщению об ошибке.

- При успехе в `gpu_oc_result` и `cpu_oc_result` будет `OK:`.
- Если телефон не проработал 180 секунд после применения при загрузке, `AUTO_APPLY` станет `0`.
- После двух неудачных загрузок модуль прекращает попытки. Исправьте и удалите `state/boot_attempts`.
- Если `.ko` не выгружается, отключите модуль и перезагрузитесь.

## Сборка

Запустите workflow **Build** с вашим `uname -r` в `kernel_release` или соберите сами с готовым деревом ядра (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Новые символы ядра добавляйте в `config/Module.symvers`.

## Другие документы

- [Устройство модуля](ksu_module/README_ru.md)
- [Технические заметки](PORT_NOTES_MT6789_ru.md)
- [Благодарности](CREDITS_ru.md)

## Сообщить об ошибке

Откройте issue или напишите [@f0xs1xsrc](https://t.me/f0xs1xsrc): модель, сборка One UI, `uname -r`, версия модуля, вывод `verify.sh`, последние 80 строк `load.log`, `cpu_lut_table` и как воспроизвести.

## Лицензия

GPL-2.0, см. [`LICENSE`](../LICENSE). Исходники ядра на [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
