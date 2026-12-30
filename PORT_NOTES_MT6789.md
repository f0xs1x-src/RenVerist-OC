# Catatan teknis: Samsung MT6789 (One UI 9 / Linux 6.12)

Data uji dan temuan engineering. Panduan pemakaian ada di [`README.md`](README.md).

Semua angka berasal dari satu unit Galaxy A07 4G. A15, A16, A17, dan A24 4G diterima installer, tetapi clock, voltase, dan thermal-nya belum diukur.

## Unit uji

| Item | Nilai |
|---|---|
| Model | `SM-A075F`, One UI `90000` |
| Kernel awal | `6.12.69-android16-6-abA075FXXU7DZJ5-4k` |
| Kernel final | `6.12.69-android16-6-abA075FXXS7DZK3-4k` |
| SoC | MT6789, 6x A55 + 2x A76 |
| CPU stock | little 2.0 GHz, big 2.2 GHz |
| GPU working table | 38 OPP, teratas 1003000 kHz @ 76250 |
| GPU signed table | 45 OPP, teratas 1100000 kHz @ 80000 |
| Root | KernelSU via temproot |

## Portabilitas satu `.ko`

- Driver (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) dicari lewat nama symbol, bukan alamat tetap.
- `kopatch` menulis ulang `vermagic` sesuai `uname -r` perangkat.
- CRC diambil dari module vendor di perangkat. Symbol yang tidak ada di sana diambil dari `config/extra_crcs.map`.
- Symbol yang tetap tidak ditemukan di-resolve by name (`--prune-missing`).

Yang berbeda per perangkat: tabel DVFS/OPP, AVS, EM/power table, dan kebijakan thermal. Fallback `CPU_BIG_STOCK_VOLT_RAW` dan `GPU_TARGET_VOLT` memakai angka A07. `patch_em_table()` hanya mengubah frekuensi state teratas (bukan `power`/`cost`) dan tidak direstore saat unload.

### CRC

Divalidasi dari `boot.img` A07: 9870 symbol (8512 cocok dengan 214 module vendor tanpa mismatch), termasuk 1755 symbol yang sama dengan daftar UltraLemon (A15). `extra_crcs.map` berisi 7 symbol: `bus_find_device`, `device_match_name`, `platform_bus_type`, dan 4 symbol kprobe. `config/Module.symvers` (67 symbol) hanya dipakai modpost; CRC-nya diganti saat install.

## Verifikasi di perangkat baru

1. Jalankan `scripts/verify.sh`. `state/load.log` harus memuat `re-patched OK` atau `module: loaded`.
2. Dump `cpu_lut_table`: `sw_freq(RAM)` dan `hw_freq(MMIO)` harus `OK`. Catat `nr_opp`, clock stock, dan voltase.
3. Dump `gpu_signed_opp_table` dan bandingkan dengan data di bawah.
4. Dengan `AUTO_APPLY=0`, apply manual satu step sambil memantau `dmesg` dan suhu.

Parameter ada di `/sys/module/overclock_mt6789/parameters/`.

## GPU

### Model voltase

