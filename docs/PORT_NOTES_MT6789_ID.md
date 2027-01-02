[English](PORT_NOTES_MT6789.md) | **Bahasa Indonesia** | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Catatan teknis: Samsung MT6789 (One UI 9 / Linux 6.12)

Dokumen ini menjelaskan cara kerja internal modul. Cara pemakaian ada di [`README_ID.md`](README_ID.md).

## Satu `.ko` untuk beberapa model

`overclock_mt6789.ko` yang sama mencakup semua model yang didukung karena disesuaikan langsung di ponsel:

- Driver (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) dicari berdasarkan nama symbol, bukan alamat tetap.
- `kopatch` menulis ulang `vermagic` agar cocok dengan `uname -r` ponsel.
- CRC diambil dari modul di ponsel. `config/extra_crcs.map` mengisi kekurangannya.
- Jika masih ada CRC yang kurang, patch dinyatakan gagal, bukan melewati pemeriksaan.
- Modul memiliki tabel versi basic dan extended, sehingga `kopatch` melaporkan setiap symbol yang diimpor dua kali (67 symbol, 134 entri).

Yang bisa berbeda tiap perangkat: tabel DVFS/OPP, AVS, tabel daya, dan kebijakan termal. `patch_em_table()` hanya mengubah frekuensi state teratas (bukan `power`/`cost`) dan tidak mengembalikannya saat modul dilepas.

`config/Module.symvers` hanya untuk modpost saat build. CRC-nya diganti saat instalasi.

## Memeriksa perangkat baru

1. Jalankan `scripts/verify.sh`. `state/load.log` seharusnya menampilkan `re-patched OK` atau `module: loaded`.
2. Dump `cpu_lut_table`: `sw_freq(RAM)` dan `hw_freq(MMIO)` harus sama-sama `OK`.
3. Dump `gpu_signed_opp_table` untuk melihat voltase chip itu sendiri.
4. Dengan `AUTO_APPLY=0`, terapkan satu langkah secara manual sambil memantau `dmesg` dan suhu.

Parameter ada di `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Baris 0 dilewati karena OC yang sedang aktif menimpanya.
- Step mengikuti kurva chip, dengan batas bawah dan atas.
- Hasilnya dibulatkan ke atas ke step PMIC (625 raw, 1 raw = 10 uV).
- Tanpa tabel runtime, modul memakai snapshot bawaan terhadap anchor vendor.

## CPU

`apply_oc.sh` menaikkan clock bertahap. Setiap langkah menulis clock dan voltase cluster kecil dalam satu pembaruan LUT, lalu writer dimatikan.

- **Little:** voltase diambil dari baris LUT 1 dan 3.
- **Big:** tetap di voltase bawaan. `vproc12` ditangani EEM/MCUPM, jadi field voltase LUT tidak berpengaruh di sana.

## Batasan yang diketahui

- Tidak ada antarmuka `/dev/mem` atau EEM/phyvolt, sehingga tabel USRAM/EEM dan voltase cluster besar tidak bisa diatur.
- Kebijakan termal bawaan masih bisa menurunkan clock saat ponsel panas.
- Jangan biarkan `CPU_VOLT_WRITE_ENABLE=1` tetap aktif. Penulisan berulang bisa merusak LUT sampai perangkat dimatikan sepenuhnya.
- Field voltase LUT (bit 28:12) belum terverifikasi di source.

## Cluster tertahan di bawah target

cpufreq menghitung ulang `policy->max` dari permintaan QoS. Permintaan yang masih berada di batas atas bawaan lama bisa menahan cluster satu step di bawah clock OC.

- Modul hanya memindahkan permintaan yang tertinggal di batas lama. Kunci buatanmu sendiri dan batas termal tidak diubah.
- Matikan fitur ini dengan `CPU_GUARD_STALE_TOP=0`.
- Perilaku lama yang memaksa `policy->max` adalah `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Jika keduanya terlihat normal tetapi clock cluster masih turun, batasannya ada di firmware. Sertakan keluaran `cpu_limits` dan `dmesg | grep overclock_mt6789` di laporanmu.

## Temproot

Reboot penuh menghilangkan root sampai temproot dijalankan lagi. Soft reboot (`/data/adb/ksud soft-reboot`) mempertahankan root dan OC yang aktif.
