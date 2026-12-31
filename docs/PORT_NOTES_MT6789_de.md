[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | **Deutsch** | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Technische Notizen: Samsung MT6789

Wie es intern funktioniert. Zur Nutzung siehe [README](README_de.md).

## Eine `.ko` für mehrere Modelle

- Treiber werden über Symbolnamen gefunden.
- `kopatch` schreibt `vermagic` und CRCs auf dem Handy um; Fehlendes kommt aus `config/extra_crcs.map` oder wird über den Namen aufgelöst.
- OPP, AVS, Leistungstabelle und Thermik können abweichen. `patch_em_table()` ändert nur die höchste Frequenz und stellt sie nicht wieder her.

## Neues Gerät prüfen

`verify.sh` ausführen, `OK` in `cpu_lut_table` prüfen, `gpu_signed_opp_table` auslesen und mit `AUTO_APPLY=0` einen Schritt anwenden, dabei `dmesg` und Temperatur beobachten.

## Spannung

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Zeile 0 wird ignoriert, das Ergebnis auf 625 aufgerundet. Little stammt aus LUT-Zeile 1 und 3; big bleibt Stock, weil EEM/MCUPM es verwaltet.

## Grenzen

- Big-Spannung und USRAM/EEM-Tabellen sind nicht einstellbar.
- Die Stock-Thermik kann Takte weiterhin senken.
- `CPU_VOLT_WRITE_ENABLE=1` nicht dauerhaft setzen: Das LUT kann bis zum vollständigen Ausschalten beschädigt sein.
- Das Spannungsfeld des LUT (Bits 28:12) ist im Quellcode nicht verifiziert.

## Cluster unter dem Ziel

Eine alte QoS-Anfrage kann ihn bremsen. Das Modul verschiebt nur Anfragen am alten Stock-Maximum (`CPU_GUARD_STALE_TOP=0` schaltet ab, `CPU_GUARD_FORCE_MAX=1` ist der alte Modus).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Sind die Werte normal und der Takt sinkt trotzdem, liegt die Grenze in der Firmware.

## Temproot

Ein voller Neustart entfernt Root; der Soft Reboot (`/data/adb/ksud soft-reboot`) behält Root und OC.