```text
base      = ekstrapolasi chip pada 1.1 GHz dari tabel signed runtime
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Baris 0 diabaikan karena ditimpa OC aktif.
- Step default 50 mV per 100 MHz, maksimum 75 mV jika kurva chip lebih curam.
- Hasil dibulatkan ke atas ke step PMIC (625 raw).
- Fallback: snapshot stock terhadap anchor vendor (1003000 kHz = 85625, 1100000 kHz = 90000).

### Hasil uji

| Clock | Voltase (raw) | Hasil |
|---|---|---|
| 1.1 GHz | 80625 | Stabil |
| 1.2 GHz | 85625 | 60 s WebGL (diuji di 85000) |
| 1.3 GHz | 90625 | 30 s WebGL (diuji di 90000) |
| 1.4 GHz | 95625 | 60 s WebGL, AP 46.5 → 49.9 °C |
| 1.5 GHz | 100625 | 30 s WebGL, tanpa fault |
| 1.6 GHz | 105625 | 180 s Aquarium 20.000 ikan, 22 fps, baterai 39.6-40.3 °C |
| 1.65 GHz | 108125 | 30 s WebGL, tanpa fault |
| 1.675 GHz | 109375 | 30 s WebGL, tanpa fault |
| 1.7 GHz | 110625 | 60 s Aquarium, 21 fps, baterai maks 37.5 °C, tanpa fault |

Kegagalan 1.7 GHz di build lama disebabkan clamp 1.0 V, bukan clock. Batas sekarang: `GPU_OC_MAX_KHZ=1700000`, `VGPU_MAX_VOLT=115000` (rail mendukung sampai 1.29375 V).

### Pembacaan regulator

Satu unit raw = 10 µV.

| Kondisi | Clock | `vgpu` / `vsram_gpu` |
|---|---|---|
| Idle (OPP 37) | 390 MHz | 575 / 750 mV |
| OPP 0 dipaksa (`custom_boost_gpu_freq=0`) | 1.1 GHz | 800 / 800 mV |

## CPU

`apply_oc.sh` bergerak per 50 MHz. Setiap step menulis clock dan voltase little dalam satu update LUT, lalu writer dimatikan. Voltase little diturunkan dari baris 1 dan 3 LUT. Big tetap di voltase stock (77500 di A07).

### Profil gabungan

| Little / big | Kondisi | Hasil |
|---|---|---|
| 2.3 / 2.5 | 60 s all-core | Stabil sampai AP ~50 °C |
| 2.4 / 2.5 | 60 s all-core | Stabil sampai AP ~50 °C |
| 2.4 / 2.5 | 30 s, modul lama | Turun ke 1.9/2.1 GHz (bug QoS) |
| 2.4 / 2.5 | 150 s, modul baru | Stabil, baterai ~39.5-39.8 °C |
| 2.4 / 2.5 + GPU 1.6 | Setelah apply GPU | **Hard reset ~7 s** |
| 2.1 / 2.3 + GPU 1.6 | 180 s gabungan | Stabil, baterai 39.6-40.4 °C |

### Little cluster (big 2.2 GHz, GPU stock, 8x `yes` 15 s)

| Clock | LUT (raw) | Hasil |
|---|---|---|
| 2.5 GHz | 96875 | Bertahan |
| 2.6 GHz | 99375 | Bertahan |
| 2.65 GHz | 101250 | Bertahan, `vproc11` mentok 1.0 V |
| 2.7 GHz | 102500 | Bertahan, `vproc11` mentok 1.0 V |
| 2.75 GHz | 103750 | Bertahan, `vproc11` mentok 1.0 V |
| 2.8 GHz | 105000 | Bertahan, batas final |
| 2.85 GHz | 106875 | **Hard reset** |

Rail 1.0 V di atas 2.65 GHz adalah batas yang teramati, bukan bukti margin.

### Big cluster

| Clock | Hasil |
|---|---|
| 2.55 GHz | Eksperimental, stabil 30 s, AP maks 43.8 °C, batas final |
| 2.6 GHz | **Freeze / hard reset** |

`vproc12` dikelola EEM/MCUPM sehingga field voltase LUT big tidak berpengaruh. Little sebaliknya: satu penulisan menaikkan `vproc11` dari 825 ke 912.5 mV.

## Batas yang diketahui

- Tidak ada `/dev/mem` maupun interface EEM/phyvolt, sehingga tabel USRAM/EEM dan voltase big tidak bisa diatur.
- Thermal policy stock tetap menurunkan clock saat AP sekitar 45-50 °C.
- Jangan set `CPU_VOLT_WRITE_ENABLE=1` permanen. Penulisan berulang pernah merusak LUT sampai perlu power-off penuh.
- Field voltase LUT (bit 28:12) berstatus belum terverifikasi di source. `CPU_VOLT_AUTO=0` tersedia untuk frequency-only, tetapi `apply_oc.sh` saat ini selalu memaksa nilai 1.

## Riwayat perbaikan: cluster tertahan di 1.9 / 2.1 GHz

### Rev 2: `policy->max` dipaksa

Modul menulis `policy->max` langsung, padahal cpufreq menghitung ulang dari QoS request. Request di batas stock menarik policy kembali, lalu guardian menimpanya terus, termasuk lock user dan thermal.

- Hanya request di batas lama yang dipindah ke batas OC (`oc_qos_follow`). Mode lama: `cpu_guard_force_max=1`.
- Voltase stock big dan clock awal dibaca dari perangkat, bukan konstanta A07.
- `policy->max` user yang lebih rendah tidak ditimpa.

### Rev 3: request MAX QoS tersembunyi

Request selain `policy->max_freq_req` yang berada di antara row1 dan target OC menahan cluster di row1.

- `oc_qos_has_stale_max()` memeriksa seluruh list constraint di bawah `pm_qos_lock`.
- `oc_qos_lift_hidden_stale()` dan `oc_qos_lift_stale()` memindahkan request tersebut ke target OC.
- Request di `<= row1` (lock user, thermal) tidak disentuh. Nonaktifkan dengan `CPU_GUARD_STALE_TOP=0`.

Diuji di build `1.0.0-test3-ecf20d0d`: injeksi QoS lolos, serta soak CPU, GPU, dan gabungan tanpa reset. Crash pada 2.4/2.5 + GPU 1.6 GHz (SoC ~68.8 °C, tanpa panic) mengarah ke batas power/PMIC, bukan bug QoS.

### Diagnosis

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = ada pembatas lain; lut0 != table0 = firmware menimpa LUT
cat $P/oc_status    # qos=1 = mode QoS aktif
```

Jika cluster tetap turun padahal kedua nilai normal, batasnya ada di firmware. Sertakan output `cpu_limits` dan `dmesg | grep oc_mt6789` saat melapor.

## Temproot

Full reboot melepas root sampai temproot dijalankan lagi. Soft reboot (`/data/adb/ksud soft-reboot`) mempertahankan root dan OC yang aktif.
