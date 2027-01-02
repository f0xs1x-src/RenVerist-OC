[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | **Français** | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notes techniques : Samsung MT6789 (One UI 9 / Linux 6.12)

Ce document décrit le fonctionnement interne. Pour l’utilisation, voir [`README_fr.md`](README_fr.md).

## Un seul `.ko` pour plusieurs modèles

Le même `overclock_mt6789.ko` couvre tous les modèles pris en charge, car il est ajusté sur le téléphone :

- Les pilotes (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) sont trouvés par nom de symbole, pas par adresses fixes.
- `kopatch` réécrit `vermagic` pour correspondre au `uname -r` du téléphone.
- Les CRC proviennent des modules du téléphone. `config/extra_crcs.map` comble les manques.
- S’il manque encore un CRC, le patch échoue au lieu d’ignorer la vérification.
- Le module possède la table de versions basique et l’étendue, donc `kopatch` signale chaque symbole importé deux fois (67 symboles, 134 entrées).

Peuvent varier selon l’appareil : tables DVFS/OPP, AVS, table de puissance et politique thermique. `patch_em_table()` ne modifie que la fréquence de l’état le plus haut (pas `power`/`cost`) et ne la restaure pas au déchargement.

`config/Module.symvers` ne sert qu’à modpost lors du build. Ses CRC sont remplacés à l’installation.

## Vérifier un nouvel appareil

1. Lancez `scripts/verify.sh`. `state/load.log` doit afficher `re-patched OK` ou `module: loaded`.
2. Exportez `cpu_lut_table` : `sw_freq(RAM)` et `hw_freq(MMIO)` doivent tous deux être `OK`.
3. Exportez `gpu_signed_opp_table` pour voir les tensions propres à la puce.
4. Avec `AUTO_APPLY=0`, appliquez un palier à la main en surveillant `dmesg` et la température.

Les paramètres se trouvent dans `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- La ligne 0 est ignorée car un OC actif l’écrase.
- Le pas suit la courbe de la puce, avec une limite basse et haute.
- Le résultat est arrondi au pas PMIC supérieur (625 raw, 1 raw = 10 uV).
- Sans table d’exécution, repli sur l’instantané d’origine par rapport aux points d’ancrage du constructeur.

## CPU

`apply_oc.sh` monte les fréquences palier par palier. Chaque palier écrit la fréquence et la tension du petit cluster en une seule mise à jour de la LUT, puis l’écriture est désactivée.

- **Little :** la tension provient des lignes 1 et 3 de la LUT.
- **Big :** reste à la tension d’origine. `vproc12` est géré par EEM/MCUPM, le champ de tension de la LUT n’y a donc aucun effet.

## Limites connues

- Pas d’interface `/dev/mem` ni EEM/phyvolt, donc les tables USRAM/EEM et la tension du gros cluster ne sont pas réglables.
- La politique thermique d’origine peut toujours réduire les fréquences quand le téléphone chauffe.
- Ne laissez pas `CPU_VOLT_WRITE_ENABLE=1` activé. Des écritures répétées peuvent corrompre la LUT jusqu’à l’extinction complète.
- Le champ de tension de la LUT (bits 28:12) n’est pas vérifié dans les sources.

## Cluster bloqué sous la cible

cpufreq recalcule `policy->max` à partir des requêtes QoS. Une requête restée sur l’ancien maximum d’origine peut maintenir un cluster un palier sous la fréquence OC.

- Le module ne déplace que les requêtes restées sur l’ancienne limite. Vos propres verrous et les limites thermiques sont laissés intacts.
- Désactivez cela avec `CPU_GUARD_STALE_TOP=0`.
- L’ancien comportement qui force `policy->max` est `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Si les deux semblent normaux et que le cluster chute encore, la limite est dans le firmware. Joignez à votre rapport la sortie de `cpu_limits` et `dmesg | grep overclock_mt6789`.

## Temproot

Un redémarrage complet fait perdre le root jusqu’à relancer temproot. Un soft reboot (`/data/adb/ksud soft-reboot`) conserve le root et l’OC actif.
