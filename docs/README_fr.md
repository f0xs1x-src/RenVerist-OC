[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | **Français** | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Overclocking du GPU et du CPU sur les téléphones Samsung avec MediaTek MT6789 (Helio G99), One UI 9 et Linux 6.12. C’est un module KernelSU, les fréquences se changent depuis sa WebUI.

> [!WARNING]
> Le module charge de force du code noyau qui écrit directement dans les structures et les registres matériels. Blocages, redémarrages, perte de données, surchauffe ou bootloop possibles. À vos risques.

## Appareils pris en charge

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

Le SoC et les pilotes sont identiques, mais les tables DVFS, les marges de tension et la thermique peuvent varier, même entre deux exemplaires.

## Installation

1. Récupérez `renverist-oc.zip` depuis une release ou la CI.
2. Dans KernelSU Manager, ouvrez **Modules > Installer depuis le stockage** et choisissez le zip.
3. Redémarrez (en temproot, un soft reboot suffit).
4. Ouvrez la WebUI du module depuis KernelSU Manager.

L’installateur vérifie le modèle et One UI puis patche le `.ko` pour votre noyau. Si le noyau change, il repatche au démarrage.

## Spécial temproot

En temproot, la mise à jour et la désinstallation diffèrent d’un root classique :

### Mise à jour

1. Récupérez `renverist-oc-latest.zip` depuis une release ou la CI.
2. Dans KernelSU Manager, ouvrez **Modules > Installer depuis le stockage** et choisissez le nouveau zip.
3. Faites un soft reboot, puis un **redémarrage complet**.
4. Réactivez temproot, puis faites un soft reboot.

### Désinstallation

1. Dans KernelSU Manager, ouvrez **Modules > `RenVerist`**, désactivez-le puis désinstallez.
2. Faites un soft reboot, puis un **redémarrage complet**.
3. Réactivez temproot, puis faites un soft reboot.

Pourquoi ces étapes ? Le module noyau (`.ko`) ne peut pas être remplacé ni retiré tant qu’Android tourne, d’où les redémarrages.

## Utilisation

| Contrôle | Rôle |
|---|---|
| GPU | Choisissez un preset ou saisissez une fréquence, puis **Apply GPU** |
| CPU | Choisissez les presets little et big, puis **Apply CPU** |
| Apply on boot | Réapplique le profil à chaque démarrage |
| Restore stock | Retour au stock jusqu’au prochain apply ou démarrage |
| Advanced presets | Débloque des fréquences plus élevées |

La fréquence n’est enregistrée qu’après un apply réussi.

> [!CAUTION]
> Ne poussez pas GPU et CPU ensemble sous une charge lourde et longue. Le téléphone peut redémarrer brutalement et la WebUI ne l’empêche pas.

## Configuration

Les réglages sont dans `config/config.prop` (en général dans `/data/adb/modules/renverist-oc/`).

| Clé | Rôle |
|---|---|
| `AUTO_APPLY` | Interrupteur principal au démarrage |
| `AUTO_GPU`, `AUTO_CPU` | Ce qui est appliqué au démarrage |
| `ADVANCED_PRESETS` | Autorise les fréquences Advanced au démarrage |
| `GPU_TARGET_KHZ` | Fréquence GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Fréquences CPU |
| `GPU_VOLT_OFFSET_RAW` | Ajustement de tension GPU |
| `CPU_VOLT_OFFSET_RAW` | Ajustement de tension little |
| `GPU_FAULT_GUARD` | Retour au stock en cas de fautes Mali |

Les modèles autorisés et la vérification One UI sont dans `config/device_profile.prop`.

## Tension

L’unité raw vaut 10 uV (`80625` = 806.25 mV).

GPU et little sont calculés depuis les tables de votre puce, big reste stock.

Undervolt du GPU ? Baissez `GPU_VOLT_OFFSET_RAW` par pas de 625, testez 10 à 15 minutes et cherchez des fautes Mali dans `dmesg`. En cas de faute, remontez de deux pas. Gardez `AUTO_APPLY=0` pendant les tests. Au quotidien, restez sur les presets bas.

## Diagnostic et récupération

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Pour diagnostiquer, appuyez sur **Action** sur le module dans votre gestionnaire. Chaque vérification est marquée PASS, WARN ou FAIL et le rapport est enregistré dans `Download/RenVerist/`. Joignez-le à vos rapports de bug.

- Un apply réussi affiche `OK:` dans `gpu_oc_result` et `cpu_oc_result`.
- Si le téléphone ne tient pas 180 secondes après l’apply au démarrage, `AUTO_APPLY` passe à `0`.
- Après deux chargements ratés, le module arrête. Corrigez puis supprimez `state/boot_attempts`.
- Si le `.ko` ne se décharge pas, désactivez le module et redémarrez.

## Compilation

Lancez le workflow **Build** avec votre `uname -r` dans `kernel_release`, ou compilez avec un arbre noyau préparé (`CONFIG_KALLSYMS_ALL=y`) :

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Ajoutez les nouveaux symboles noyau à `config/Module.symvers`.

## Autres documents

- [Intérieur du module](ksu_module/README_fr.md)
- [Notes techniques](PORT_NOTES_MT6789_fr.md)
- [Crédits](CREDITS_fr.md)

## Signaler un bug

Ouvrez une issue ou contactez [@f0xs1xsrc](https://t.me/f0xs1xsrc) avec modèle, build One UI, `uname -r`, version du module, sortie de `verify.sh`, les 80 dernières lignes de `load.log`, `cpu_lut_table` et les étapes pour reproduire.

## Licence

GPL-2.0, voir [`LICENSE`](../LICENSE). Sources du noyau sur [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
