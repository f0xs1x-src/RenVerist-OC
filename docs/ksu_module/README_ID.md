[English](README.md) | **Bahasa Indonesia** | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Isi modul

Isi modul KernelSU ini. `overclock_mt6789.ko` disertakan dalam keadaan belum di-patch, lalu di-patch di ponsel. Cara pemakaian ada di [README utama](../README_ID.md).

## Struktur

| Path | Fungsi |
|---|---|
| `customize.sh` | Pemeriksaan perangkat, patch `.ko`, dan migrasi konfigurasi saat instalasi |
| `service.sh` | Memuat semuanya saat boot |
| `uninstall.sh` | Mengembalikan kondisi bawaan dan membersihkan file modul |
| `scripts/apply_oc.sh` | Menerapkan profil GPU/CPU |
| `scripts/restore_oc.sh` | Mengembalikan clock bawaan |
| `system/bin/gpuvolt` | Menghitung voltase GPU (dibangun dari Rust di `system/bin/src/gpuvolt` dengan Cargo) |
| `scripts/oc_lib.sh` | Variabel dan fungsi bersama |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Diagnostik |
| `config/config.prop` | Pengaturan clock, voltase, dan boot |
| `config/device_profile.prop` | Model dan versi One UI yang diizinkan |
| `config/extra_crcs.map` | CRC cadangan untuk symbol yang tidak diimpor modul perangkat mana pun |
| `system/bin/kopatch` | Mem-patch CRC dan `vermagic` |
| `system/bin/src/` | Source `kopatch` dan `gpuvolt`, tidak ikut dikirim |
| `webroot/` | WebUI hasil build |
| `state/` | Status runtime dan log |

## Instalasi

1. Memeriksa model dan versi mayor One UI. Jika `EXPECTED_MODELS` tidak ada atau kosong, perangkat ditolak.
2. Mengumpulkan CRC symbol dari `/system_dlkm/lib/modules`, `/vendor/lib/modules`, dan `/vendor_dlkm/lib/modules`. `extra_crcs.map` hanya mengisi kekurangannya.
3. Mem-patch CRC dan menulis ulang `vermagic` sesuai `uname -r`. Instalasi berhenti jika ada symbol tanpa CRC.
4. Menangani build lama: melepasnya jika bisa (jika tidak, kamu diminta reboot), menonaktifkan folder modul ganda, dan menghapus salinan yang tercecer.
5. Membawa pilihanmu dari `config.prop` lama (clock, sakelar boot, penyesuaian voltase). Step dan batas aman selalu diambil dari file baru.

## Boot

1. Memeriksa perangkat lagi dan mem-patch ulang jika kernel berubah.
2. Menunggu Android dan `gpufreqv2`.
3. Memuat modul. Setelah dua kali gagal, modul berhenti mencoba.
4. Menjalankan `apply_oc.sh`, yang hanya menerapkan jika `AUTO_APPLY=1`.

Dengan `ADVANCED_PRESETS=0`, penerapan saat boot yang menemukan clock Advanced akan turun ke clock yang lebih aman. File konfigurasi tidak diubah. Menjalankan `gpu` atau `cpu` secara manual melewati fallback ini.

## Cara penerapan

- Clock GPU dinaikkan bertahap per 100 MHz sampai tepat di target.
- Clock CPU dinaikkan bertahap per 50 MHz sampai tepat di target. Setiap langkah menulis clock dan voltase cluster kecil sekaligus, lalu mematikan writer voltase.
- Batas maksimum diberlakukan untuk GPU dan kedua cluster CPU.
- `applied_state` terikat pada modul yang termuat, jadi nilai yang sama tidak ditulis dua kali.

## Penerapan manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Kompatibilitas

CRC yang sudah di-patch bukan berarti layout struct kernel cocok. Build kernel yang berbeda masih bisa membuat ponsel crash, jadi siapkan cara pemulihan.
