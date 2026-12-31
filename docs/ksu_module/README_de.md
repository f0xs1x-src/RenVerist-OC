[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | **Deutsch** | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Modul-Interna

Die `.ko` wird ungepatcht ausgeliefert und auf dem Handy gepatcht. Zur Nutzung siehe [README](../README_de.md).

## Aufbau

| Pfad | Funktion |
|---|---|
| `customize.sh` | Gerät prüfen, patchen, Konfig übernehmen |
| `service.sh` | Laden beim Booten |
| `uninstall.sh` | Stock wiederherstellen und aufräumen |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Takte anwenden oder zurücksetzen |
| `scripts/gpu_auto_volt` | GPU-Spannung berechnen |
| `scripts/oc_lib.sh` | Gemeinsame Variablen und Funktionen |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Diagnose |
| `config/` | Einstellungen, erlaubte Geräte, zusätzliche CRCs |
| `system/bin/kopatch` | CRC und `vermagic` patchen |
| `webroot/`, `state/` | WebUI, Status und Logs |

## Installation und Boot

1. Prüft Modell und One UI, sammelt CRCs aus Vendor-Modulen und `extra_crcs.map`, patcht.
2. Entlädt alte Versionen wenn möglich, deaktiviert Duplikate, übernimmt Einstellungen (ohne Sicherheitsgrenzen).
3. Beim Booten: prüfen, bei neuem Kernel neu patchen, laden (maximal zwei Fehlversuche), bei `AUTO_APPLY=1` anwenden.

## Ablauf beim Anwenden

Die GPU steigt in 100-MHz-Schritten. Die CPU wird auf 50 MHz abgerundet, jeder Schritt schreibt Takt und Little-Spannung zusammen. Es gibt feste Obergrenzen.

## Manuell

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Kompatibilität

Ein passender CRC heißt nicht, dass die Kernel-Strukturen passen. Halte einen Rettungsweg bereit.
