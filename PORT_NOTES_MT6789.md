# Catatan teknis MT6789 Samsung (One UI 9)

Catatan hasil uji dan temuan pada keluarga Samsung MT6789 (Helio G99) yang
memakai One UI 9 / Linux 6.12. Cara pakai ada di `README.md`.

## Cakupan device

| Model | Device | Status |
|---|---|---|
| `SM-A075*` | Galaxy A07 4G | diuji (unit pengembangan) |
| `SM-A155*` | Galaxy A15 4G | belum diuji |
| `SM-A165*` | Galaxy A16 4G | belum diuji |
| `SM-A175*` | Galaxy A17 4G | belum diuji |
| `SM-A245*` | Galaxy A24 4G | belum diuji |

Semua angka di dokumen ini berasal dari unit A07 4G. Device lain memakai SoC dan
driver vendor yang sama, tetapi tabel DVFS, OPP, AVS, dan kebijakan thermal-nya
tidak otomatis sama.

## HP uji

- Model `SM-A075F`, One UI `90000` (major 9)
- Kernel `6.12.69-android16-6-abA075FXXU7DZJ5-4k`
- SoC MT6789 (Helio G99), 6x A55 + 2x A76
- CPU stock: little 2000000 kHz, big 2200000 kHz
- GPU working table: 38 OPP, stock teratas 1003000 kHz @ 76250
- GPU signed table: 45 OPP, teratas 1100000 kHz @ 80000
- Root: KernelSU lewat temproot, `/data/adb/ksu/bin/ksud`

## Kenapa satu `.ko` bisa jalan di beberapa device

1. **Tanpa alamat hardcode.** Driver yang dipakai (cpufreq-hw MediaTek, mtk
   gpufreq, `fhctl:mtk_fh_set_rate`, GED) dicari lewat nama symbol, bukan offset
   tetap. Selama symbol-nya ada di kernel device itu, jalurnya sama.
2. **Vermagic ditulis ulang per device.** `insmod` menolak modul yang
   `vermagic`-nya beda dengan `uname -r`. `system/bin/kopatch` menulis ulang string
   `vermagic=` di `.modinfo` memakai `uname -r` device (`--vermagic RELEASE`,
   atau `--no-vermagic`).
3. **CRC dipanen dari device itu sendiri.** `kopatch` membaca CRC dari `.ko`
   stock di `/vendor/lib/modules` dan `/vendor_dlkm/lib/modules`, lalu
   menulisnya ke `__versions` dan extended version table. Nilai CRC hasil
   build tidak menentukan untuk symbol yang tersedia di HP.
4. **Non-critical yang tidak ada di stok dilewati.** Dengan `--prune-missing`,
   symbol non-critical yang tidak ditemukan di `.ko` stock mana pun versinya
   dinonaktifkan sehingga kernel resolve by name, bukan dipaksa memakai CRC
   satu firmware untuk semua HP.
5. **Gagal-tertutup hanya bila symbol critical tidak ditemukan.** `--strict`
   menolak kalau symbol di `critical_syms.map` (termasuk `module_layout`) tidak
   ada di hasil harvest `.ko` stock. CRC hasil compile tidak dibandingkan; yang
   ditulis selalu CRC dari HP. `config/Module.symvers` hanya tabel symbol untuk
   modpost agar bagian versi terbentuk, bukan nilai yang harus cocok dengan
   firmware tertentu. Varian paket per-device dari UltraLemon (A15/A16/A17/A24)
   hanya berbeda di gate model dan sudah digabung ke satu `EXPECTED_MODELS`.

## Yang tetap beda per device

- **Tabel DVFS/OPP.** Jumlah baris LUT little/big dan tabel GPU dibaca saat
  runtime (`nr_opp`, `working_table`), jadi tidak perlu di-hardcode, tetapi
  clock stock dan jumlah OPP tiap device bisa berbeda. Cek dulu dengan
  `cpu_lut_table` sebelum menaikkan target.
