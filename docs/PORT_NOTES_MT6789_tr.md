[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | **Türkçe** | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Teknik notlar: Samsung MT6789

Arka planda nasıl çalıştığı. Kullanım için bkz. [README](README_tr.md).

## Birçok model için tek `.ko`

- Sürücüler sembol adıyla bulunur.
- `kopatch` telefonda `vermagic` ve CRC'leri yeniden yazar; eksikler `config/extra_crcs.map`'ten veya adla çözülür.
- OPP, AVS, güç tablosu ve termal politika farklı olabilir. `patch_em_table()` yalnızca en üst frekansı değiştirir, geri almaz.

## Yeni cihaz kontrolü

`verify.sh` çalıştır, `cpu_lut_table` `OK` mi bak, `gpu_signed_opp_table` dökümünü al, `AUTO_APPLY=0` ile tek adım uygula; `dmesg` ve sıcaklığı izle.

## Voltaj

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

0. satır atlanır, sonuç 625'e yukarı yuvarlanır. Little, LUT 1 ve 3. satırlardan gelir; big EEM/MCUPM yönetiminde olduğu için stokta kalır.

## Sınırlar

- Big voltajı ve USRAM/EEM tabloları ayarlanamaz.
- Stok termal politika frekansı yine düşürebilir.
- `CPU_VOLT_WRITE_ENABLE=1` açık bırakma: LUT bozulabilir, tamamen kapatman gerekir.
- LUT voltaj alanı (bit 28:12) kaynak kodda doğrulanmadı.

## Küme hedefin altında kalırsa

Eski bir QoS isteği sınırlıyor olabilir. Modül yalnızca eski stok tavanındaki istekleri taşır (`CPU_GUARD_STALE_TOP=0` kapatır, `CPU_GUARD_FORCE_MAX=1` eski mod).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Değerler normalse ama yine düşüyorsa sınır firmware'dedir.

## Temproot

Tam yeniden başlatma root'u kaldırır; soft reboot (`/data/adb/ksud soft-reboot`) root ve OC'yi korur.
