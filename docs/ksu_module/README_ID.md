[English](README.md) | **Bahasa Indonesia** | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Isi module

`.ko` bawaan dikirim belum di-patch, lalu di-patch di HP. Cara pakai ada di [README utama](../README_ID.md).

## Struktur

| Path | Fungsi |
|---|---|
| `customize.sh` | Cek perangkat, patch `.ko`, migrasi config |
| `service.sh` | Load saat boot |
| `uninstall.sh` | Balikin stock dan bersih-bersih |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Apply atau balikin clock |
| `system/bin/mtkvolt` | Hitung voltase GPU (hasil kompilasi Rust di `system/bin/src/mtkvolt` dengan Cargo) |
| `scripts/oc_lib.sh` | Variabel dan helper bersama |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Diagnostik |
| `config/` | Setting, perangkat yang diizinkan, CRC tambahan |
| `system/bin/kopatch` | Patch CRC dan `vermagic` (source di `system/bin/src/`) |
| `webroot/`, `state/` | WebUI, status dan log |

## Instalasi dan boot

1. Installer ngecek model dan One UI, ngumpulin CRC dari module vendor plus `extra_crcs.map`, lalu patch `.ko`.
2. Build lama di-unload kalau bisa, folder duplikat dinonaktifin, setting lama dipindahin (batas aman nggak ikut).
3. Saat boot: cek perangkat, patch ulang kalau kernel berubah, load module (maksimal dua kali gagal), lalu apply kalau `AUTO_APPLY=1`.

## Cara apply

GPU naik per 100 MHz. CPU dibulatkan ke bawah per 50 MHz, tiap step nulis clock dan voltase little sekaligus. Ada batas maksimum keras.

## Manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Kompatibilitas

CRC cocok bukan berarti layout struct kernel cocok. Siapin cara recovery.
