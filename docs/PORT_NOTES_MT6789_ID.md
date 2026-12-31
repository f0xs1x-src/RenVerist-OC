[English](../PORT_NOTES_MT6789.md) | **Bahasa Indonesia** | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Catatan teknis: Samsung MT6789

Cara kerja di balik layar. Pemakaian ada di [README](README_ID.md).

## Satu `.ko` untuk banyak model

- Driver dicari lewat nama symbol.
- `kopatch` nulis ulang `vermagic` dan CRC di HP. Sisanya dari `config/extra_crcs.map` atau resolve by name.
- Tabel OPP, AVS, power, dan thermal bisa beda. `patch_em_table()` cuma ubah frekuensi teratas dan nggak direstore.

## Cek perangkat baru

Jalanin `verify.sh`, pastikan `cpu_lut_table` statusnya `OK`, dump `gpu_signed_opp_table`, lalu apply satu step dengan `AUTO_APPLY=0` sambil pantau `dmesg` dan suhu.

## Voltase

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Baris 0 diabaikan dan hasil dibulatkan ke step 625. CPU little diturunkan dari baris LUT 1 dan 3; CPU big tetap stock karena diatur EEM/MCUPM.

## Batasan

- Voltase big dan tabel USRAM/EEM nggak bisa diatur.
- Thermal stock tetap bisa nurunin clock.
- Jangan set `CPU_VOLT_WRITE_ENABLE=1` permanen, LUT bisa rusak sampai power off penuh.
- Field voltase LUT (bit 28:12) belum terverifikasi di source.

## Cluster nyangkut di bawah target

QoS request lama bisa nahan cluster. Module cuma mindahin request di batas stock lama (`CPU_GUARD_STALE_TOP=0` buat matiin, `CPU_GUARD_FORCE_MAX=1` buat mode lama).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Kalau nilainya normal tapi tetap turun, batasnya di firmware.

## Temproot

Full reboot ngilangin root; soft reboot (`/data/adb/ksud soft-reboot`) mempertahankan root dan OC.
