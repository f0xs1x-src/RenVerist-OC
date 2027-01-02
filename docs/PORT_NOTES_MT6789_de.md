[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | **Deutsch** | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Technische Notizen: Samsung MT6789 (One UI 9 / Linux 6.12)

Dieses Dokument beschreibt die interne Funktionsweise. Zur Benutzung siehe [`README_de.md`](README_de.md).

## Eine `.ko` für mehrere Modelle

Dieselbe `overclock_mt6789.ko` deckt alle unterstützten Modelle ab, weil sie auf dem Telefon angepasst wird:

- Treiber (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) werden über Symbolnamen gefunden, nicht über feste Adressen.
- `kopatch` schreibt `vermagic` passend zum `uname -r` des Telefons um.
- CRCs stammen aus den Modulen auf dem Telefon. `config/extra_crcs.map` füllt die Lücken.
- Fehlt danach noch eine CRC, schlägt das Patchen fehl, statt die Prüfung zu überspringen.
- Das Modul hat die einfache und die erweiterte Versionstabelle, daher meldet `kopatch` jedes importierte Symbol zweimal (67 Symbole, 134 Einträge).

Je Gerät können abweichen: DVFS/OPP-Tabellen, AVS, Leistungstabelle und Thermikrichtlinie. `patch_em_table()` ändert nur die Frequenz des obersten Zustands (nicht `power`/`cost`) und stellt sie beim Entladen nicht wieder her.

`config/Module.symvers` dient nur modpost beim Build. Die CRCs darin werden bei der Installation ersetzt.

## Ein neues Gerät prüfen

1. `scripts/verify.sh` ausführen. `state/load.log` sollte `re-patched OK` oder `module: loaded` zeigen.
2. `cpu_lut_table` dumpen: `sw_freq(RAM)` und `hw_freq(MMIO)` sollten beide `OK` sein.
3. `gpu_signed_opp_table` dumpen, um die Spannungen des Chips selbst zu sehen.
4. Mit `AUTO_APPLY=0` eine Stufe von Hand anwenden und dabei `dmesg` und Temperatur beobachten.

Die Parameter liegen in `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Zeile 0 wird übersprungen, weil ein aktives OC sie überschreibt.
- Die Schrittweite folgt der Kurve des Chips, mit Unter- und Obergrenze.
- Das Ergebnis wird auf den PMIC-Schritt aufgerundet (625 raw, 1 raw = 10 uV).
- Ohne Laufzeittabelle wird auf den Stock-Snapshot gegen die Vendor-Ankerpunkte zurückgegriffen.

## CPU

`apply_oc.sh` erhöht den Takt schrittweise. Jeder Schritt schreibt Takt und Spannung des kleinen Clusters in einem LUT-Update, danach wird der Writer abgeschaltet.

- **Little:** Die Spannung stammt aus den LUT-Zeilen 1 und 3.
- **Big:** bleibt auf Stock-Spannung. `vproc12` wird von EEM/MCUPM verwaltet, das LUT-Spannungsfeld bewirkt dort also nichts.

## Bekannte Grenzen

- Keine `/dev/mem`- oder EEM/phyvolt-Schnittstelle, daher lassen sich USRAM/EEM-Tabellen und die Spannung des großen Clusters nicht einstellen.
- Die Stock-Thermikrichtlinie kann den Takt bei Hitze weiterhin senken.
- `CPU_VOLT_WRITE_ENABLE=1` nicht dauerhaft aktiv lassen. Wiederholtes Schreiben kann die LUT beschädigen, bis das Gerät vollständig ausgeschaltet wird.
- Das LUT-Spannungsfeld (Bits 28:12) ist im Quellcode nicht verifiziert.

## Cluster hängt unter dem Ziel

cpufreq berechnet `policy->max` aus QoS-Anforderungen neu. Eine Anforderung, die noch auf dem alten Stock-Maximum liegt, kann einen Cluster eine Stufe unter dem OC-Takt halten.

- Das Modul verschiebt nur Anforderungen, die auf dem alten Limit stehen. Eigene Sperren und Thermiklimits bleiben unberührt.
- Abschalten mit `CPU_GUARD_STALE_TOP=0`.
- Das alte Verhalten, das `policy->max` erzwingt, ist `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Sieht beides normal aus und der Cluster fällt trotzdem, liegt das Limit in der Firmware. Füge deinem Bericht die Ausgabe von `cpu_limits` und `dmesg | grep overclock_mt6789` bei.

## Temproot

Nach einem vollständigen Neustart ist Root weg, bis temproot erneut ausgeführt wird. Ein Soft-Reboot (`/data/adb/ksud soft-reboot`) behält Root und das aktive OC.