- **AVS/voltase chip.** `gpu_auto_volt.sh` membaca tabel signed runtime chip
  (baris 0 diabaikan karena ditimpa OC live) lalu mengekstrapolasi base 1.1 GHz
  dari dua baris teratas yang tersisa; fallback memakai snapshot stock terhadap
  anchor vendor. Yang masih
  hardcode adalah `CPU_BIG_STOCK_VOLT_RAW=77500` dan `GPU_TARGET_VOLT` (fallback
  kalau anchor tidak ada) — keduanya angka A07.
- **`extra_crcs.map`.** Kosong untuk build bersama. Isinya hanya fallback
  opsional untuk symbol yang tidak ditemukan di harvest; nilai harvest selalu
  menang, dan symbol critical wajib berasal dari harvest device, bukan file ini.
- **EM/power table dan thermal policy.** `patch_em_table()` hanya mengubah
  `frequency` state teratas, bukan `power`/`cost`, dan tabel itu tidak direstore
  saat unload. Perilaku throttling tiap device tetap ditentukan firmware.

## Cara verifikasi di device lain (read-only dulu)

1. `su -c "sh /data/adb/modules/<folder>/scripts/verify.sh"` setelah install; lihat
   `state/load.log`: harus ada `re-patched OK for <uname -r>` dan `module: loaded`.
2. Dump tabel CPU: `cat /sys/module/overclock_mt6789/parameters/cpu_lut_table`,
   cocokkan `sw_freq(RAM)` vs `hw_freq(MMIO)` (harus `OK`) dan catat `nr_opp`,
   clock stock row 0, serta voltase LUT-nya.
3. Dump tabel GPU: `cat /sys/module/overclock_mt6789/parameters/gpu_signed_opp_table`
   dan tabel working; bandingkan clock stock teratas dan voltasenya dengan angka
   A07 di bawah.
4. Baru setelah itu coba `AUTO_APPLY=0` lalu apply manual satu step (GPU 1.1 GHz,
   little stock+100 MHz) sambil memantau `dmesg` dan suhu.

## GPU

Model voltase (dihitung `gpu_auto_volt.sh`):

