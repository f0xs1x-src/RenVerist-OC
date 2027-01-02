[English](README.md) | **Bahasa Indonesia** | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Modul KernelSU untuk melakukan overclock GPU dan CPU pada ponsel Samsung dengan MediaTek MT6789 (Helio G99), One UI 9, dan Linux 6.12. Clock dapat diubah langsung melalui WebUI.

> [!WARNING]
> Modul ini memuat paksa kode kernel yang menulis langsung ke struktur kernel dan register perangkat keras. Perangkat dapat mengalami hang, reboot, kehilangan data, panas berlebih, atau bootloop. Gunakan dengan risiko Anda sendiri.

## Perangkat yang didukung

| Model | Perangkat |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

Semua model di atas memakai SoC dan driver vendor yang sama. Meskipun begitu, tabel DVFS, margin voltase, dan perilaku termalnya bisa berbeda, bahkan antarunit dengan model yang sama.

## Instalasi

1. Unduh `renverist-oc.zip` dari halaman release atau hasil CI.
2. Di KernelSU Manager, buka **Modules > Install from storage**, lalu pilih file zip tersebut.
3. Mulai ulang perangkat. Pengguna temproot cukup melakukan soft reboot.
4. Buka WebUI modul dari KernelSU Manager.

Installer memeriksa model dan versi One UI, kemudian menyesuaikan file `.ko` dengan kernel perangkat. Jika kernel berubah, penyesuaian dilakukan kembali saat boot.

## Khusus temproot

Pada mode temproot, cara memperbarui dan menghapus modul berbeda dengan mode root biasa.

### Memperbarui

1. Unduh `renverist-oc-latest.zip` dari halaman release atau hasil CI.
2. Di KernelSU Manager, buka **Modules > Install from storage**, lalu pilih file zip yang baru.
3. Lakukan soft reboot. Setelah selesai, lakukan **reboot penuh**.
4. Aktifkan kembali temproot, lalu lakukan soft reboot.

### Menghapus

1. Di KernelSU Manager, buka **Modules > `RenVerist`**, nonaktifkan modul, lalu pilih uninstall.
2. Lakukan soft reboot. Setelah selesai, lakukan **reboot penuh**.
3. Aktifkan kembali temproot, lalu lakukan soft reboot.

Langkah tersebut diperlukan karena kernel module (`.ko`) tidak dapat diganti atau dilepas selama Android masih berjalan.

## Pemakaian

| Kontrol | Fungsi |
|---|---|
| GPU | Pilih preset atau isi clock sendiri, lalu tekan **Terapkan GPU** |
| CPU | Pilih preset core kecil dan core besar, lalu tekan **Terapkan CPU** |
| Terapkan saat boot | Menerapkan kembali profil tersimpan setiap kali boot |
| Kembalikan ke bawaan | Memakai clock bawaan sampai diterapkan lagi atau sampai boot berikutnya |
| Preset menu Advanced | Membuka pilihan clock yang lebih tinggi |

Clock hanya disimpan setelah berhasil diterapkan.

> [!CAUTION]
> Hindari memasang clock GPU dan CPU yang sama-sama tinggi saat beban berat dalam waktu lama. Ponsel dapat mengalami hard reset, dan WebUI tidak mencegah kombinasi tersebut.

## Konfigurasi

Pengaturan disimpan di `config/config.prop`, biasanya di `/data/adb/modules/renverist-oc/`.

| Key | Fungsi |
|---|---|
| `AUTO_APPLY` | Sakelar utama penerapan saat boot |
| `AUTO_GPU`, `AUTO_CPU` | Bagian yang diterapkan saat boot |
| `ADVANCED_PRESETS` | Mengizinkan clock Advanced saat boot |
| `GPU_TARGET_KHZ` | Clock GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Clock CPU |
| `GPU_VOLT_OFFSET_RAW` | Penyesuaian voltase GPU |
| `CPU_VOLT_OFFSET_RAW` | Penyesuaian voltase cluster kecil |
| `GPU_FAULT_GUARD` | Kembali ke bawaan jika muncul Mali fault setelah penerapan |

Daftar model yang diizinkan dan pemeriksaan One UI diatur di `config/device_profile.prop`.

## Voltase

Satu satuan raw setara 10 uV (`80625` = 806,25 mV).

Voltase GPU dan CPU kecil dihitung dari tabel chip perangkat Anda, sedangkan voltase CPU besar tetap bawaan.

Untuk melakukan undervolt GPU, turunkan `GPU_VOLT_OFFSET_RAW` sebesar 625 setiap langkah, lakukan stress test selama 10–15 menit, lalu periksa `dmesg` untuk mencari Mali fault. Jika muncul fault, naikkan kembali dua langkah. Biarkan `AUTO_APPLY=0` selama pengujian. Untuk pemakaian harian, disarankan memakai preset rendah.

## Diagnostik dan pemulihan

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Untuk mendiagnosis masalah, tekan tombol **Action** pada modul di aplikasi manager. Setiap pemeriksaan ditandai PASS, WARN, atau FAIL, dan laporannya disimpan di `Download/RenVerist/`. Lampirkan file tersebut saat melaporkan bug.

- Penerapan yang berhasil menampilkan `OK:` pada `gpu_oc_result` dan `cpu_oc_result`.
- Jika ponsel tidak bertahan 180 detik setelah penerapan saat boot, `AUTO_APPLY` diubah menjadi `0`.
- Setelah dua kali gagal memuat, modul berhenti mencoba. Perbaiki penyebabnya, lalu hapus `state/boot_attempts`.
- Jika `.ko` tidak dapat dilepas, nonaktifkan modul lalu mulai ulang perangkat.

## Build

Jalankan workflow **Build** di GitHub dengan mengisi `kernel_release` sesuai hasil `uname -r`, atau build sendiri memakai kernel tree yang sudah disiapkan (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Jika modul mulai memakai symbol kernel baru, tambahkan symbol tersebut ke `config/Module.symvers`.

## Dokumen lain

- [Isi modul](ksu_module/README_ID.md)
- [Catatan teknis](PORT_NOTES_MT6789_ID.md)
- [Kredit](CREDITS_ID.md)

## Melaporkan bug

Buka GitHub issue atau hubungi [@f0xs1xsrc](https://t.me/f0xs1xsrc). Sertakan model, build One UI, `uname -r`, versi modul, keluaran `verify.sh`, 80 baris terakhir `load.log`, dump `cpu_lut_table`, dan langkah untuk memunculkan masalahnya.

## Lisensi

GPL-2.0, lihat [`LICENSE`](../LICENSE). Source kernel Samsung tersedia di [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
