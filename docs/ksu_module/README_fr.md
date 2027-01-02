[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | **Français** | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Fonctionnement interne du module

Le contenu du module KernelSU. Le `overclock_mt6789.ko` fourni est livré non patché puis patché sur le téléphone. Pour l’utilisation, voir le [README principal](../README_fr.md).

## Structure

| Chemin | Rôle |
|---|---|
| `customize.sh` | Vérification de l’appareil, patch du `.ko` et migration de la configuration à l’installation |
| `service.sh` | Charge tout au démarrage |
| `uninstall.sh` | Restaure les réglages d’origine et nettoie les fichiers du module |
| `scripts/apply_oc.sh` | Applique le profil GPU/CPU |
| `scripts/restore_oc.sh` | Rétablit les fréquences d’origine |
| `system/bin/gpuvolt` | Calcule la tension GPU (compilé depuis Rust dans `system/bin/src/gpuvolt` avec Cargo) |
| `scripts/oc_lib.sh` | Variables et fonctions partagées |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnostics |
| `config/config.prop` | Réglages de fréquence, tension et démarrage |
| `config/device_profile.prop` | Modèles et version One UI autorisés |
| `config/extra_crcs.map` | CRC de secours pour les symboles qu’aucun module de l’appareil n’importe |
| `system/bin/kopatch` | Patche les CRC et `vermagic` |
| `system/bin/src/` | Sources de `kopatch` et `gpuvolt`, non livrées |
| `webroot/` | WebUI compilée |
| `state/` | État d’exécution et journaux |

## Installation

1. Vérifie le modèle et la version majeure de One UI. Si `EXPECTED_MODELS` est absent ou vide, l’appareil est refusé.
2. Collecte les CRC des symboles depuis `/system_dlkm/lib/modules`, `/vendor/lib/modules` et `/vendor_dlkm/lib/modules`. `extra_crcs.map` ne fait que combler les manques.
3. Patche les CRC et réécrit `vermagic` pour correspondre à `uname -r`. L’installation s’arrête si un symbole n’a pas de CRC.
4. Gère les anciennes versions : les décharge si possible (sinon demande un redémarrage), désactive les dossiers de module en double et supprime les copies égarées.
5. Reprend vos choix de l’ancien `config.prop` (fréquences, options de démarrage, ajustement de tension). Les paliers et limites de sécurité viennent toujours du nouveau fichier.

## Démarrage

1. Revérifie l’appareil et repatche si le noyau a changé.
2. Attend Android et `gpufreqv2`.
3. Charge le module. Après deux échecs, il abandonne.
4. Exécute `apply_oc.sh`, qui n’applique que si `AUTO_APPLY=1`.

Avec `ADVANCED_PRESETS=0`, une application au démarrage qui trouve une fréquence Advanced se replie sur une plus sûre. Le fichier de configuration n’est pas modifié. Lancer `gpu` ou `cpu` à la main ignore ce repli.

## Fonctionnement de l’application

- La fréquence GPU monte par paliers de 100 MHz et atteint exactement la cible.
- La fréquence CPU monte par paliers de 50 MHz et atteint exactement la cible. Chaque palier écrit ensemble la fréquence et la tension du petit cluster, puis désactive l’écriture de tension.
- Des plafonds stricts s’appliquent au GPU et aux deux clusters CPU.
- `applied_state` est lié au module chargé, les mêmes valeurs ne sont donc pas écrites deux fois.

## Utilisation manuelle

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilité

Un CRC patché ne garantit pas que les structures du noyau correspondent. Un autre build du noyau peut toujours faire planter le téléphone, gardez donc un moyen de récupération.