```text
base_1.1GHz = ekstrapolasi chip pada 1.1 GHz dari tabel signed runtime
V(target)   = base_1.1GHz + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Tabel signed runtime sudah berisi penyesuaian AVS/aging tiap chip. Baris 0
diabaikan karena akses OC live menimpa baris itu; dua baris teratas yang
tersisa di bawah 1.1 GHz dipakai untuk base dan kemiringan. Step default 5000
raw (50 mV) per 100 MHz; kalau kemiringan chip lebih curam, kemiringan itu yang
dipakai dengan batas 75 mV per 100 MHz. Target kHz dipakai proporsional (tidak
dibulatkan ke bucket 100 MHz), lalu hasil dibulatkan ke atas ke step PMIC 625
raw. Kalau tabel signed runtime tidak bisa dibaca, dipakai snapshot stock
(`state/gpu_stock_anchor` / `state/gpu_stock_table`, atau file lama di root
modul) terhadap anchor worst-case vendor 1003000 kHz -> 85625 dan 1100000 kHz
-> 90000.

Hasil di HP uji:

| Clock | Voltase | Hasil |
|---|---|---|
| 1.1 GHz | 80625 (806.25 mV) | stabil |
| 1.2 GHz | 85625 (856.25 mV) | stabil, 60 s WebGL (diuji di 85000) |
| 1.3 GHz | 90625 (906.25 mV) | stabil, 30 s WebGL (diuji di 90000) |
| 1.4 GHz | 95625 (956.25 mV) | stabil, 60 s WebGL, `vgpu=956250`, AP 46.5 -> 49.9 C |
| 1.5 GHz | 100000 (1000.00 mV) | 20 s WebGL singkat, tanpa fault (belum diuji ulang panjang) |
| 1.6 GHz | 100000 (1000.00 mV) | stabil: WebGL Aquarium 20.000 ikan, 22 fps, GPU 1600 MHz terus 180 s, baterai 39.6-40.3 C; + CPU 2.1/2.3 GHz 180 s `yes` + Aquarium, tanpa fault |
| 1.65 GHz | 100000 (1000.00 mV) | batas atas yang diekspos, belum diuji sustained |
| 1.7 GHz | ditolak helper | manual 1.7 GHz memicu Mali job fault `0x4002` + GPU reset |

Model linear butuh 100625 untuk 1.5 GHz, jadi mulai 1.5 GHz sampai batas aman
1.65 GHz di-clamp ke batas keras driver, 100000 raw (1000.00 mV,
`VGPU_MAX_VOLT`). Regulator `vgpu`/`vsram_gpu` sebenarnya mendukung sampai
1293750 uV, tetapi menaikkan batas itu butuh rebuild atau patch driver GPU.
Manual 1.7 GHz pernah diuji dan memicu Mali job fault `0x4002` + GPU reset,
jadi helper menolak target di atas 1.65 GHz.

Jangan gabung GPU 1.5/1.6 GHz dengan CPU 2.4/2.5 GHz di unit uji: kombinasi
2400/2500 + GPU 1600 @100000 hard-reset sekitar 7 detik setelah apply GPU,
tanpa panic/Mali fault di log (`Last boot reason: reboot`). Pasangan tinggi
yang lolos uji: CPU 2100/2300 + GPU 1600 (Aquarium 20.000 ikan + soak CPU
8 thread, lihat bagian fix di bawah).

### Cek voltase langsung

- Idle (OPP 37): `390000 kHz`, raw `57500/75000`, regulator terbaca
  `vgpu=575000 uV`, `vsram_gpu=750000 uV`.
- OPP 0 dipaksa sementara lewat GED `custom_boost_gpu_freq=0`:
  `Freq 1100000, Volt 80000, Vsram 80000`, regulator `vgpu=800000 uV`,
  `vsram_gpu=800000 uV`.
- Setelah tes `custom_boost_gpu_freq` dikembalikan ke `37`.

Jadi satuan raw = 10 uV (80000 = 800 mV) dan regulator memang mengeluarkan
tegangan itu saat OPP 0 aktif. Saat idle GPU tetap di 390 MHz / 575 mV.

## CPU

`apply_oc.sh` membulatkan target ke bawah ke 100 MHz dan bergerak satu step
100 MHz, naik maupun turun. Di mode `CPU_VOLT_AUTO=1` setiap step ditulis
dengan voltage writer aktif: modul menulis clock step itu dan voltase turunannya
dalam satu update LUT row 0, lalu writer dimatikan lagi. Voltase little
diturunkan dari baris 1 dan 3 LUT chip; big di-pin ke 77500 (stock).

| Profil | LUT / rail | Hasil |
|---|---|---|
| 2.3 little / 2.5 big | 91250 (912.5 mV) / 77500 (762.5 mV) | 60 s all-core, bertahan sampai AP ~50 C |
| 2.4 little / 2.5 big | 93750 (937.5 mV) / 77500 | 60 s all-core, bertahan sampai AP ~50 C |
| 2.4 / 2.5, soak 8 core 30 s (modul lama, sebelum fix hidden QoS) | vproc11 = 937500 | terlihat turun ke 1.9/2.1 GHz di AP ~47 C; cap ini sebagian berasal dari bug QoS lama |
| 2.4 / 2.5, soak 8 core 150 s (modul baru) | little 93750 / big 77500 | tanpa reboot; cap tetap 2.4/2.5, baterai ~39.5-39.8 C |
| 2.4 / 2.5 + GPU 1.6 GHz | little 93750 / big 77500 | hard-reset ~7 s setelah apply GPU (lihat peringatan GPU) |
| 2.1 / 2.3 + GPU 1.6 GHz | little 85625 / big 77500 | stabil: 180 s Aquarium 20.000 ikan, 180 s soak 8 thread, 180 s gabungan; baterai 39.6-40.4 C |
| 2.5 little (modul lama, sebelum fix hidden QoS) | 96875 (vproc11 = 968750) | sampai 2.5 GHz beberapa detik, lalu turun ke 1.9 GHz; belum diuji ulang sustained di modul baru |
| 2.6 little (lompatan 2.0 -> 2.6, 6 step; modul lama) | 99375 | sampai 2.6 GHz, cap 1.9 GHz yang sama, tanpa crash; belum diuji ulang sustained di modul baru |
| 2.6 big | LUT big 77500 | hard reset |

Satu kali tulis voltase little menaikkan `vproc11` dari 825000 ke 912500 saat
beban dan bertahan di soak all-core 60 detik. `vproc12` (big) tetap 762500:
menulis field voltase LUT big tidak menggerakkan rail itu karena dikelola
EEM/MCUPM.

Catatan lama "OPP little 2.4+ turun ke 1.9 GHz karena EEM/MCUPM" ternyata
tercampur dengan bug hidden MAX QoS: request lama di batas stock (2.0/2.2 GHz)
tetap ada di list QoS dan, setelah top row digeser, resolve ke row1 (1.9/2.1
GHz). Modul lama hanya menimpa `policy->max` dari guardian tanpa memperbarui
request itu. Setelah fix (`CPU_GUARD_STALE_TOP=1`), 2.4/2.5 GHz bertahan untuk
soak CPU-only 150 s. Little 2.5/2.6 GHz belum divalidasi ulang untuk beban
sustained di modul baru, jadi tetap anggap burst-only. Thermal policy yang asli
tetap bisa menurunkan clock ke 1.9/2.1 GHz saat AP hangat (sekitar 45-50 C);
request pada row asli itu sengaja tidak disentuh.

Big 2.8 GHz tidak bisa: `MAX_OC_ABSOLUTE_KHZ` di `.ko` adalah `2704000`, jadi
target di atasnya ditolak `-ERANGE` sebelum menyentuh hardware. Menaikkannya
butuh rebuild, dan 2.6 GHz saja sudah hard reset.

## Yang belum tersedia

- Tidak ada `/dev/mem`, jadi tabel USRAM/EEM di `0x114400` tidak bisa dibaca
  atau ditulis dari userspace.
- Tidak ada interface EEM/phyvolt. Jalur voltase big yang sebenarnya belum
  ditemukan, jadi 2.7 GHz big dan 3 GHz belum bisa diuji dengan aman.
- Belum ada pengujian runtime di A15/A16/A17/A24 4G: gate model sudah menerima
  kelimanya, tetapi angka clock, voltase, dan thermal-nya belum diukur.

## Temproot

HP uji memakai temproot: KernelSU dimuat sementara, bukan dari boot image yang
dipatch permanen. Full reboot melepas root sampai temproot dijalankan lagi, dan
`service.sh` memuat modul serta menerapkan profil setelah root kembali. Untuk
restart tanpa melepas root:

```sh
su -c "/data/adb/ksud soft-reboot"
```

Modul kernel tidak di-unload saat soft reboot, jadi OC yang aktif tetap aktif.

## Peringatan

- Modul ini di-force-load dengan CRC ditulis ulang. Kalau kernel berubah,
  `service.sh` mem-patch ulang CRC dan vermagic otomatis.
- `CPU_VOLT_WRITE_ENABLE` kini one-shot: modul menghapusnya sendiri setelah tiap apply, dan menu Advanced CPU LUT di WebUI sudah dihilangkan. Jangan set `CPU_VOLT_WRITE_ENABLE=1` secara manual sebagai mode permanen. Itu pernah merusak LUT row 0 sampai
  perlu power-off penuh.
- `CPU_VOLT_AUTO=1` (default) tetap menulis field voltase LUT (bit 28:12) satu
  kali per step 100 MHz. Field itu ditandai *unverified* di source; untuk profil
  stock+100 MHz risikonya kecil, tetapi set `CPU_VOLT_AUTO=0` kalau ingin
  frequency-only.
- Kalau bootloop, modul berhenti mencoba setelah dua attempt. Buat file
  `disable` di folder modul lewat adb/KernelSU, atau hapus modulnya.

## Fix: frequency lock / cluster stuck on 1.9 / 2.1 GHz (rev 2)

Gejala: setelah OC, kernel manager tidak bisa lock freq, cluster jatuh ke baris
stock kedua (little 1.9 GHz, big 2.1 GHz). Source UltraLemon tidak begitu.

Penyebab yang ditemukan dari perbandingan kode (BELUM diuji di perangkat):

1. **policy->max dipaksa.** Modul menulis `policy->max` langsung, padahal cpufreq
   menghitung ulang min/max dari QoS request tiap ada refresh (tulis
   scaling_min/max_freq, thermal, boost). Request yang masih di batas stock lama
   (2.0/2.2 GHz) menjepit policy kembali ke stock -> baris 1.9/2.1. Guardian lalu
   "mengejar" dengan menimpa `policy->max` tiap 250 ms, sehingga lock user dan
   thermal ikut ditimpa. Sekarang: request QoS yang masih tepat di batas lama
   dipindah ke batas OC (`oc_qos_follow`), request lain tidak disentuh, dan
   guardian hanya memperbaiki ceiling OC (tabel/cpuinfo). Mode lama:
   `cpu_guard_force_max=1` (otomatis aktif bila `freq_qos_update_request` tidak
   ketemu lewat kallsyms; dipanggil lewat pointer, jadi tidak menambah CRC).
2. **Tulis voltase LUT default aktif** (`CPU_VOLT_AUTO=1`). Source UltraLemon
   hanya menulis bit frekuensi. Field bit 28:12 tidak pernah dipakai driver
   Samsung dan pernah merusak LUT row 0. Default sekarang `CPU_VOLT_AUTO=0`, dan
   clock dibatasi 2.1/2.3 GHz selama voltase tidak ditulis. Mode lama masih ada.
3. **Konstanta A07 di model lain.** `CPU_BIG_STOCK_VOLT_RAW=77500` dan clock awal
   2000000/2200000 diganti: big memakai voltase stock yang ditangkap modul
   (`cpu_volt_pin_nonlittle`), clock awal dibaca dari CPU representatif.
4. `policy->max` user yang lebih rendah dari batas atas tidak lagi ditimpa saat apply.

Cara verifikasi (read-only):

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < clock OC = ada pembatas lain; lut0 != table0 = firmware menulis ulang LUT
cat $P/oc_status    # qos=1 artinya mode QoS aktif
```

