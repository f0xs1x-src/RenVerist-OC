[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | **Türkçe** | [Tiếng Việt](README_vi.md)

# Modülün içi

`.ko` yamasız gelir ve telefonda yamalanır. Kullanım için bkz. [README](../README_tr.md).

## Yapı

| Yol | Ne yapar |
|---|---|
| `customize.sh` | Cihaz kontrolü, yama, ayar taşıma |
| `service.sh` | Açılışta yükler |
| `uninstall.sh` | Stoka döner ve temizler |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Frekans uygular veya geri alır |
| `scripts/gpu_auto_volt` | GPU voltajını hesaplar |
| `scripts/oc_lib.sh` | Ortak değişken ve fonksiyonlar |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Tanılama |
| `config/` | Ayarlar, izinli cihazlar, ek CRC |
| `system/bin/kopatch` | CRC ve `vermagic` yaması |
| `webroot/`, `state/` | WebUI, durum ve loglar |

## Kurulum ve açılış

1. Model ve One UI'yi kontrol eder, vendor modülleri ve `extra_crcs.map`'ten CRC toplayıp yamalar.
2. Mümkünse eski sürümü kaldırır, kopya klasörleri kapatır, ayarları taşır (güvenlik sınırları hariç).
3. Açılışta kontrol eder, çekirdek değiştiyse yeniden yamalar, yükler (en fazla iki hata), `AUTO_APPLY=1` ise uygular.

## Uygulama şekli

GPU 100 MHz adımlarla çıkar. CPU 50 MHz'e aşağı yuvarlanır, her adımda frekans ve little voltajı birlikte yazılır. Sabit tavanlar vardır.

## Elle kullanım

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Uyumluluk

CRC'nin tutması çekirdek yapılarının uyduğu anlamına gelmez. Kurtarma yolun olsun.
