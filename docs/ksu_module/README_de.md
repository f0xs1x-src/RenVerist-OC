[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | **Deutsch** | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Interna des Moduls

Der Inhalt des KernelSU-Moduls. Die mitgelieferte `overclock_mt6789.ko` wird ungepatcht ausgeliefert und auf dem Telefon gepatcht. Zur Benutzung siehe die [Haupt-README](../README_de.md).

## Aufbau

| Pfad | Funktion |
|---|---|
| `customize.sh` | Geräteprüfung, Patchen der `.ko` und Konfigurationsmigration bei der Installation |
| `service.sh` | Lädt beim Booten alles |
| `uninstall.sh` | Stellt Stock wieder her und räumt die Moduldateien auf |
| `scripts/apply_oc.sh` | Wendet das GPU/CPU-Profil an |
| `scripts/restore_oc.sh` | Stellt die Stock-Takte wieder her |
| `system/bin/gpuvolt` | Berechnet die GPU-Spannung (aus Rust in `system/bin/src/gpuvolt` mit Cargo gebaut) |
| `scripts/oc_lib.sh` | Gemeinsame Variablen und Hilfsfunktionen |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnose |
| `config/config.prop` | Einstellungen für Takt, Spannung und Boot |
| `config/device_profile.prop` | Erlaubte Modelle und One-UI-Version |
| `config/extra_crcs.map` | Ersatz-CRCs für Symbole, die kein Gerätemodul importiert |
| `system/bin/kopatch` | Patcht CRCs und `vermagic` |
| `system/bin/src/` | Quellcode für `kopatch` und `gpuvolt`, wird nicht ausgeliefert |
| `webroot/` | Gebaute WebUI |
| `state/` | Laufzeitstatus und Logs |

## Installation

1. Prüft Modell und One-UI-Hauptversion. Fehlt `EXPECTED_MODELS` oder ist es leer, wird das Gerät abgelehnt.
2. Sammelt Symbol-CRCs aus `/system_dlkm/lib/modules`, `/vendor/lib/modules` und `/vendor_dlkm/lib/modules`. `extra_crcs.map` füllt nur die Lücken.
3. Patcht die CRCs und schreibt `vermagic` passend zu `uname -r` um. Die Installation bricht ab, wenn ein Symbol keine CRC hat.
4. Behandelt ältere Builds: entlädt sie wenn möglich (sonst wird ein Neustart verlangt), deaktiviert doppelte Modulordner und entfernt verstreute Kopien.
5. Übernimmt deine eigenen Einstellungen aus der alten `config.prop` (Takte, Boot-Schalter, Spannungstrimmung). Schrittweiten und Sicherheitslimits kommen immer aus der neuen Datei.

## Booten

1. Prüft das Gerät erneut und patcht neu, falls sich der Kernel geändert hat.
2. Wartet auf Android und `gpufreqv2`.
3. Lädt das Modul. Nach zwei Fehlversuchen hört es auf.
4. Führt `apply_oc.sh` aus, das nur bei `AUTO_APPLY=1` anwendet.

Mit `ADVANCED_PRESETS=0` fällt ein Boot-Apply, das einen Advanced-Takt findet, auf einen sichereren zurück. Die Konfigurationsdatei bleibt unverändert. `gpu` oder `cpu` von Hand auszuführen überspringt diesen Rückfall.

## So funktioniert das Anwenden

- Der GPU-Takt steigt in 100-MHz-Schritten und landet genau auf dem Ziel.
- Der CPU-Takt steigt in 50-MHz-Schritten und landet genau auf dem Ziel. Jeder Schritt schreibt Takt und Spannung des kleinen Clusters zusammen und schaltet danach den Spannungs-Writer ab.
- Für die GPU und beide CPU-Cluster gelten feste Obergrenzen.
- `applied_state` ist an das geladene Modul gebunden, sodass dieselben Werte nicht zweimal geschrieben werden.

## Manuelle Nutzung

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Kompatibilität

Eine gepatchte CRC bedeutet nicht, dass die Kernel-Strukturlayouts passen. Ein anderer Kernel-Build kann das Telefon trotzdem abstürzen lassen, halte also eine Wiederherstellungsmethode bereit.