Kalau cluster tetap turun ke 1.9/2.1 padahal `qos_max_agg` >= clock OC dan
`lut0 == table0`, batasnya ada di firmware (MCUPM/EEM) dan tidak bisa diperbaiki
dari modul ini. Kirim output `cpu_limits` + `dmesg | grep oc_mt6789`.


## Fix: hidden MAX QoS request mengunci cluster di 1.9 / 2.1 GHz (rev 3)

Gejala: setelah top row dinaikkan, `scaling_max_freq` dan `policy->max`
kadang terlihat benar, tetapi cluster tetap mentok di row1 (1.9/2.1 GHz).
Penyebab: request MAX QoS tersembunyi (bukan `policy->max_freq_req`) masih
duduk di nilai lama antara row1 dan target OC. Aggregate QoS mengembalikan
row1, sehingga `policy->max` sendiri tidak terlihat stale dan pengecekan lama
(`oc_cap_is_stale(policy->max, ...)`) tidak mendeteksinya.

Perbaikan di `overclock_mt6789.c`:

- `oc_qos_has_stale_max()` memeriksa seluruh list
  `policy->constraints.max_freq` di bawah `pm_qos_lock`.
- `oc_qos_lift_hidden_stale()` memindahkan request tersembunyi yang berada
  strictly di `(row1, target)` ke target OC, memperbarui aggregate dan
  notifier hanya setelah unlock; `oc_qos_lift_stale()` menangani request milik
  policy lewat `freq_qos_update_request()`.
