[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | **Français** | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Intérieur du module

Le `.ko` fourni n’est pas patché, il l’est sur le téléphone. Pour l’utilisation, voir le [README](../README_fr.md).

## Structure

| Chemin | Rôle |
|---|---|
| `customize.sh` | Vérifie l’appareil, patche, migre la config |
| `service.sh` | Chargement au démarrage |
| `uninstall.sh` | Retour au stock et nettoyage |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Applique ou annule les fréquences |
| `scripts/gpu_auto_volt` | Calcule la tension GPU |
| `scripts/oc_lib.sh` | Variables et fonctions communes |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Diagnostic |
| `config/` | Réglages, appareils autorisés, CRC en plus |
| `system/bin/kopatch` | Patche CRC et `vermagic` |
| `webroot/`, `state/` | WebUI, état et logs |

## Installation et démarrage

1. Vérifie modèle et One UI, collecte les CRC des modules vendeur et `extra_crcs.map`, puis patche.
2. Décharge les anciennes versions si possible, désactive les doublons, migre les réglages (sauf limites de sécurité).
3. Au démarrage : vérification, repatch si le noyau a changé, chargement (deux échecs maximum), apply si `AUTO_APPLY=1`.

## Déroulement

Le GPU monte par pas de 100 MHz. Le CPU est arrondi à 50 MHz inférieur et chaque pas écrit fréquence et tension little ensemble. Des plafonds fixes s’appliquent.

## Utilisation manuelle

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilité

Un CRC correct ne garantit pas que les structures noyau correspondent. Prévoyez une récupération.
