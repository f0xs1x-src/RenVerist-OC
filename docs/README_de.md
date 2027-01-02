[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | **Deutsch** | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

GPU- und CPU-Übertaktung für Samsung-Handys mit MediaTek MT6789 (Helio G99), One UI 9 und Linux 6.12. Ein KernelSU-Modul, die Takte änderst du direkt in der WebUI.

> [!WARNING]
> Das Modul lädt zwangsweise Kernel-Code, der direkt in Kernel-Strukturen und Hardware-Register schreibt. Hänger, Neustarts, Datenverlust, Überhitzung oder Bootloop sind möglich. Auf eigene Gefahr.

## Unterstützte Geräte

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC und Treiber sind gleich, aber DVFS-Tabellen, Spannungsreserven und Thermik können abweichen, selbst bei zwei gleichen Geräten.

## Installation

1. Lade `renverist-oc.zip` aus einem Release oder der CI.
2. Im KernelSU Manager **Module > Aus Speicher installieren** öffnen und die ZIP wählen.
3. Neu starten (mit temproot reicht ein Soft Reboot).
4. WebUI des Moduls im KernelSU Manager öffnen.

Der Installer prüft Modell und One UI und patcht die `.ko` passend zu deinem Kernel. Ändert sich der Kernel, wird beim Booten neu gepatcht.

## Nur für temproot

Mit temproot laufen Update und Deinstallation anders als bei normalem Root:

### Update

1. Lade `renverist-oc-latest.zip` aus einem Release oder der CI.
2. Im KernelSU Manager **Module > Aus Speicher installieren** öffnen und die neue ZIP wählen.
3. Soft Reboot ausführen, danach **voll neu starten**.
4. Temproot erneut holen, dann Soft Reboot.

### Deinstallieren

1. Im KernelSU Manager **Module > `RenVerist`** öffnen, deaktivieren und deinstallieren.
2. Soft Reboot ausführen, danach **voll neu starten**.
3. Temproot erneut holen, dann Soft Reboot.

Warum so umständlich? Das Kernel-Modul (`.ko`) lässt sich bei laufendem Android nicht tauschen oder entfernen, deshalb sind die Neustarts nötig.

## Bedienung

| Element | Funktion |
|---|---|
| GPU | Preset wählen oder Takt eingeben, dann **Apply GPU** |
| CPU | Presets für little und big wählen, dann **Apply CPU** |
| Apply on boot | Wendet das Profil bei jedem Start an |
| Restore stock | Zurück auf Stock bis zum nächsten Apply oder Start |
| Advanced presets | Schaltet höhere Takte frei |

Ein Takt wird erst nach erfolgreichem Apply gespeichert.

> [!CAUTION]
> GPU und CPU nicht gleichzeitig hoch bei langer, schwerer Last. Das Handy kann hart neu starten und die WebUI verhindert das nicht.

## Konfiguration

Einstellungen liegen in `config/config.prop` (meist unter `/data/adb/modules/renverist-oc/`).

| Schlüssel | Funktion |
|---|---|
| `AUTO_APPLY` | Hauptschalter für Apply beim Booten |
| `AUTO_GPU`, `AUTO_CPU` | Was beim Booten angewendet wird |
| `ADVANCED_PRESETS` | Advanced-Takte beim Booten erlauben |
| `GPU_TARGET_KHZ` | GPU-Takt |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU-Takte |
| `GPU_VOLT_OFFSET_RAW` | GPU-Spannungskorrektur |
| `CPU_VOLT_OFFSET_RAW` | Little-Spannungskorrektur |
| `GPU_FAULT_GUARD` | Zurück auf Stock bei Mali-Fehlern |

Erlaubte Modelle und One-UI-Prüfung stehen in `config/device_profile.prop`.

## Spannung

Die Raw-Einheit ist 10 uV (`80625` = 806.25 mV).

GPU und little werden aus den Tabellen deines Chips berechnet, big bleibt Stock.

GPU undervolten? `GPU_VOLT_OFFSET_RAW` in 625er-Schritten senken, 10-15 Minuten testen und `dmesg` auf Mali-Faults prüfen. Bei Fehlern zwei Schritte zurück. Beim Testen `AUTO_APPLY=0`. Im Alltag niedrige Presets.

## Diagnose und Wiederherstellung

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Zur Diagnose im Manager beim Modul auf **Action** tippen. Jede Prüfung wird mit PASS, WARN oder FAIL markiert, der Bericht liegt in `Download/RenVerist/`. Bitte bei Fehlermeldungen anhängen.

- Ein erfolgreiches Apply zeigt `OK:` in `gpu_oc_result` und `cpu_oc_result`.
- Hält das Handy nach dem Boot-Apply keine 180 Sekunden durch, wird `AUTO_APPLY` auf `0` gesetzt.
- Nach zwei fehlgeschlagenen Ladeversuchen gibt das Modul auf. Fehler beheben, dann `state/boot_attempts` löschen.
- Lässt sich die `.ko` nicht entladen, Modul deaktivieren und neu starten.

## Bauen

Den Workflow **Build** mit deinem `uname -r` in `kernel_release` starten oder selbst mit vorbereitetem Kernel-Tree bauen (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Neue Kernel-Symbole in `config/Module.symvers` eintragen.

## Weitere Dokumente

- [Modul-Interna](ksu_module/README_de.md)
- [Technische Notizen](PORT_NOTES_MT6789_de.md)
- [Mitwirkende](CREDITS_de.md)

## Fehler melden

Issue öffnen oder [@f0xs1xsrc](https://t.me/f0xs1xsrc) anschreiben, mit Modell, One-UI-Build, `uname -r`, Modulversion, Ausgabe von `verify.sh`, letzten 80 Zeilen von `load.log`, `cpu_lut_table` und Schritten zum Nachstellen.

## Lizenz

GPL-2.0, siehe [`LICENSE`](../LICENSE). Kernel-Quellen bei [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