- Guardian dan jalur apply memanggil `cpufreq_update_limits()` setelah uplift.
- Request pada row asli (`<= row1`, misalnya lock user atau thermal) tidak
  disentuh; nilai di luar band `(row1, target)` juga tidak.
  `CPU_GUARD_FORCE_MAX=1` tetap memakai fallback lama, dan
  `CPU_GUARD_STALE_TOP=0` mematikan perilaku ini.

Bukti uji di A07 (modul build `1.0.0-test3-ecf20d0d`):

- Injector hidden-QoS deterministik: guard on/off lolos; lock user di row1
  dihormati; request di stock top diperbaiki otomatis.
- CPU-only 2100000/2300000 dan 2400000/2500000: soak 8 thread 150-180 s,
  permintaan max tetap di OC top.
- GPU-only 1600000: Chrome WebGL Aquarium 20.000 ikan, 22 fps, 180 s, GPU
  terlihat di 1600 MHz, tanpa reset.
- Gabungan 2100000/2300000 + GPU 1600000: 180 s 8 thread `yes` + Aquarium,
  lalu 180 s CPU-only soak; tanpa reset, baterai 39.6-40.4 C, tidak ada error
  Mali di dmesg.
- 13:37 crash: CPU 2400000/2500000 + GPU 1600000 hard-reset ~7 s setelah apply
  GPU. `/proc/last_kmsg` berakhir mendadak di uptime ~857.8 s, `Last boot
  reason: reboot`, tanpa panic/Mali fault; suhu SoC ~68.8 C, baterai ~42 C.
  Ini menunjukkan batas power/PMIC, bukan bug QoS. Hindari kombinasi tersebut.

