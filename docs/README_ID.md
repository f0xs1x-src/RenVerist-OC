[English](README.md) | **Bahasa Indonesia** | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# RenVerist

Overclock GPU dan CPU di HP Samsung dengan MediaTek MT6789 (Helio G99), One UI 9 dan Linux 6.12. Bentuknya module KernelSU, clock bisa diganti langsung dari WebUI.

> [!WARNING]
> Module ini maksa load kode kernel yang nulis langsung ke struktur kernel dan register hardware. Bisa aja hang, reboot, data hilang, overheat, bahkan bootloop. Risiko ditanggung sendiri.

## Perangkat yang didukung

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC dan driver vendornya sama, tapi tabel DVFS, margin voltase, dan thermal bisa beda, bahkan antar unit.

## Instalasi

1. Ambil `renverist-oc.zip` dari release atau hasil CI.
2. Di KernelSU Manager, buka **Modules > Install from storage** lalu pilih zip-nya.
3. Reboot (jika memakai temproot bisa pakai soft-reboot).
4. Buka WebUI module-nya.

Installer ngecek model dan versi One UI, lalu nge-patch `.ko` biar cocok sama kernel lu. Kalau kernel berubah, di-patch ulang pas boot.

## Khusus temproot

Di mode temproot, cara update maupun uninstall berbeda dengan cara yang biasanya dilakukan di mode root:

### Update

1. Ambil `renverist-oc-latest.zip` dari release atau hasil CI.
2. Di KernelSU Manager, buka **Modules > Install from storage** lalu pilih zip yang akan diupdate.
3. Soft-reboot lalu jika selesai lakukan **Reboot penuh**.
4. Jalankan lagi akses temproot lalu soft-reboot.

### Uninstall

1. Di KernelSU Manager, buka **Modules > pilih `RenVerist`** lalu nonaktifkan dan klik uninstall.
2. soft-reboot lalu jika selesai lakukan **Reboot penuh**.
3. Jalankan lagi akses temproot lalu soft-reboot.

Mengapa langkah seperti itu harus dilakukan di mode temproot?, karena kernel module (.ko) tidak bisa diganti atau dilepas ketika Android masih uptime, mangkanya langkah reboot diperlukan untuk update atau uninstall.

## Pemakaian

| Kontrol | Fungsi |
|---|---|
| GPU | Pilih preset atau isi clock sendiri, lalu **Apply GPU** |
| CPU | Pilih preset little dan big, lalu **Apply CPU** |
| Apply on boot | Pasang lagi profil tersimpan tiap boot |
| Restore stock | Balik ke stock sampai apply atau boot berikutnya |
| Advanced presets | Buka clock yang lebih tinggi |

Clock baru disimpan setelah apply berhasil.

> [!CAUTION]
> Jangan set GPU dan CPU sama-sama tinggi saat beban berat dan lama. HP bisa hard reset, dan WebUI nggak bakal ngelarang.

## Konfigurasi

Setting ada di `config/config.prop` (biasanya di `/data/adb/modules/renverist-oc/`).

| Key | Fungsi |
|---|---|
| `AUTO_APPLY` | Saklar utama apply saat boot |
| `AUTO_GPU`, `AUTO_CPU` | Bagian mana yang di-apply saat boot |
| `ADVANCED_PRESETS` | Izinkan clock Advanced saat boot |
| `GPU_TARGET_KHZ` | Clock GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Clock CPU, dibulatkan per 50 MHz |
| `GPU_VOLT_OFFSET_RAW` | Trim voltase GPU |
| `CPU_VOLT_OFFSET_RAW` | Trim voltase cluster little |
| `GPU_FAULT_GUARD` | Balik ke stock kalau muncul Mali fault |

Model yang diizinkan dan cek One UI diatur di `config/device_profile.prop`.

## Voltase

Satuan raw = 10 uV (`80625` = 806.25 mV). GPU dan CPU little dihitung dari tabel chip lu sendiri, CPU big tetap stock.

Mau undervolt GPU? Turunin `GPU_VOLT_OFFSET_RAW` per 625, stress test 10-15 menit, cek `dmesg`. Kalau muncul fault, mundur dua step. Set `AUTO_APPLY=0` selama tes. Buat harian, pakai preset rendah aja.

## Diagnostik dan recovery

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
su -c "sh $M/scripts/selftest.sh"            # read-only checks
su -c "sh $M/scripts/selftest.sh apply"      # apply, record, restore
su -c "sh $M/scripts/selftest.sh watch 60"   # record while something is running
```

- Apply sukses nunjukin `OK:` di `gpu_oc_result` dan `cpu_oc_result`.
- Kalau HP nggak bertahan 180 detik setelah boot apply, `AUTO_APPLY` jadi `0`.
- Setelah dua kali gagal load, module berhenti nyoba. Beresin masalahnya, lalu hapus `state/boot_attempts`.
- Kalau `.ko` nggak bisa di-unload, disable module lalu reboot.

## Build

Jalanin workflow **Build** di GitHub dan isi `kernel_release` pakai `uname -r`, atau build sendiri dengan kernel tree yang siap (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Symbol kernel baru harus ditambahin ke `config/Module.symvers`.

## Dokumen lain

- [Isi module](ksu_module/README_ID.md)
- [Catatan teknis](PORT_NOTES_MT6789_ID.md)
- [Kredit](CREDITS_ID.md)

## Lapor bug

Buka GitHub issue atau hubungi [@f0xs1xsrc](https://t.me/f0xs1xsrc). Sertakan model, build One UI, `uname -r`, versi module, output `verify.sh`, 80 baris terakhir `load.log`, dump `cpu_lut_table`, dan cara reproduksinya.

## Lisensi

GPL-2.0, lihat [`LICENSE`](../LICENSE). Source kernel Samsung ada di [Samsung Open Source](https://opensource.samsung.com).
