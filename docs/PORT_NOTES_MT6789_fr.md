[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | **Français** | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notes techniques: Samsung MT6789

Fonctionnement interne. Pour l’utilisation, voir le [README](README_fr.md).

## Un seul `.ko` pour plusieurs modèles

- Les pilotes sont trouvés par nom de symbole.
- `kopatch` réécrit `vermagic` et les CRC sur le téléphone ; le reste vient de `config/extra_crcs.map` ou est résolu par nom.
- OPP, AVS, puissance et thermique peuvent différer. `patch_em_table()` change seulement la fréquence maximale et ne la restaure pas.

## Vérifier un nouvel appareil

Lancez `verify.sh`, vérifiez `OK` dans `cpu_lut_table`, exportez `gpu_signed_opp_table`, puis appliquez un pas avec `AUTO_APPLY=0` en surveillant `dmesg` et la température.

## Tension

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

La ligne 0 est ignorée et le résultat arrondi au multiple de 625 supérieur. Little vient des lignes 1 et 3 du LUT ; big reste stock car géré par EEM/MCUPM.

## Limites

- La tension big et les tables USRAM/EEM ne sont pas réglables.
- La thermique stock peut toujours baisser les fréquences.
- Ne laissez pas `CPU_VOLT_WRITE_ENABLE=1` : le LUT peut se corrompre jusqu’à extinction complète.
- Le champ tension du LUT (bits 28:12) n’est pas vérifié dans les sources.

## Cluster bloqué sous la cible

Une ancienne requête QoS peut le brider. Le module ne déplace que celles restées à l’ancien maximum stock (`CPU_GUARD_STALE_TOP=0` désactive, `CPU_GUARD_FORCE_MAX=1` est l’ancien mode).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Si tout est normal mais que ça baisse encore, la limite est dans le firmware.

## Temproot

Un redémarrage complet retire le root ; le soft reboot (`/data/adb/ksud soft-reboot`) garde root et OC.