### Kenapa backup lama terasa stabil di 2.6/2.5 + GPU 1.6

Perbandingan source backup (`YetAnotherG99OverclockingForOneUI-main`, v1.0.0)
dengan source sekarang:

- Backup lama belum punya penanganan hidden MAX QoS. `guardian_check_one()`
  menimpa `policy->max` langsung tiap 250 ms, tetapi `policy->max_freq_req`
  (request QoS milik policy) tetap di batas stock lama 2.0/2.2 GHz; modul lama
  hanya memakai `freq_qos_add_request()` untuk quiesce dan tidak pernah
  memanggil `freq_qos_update_request()` pada request itu maupun
  `cpufreq_update_limits()`. Saat top row digeser ke 2.6/2.5, batas lama itu
  resolve ke row1 1.9/2.1 GHz.
- Catatan backup lama sendiri menulis little 2.5/2.6 hanya sampai beberapa
  detik lalu turun ke 1.9 GHz, dan big 2.6 hard reset. Burst pendek dan
  benchmark seperti AnTuTu tetap bisa mencapai 2.6/2.5 dan mencetak skor
  tinggi karena bebannya pendek/bertahap; yang tidak bertahan adalah clock
  2.6/2.5 pada beban all-core atau CPU+GPU kontinu. Jadi "2.6/2.5 + 1.6 tanpa
  error" di modul lama bukan bukti clock 2.6/2.5 benar-benar bertahan; setelah
  beberapa detik beban, CPU efektif kembali ke row1, mendekati pasangan aman
  sekarang 2.1/2.3 + 1.6.
- Tidak ada perbedaan voltase yang menjelaskan klaim itu: backup memakai
  `CPU_BIG_STOCK_VOLT_RAW=77500` sedangkan source sekarang `0` (menangkap stock
  cluster; di A07 hasilnya juga 77500), dan GPU 1.6 GHz di kedua versi di-clamp
  ke 100000 raw (1.0 V). Perbedaan pentingnya adalah fix hidden QoS yang membuat
  clock OC benar-benar ditahan, sehingga batas daya/PMIC asli baru terlihat.
- Untuk membuktikan klaim lama diperlukan log lama yang menunjukkan
  `scaling_cur_freq`/frekuensi hardware 2.6/2.5 kHz bertahan selama pengujian
  tanpa turun ke row1. Backup yang ada tidak memuat log itu, dan dokumentasinya
  justru mencatat penurunan ke 1.9 GHz. Di modul sekarang, 2.5/2.6 GHz little
  belum diuji ulang sustained; batas yang teruji adalah 2.4/2.5 CPU-only dan
  2.1/2.3 + GPU 1.6.

## Catatan v1.2.0 (audit)

- Tabel EM CPU hanya diubah field frequency-nya (perf/cost tidak), dan dipulihkan lewat Restore (target 0). Tidak dipulihkan saat unload modul. Efek ke scheduler/EAS belum diukur.
- Urutan lock: `oc_lock` -> `policy->rwsem`. Worker PLL GPU dan handler kretprobe tidak boleh mengambil `oc_lock` (dipakai `cancel_delayed_work_sync` di bawah lock).
- Identitas cluster dibuktikan dengan ukuran policy (6+2 di MT6789) selain urutan CPU; kalau urutannya terbalik, CPU Apply ditolak.
- Jalur `cpu_policy_targets_khz` (multi-policy dinamis) tidak punya module_param, jadi tidak terjangkau. Di MT6789 (2 policy) tidak berpengaruh.
- Audit statis saja. Belum ada build ulang kernel module, uji runtime, atau stress test di perangkat.
